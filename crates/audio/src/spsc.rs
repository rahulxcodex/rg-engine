//! Lock-free, bounded single-producer single-consumer (SPSC) ring buffers for real-time audio.
//!
//! - [`SampleRingProducer`] / [`SampleRingConsumer`]: 100% safe `AtomicU32` ring buffer for `f32`
//!   PCM streaming with race-free seek flush epoch signaling.
//! - [`CommandProducer`] / [`CommandConsumer`]: bounded typed SPSC ring for control commands and
//!   garbage-return clip/stream recycling (`Acquire`/`Release` ordering, 128-byte cache-line
//!   padding to avoid false sharing on ARM64 and Intel spatial prefetchers).

use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

/// Maximum allowed sample ring capacity to guard against accidental huge allocations.
pub const MAX_SAMPLE_RING_CAPACITY: usize = 1 << 22;
/// Maximum allowed command ring capacity to guard against accidental huge allocations.
pub const MAX_COMMAND_RING_CAPACITY: usize = 1 << 18;

#[repr(align(128))]
struct CachePadded<T>(T);

fn checked_ring_capacity(min_capacity: usize, max_capacity: usize) -> Option<usize> {
    let cap = min_capacity.max(2).checked_next_power_of_two()?;
    (cap <= max_capacity).then_some(cap)
}

// -----------------------------------------------------------------------------
// 1. Zero-unsafe lock-free SPSC ring buffer for f32 audio samples
// -----------------------------------------------------------------------------

struct SampleRingInner {
    buffer: Box<[AtomicU32]>,
    capacity: usize,
    mask: usize,
    write_idx: CachePadded<AtomicUsize>,
    read_idx: CachePadded<AtomicUsize>,
    flush_target: CachePadded<AtomicUsize>,
    flush_epoch: CachePadded<AtomicUsize>,
}

/// Producer endpoint for lock-free `f32` PCM sample streaming.
pub struct SampleRingProducer {
    inner: Arc<SampleRingInner>,
}

/// Consumer endpoint read inside the real-time audio callback (never blocks or allocates).
pub struct SampleRingConsumer {
    inner: Arc<SampleRingInner>,
    seen_flush_epoch: usize,
}

/// Creates a bounded power-of-two lock-free `f32` SPSC ring buffer.
///
/// Returns `None` if `min_capacity` overflows `usize` on power-of-two rounding or exceeds
/// [`MAX_SAMPLE_RING_CAPACITY`].
pub fn sample_ring(min_capacity: usize) -> Option<(SampleRingProducer, SampleRingConsumer)> {
    let capacity = checked_ring_capacity(min_capacity, MAX_SAMPLE_RING_CAPACITY)?;
    let mut vec = Vec::with_capacity(capacity);
    for _ in 0..capacity {
        vec.push(AtomicU32::new(0));
    }
    let inner = Arc::new(SampleRingInner {
        buffer: vec.into_boxed_slice(),
        capacity,
        mask: capacity - 1,
        write_idx: CachePadded(AtomicUsize::new(0)),
        read_idx: CachePadded(AtomicUsize::new(0)),
        flush_target: CachePadded(AtomicUsize::new(0)),
        flush_epoch: CachePadded(AtomicUsize::new(0)),
    });
    Some((
        SampleRingProducer {
            inner: Arc::clone(&inner),
        },
        SampleRingConsumer {
            inner,
            seen_flush_epoch: 0,
        },
    ))
}

impl SampleRingProducer {
    /// Pushes as many samples as fit without blocking; returns count written.
    pub fn push_slice(&mut self, samples: &[f32]) -> usize {
        if samples.is_empty() {
            return 0;
        }
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        let read = self.inner.read_idx.0.load(Ordering::Acquire);
        let free = self.inner.capacity.saturating_sub(write.wrapping_sub(read));
        let to_write = samples.len().min(free);
        if to_write == 0 {
            return 0;
        }
        for (i, &s) in samples.iter().take(to_write).enumerate() {
            let idx = write.wrapping_add(i) & self.inner.mask;
            self.inner.buffer[idx].store(s.to_bits(), Ordering::Relaxed);
        }
        self.inner
            .write_idx
            .0
            .store(write.wrapping_add(to_write), Ordering::Release);
        to_write
    }

    /// Marks all samples currently queued in the ring as stale so the consumer skips them on its
    /// next read before consuming any subsequent post-seek pushes.
    pub fn request_flush(&mut self) {
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        self.inner.flush_target.0.store(write, Ordering::Relaxed);
        let next_epoch = self
            .inner
            .flush_epoch
            .0
            .load(Ordering::Relaxed)
            .wrapping_add(1);
        self.inner
            .flush_epoch
            .0
            .store(next_epoch, Ordering::Release);
    }

    /// Free sample slots available.
    pub fn free_len(&self) -> usize {
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        let read = self.inner.read_idx.0.load(Ordering::Acquire);
        self.inner.capacity.saturating_sub(write.wrapping_sub(read))
    }

    /// Actual power-of-two ring capacity in `f32` samples.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.inner.capacity
    }
}

impl SampleRingConsumer {
    fn sync_flush(&mut self, read: usize) -> usize {
        let epoch = self.inner.flush_epoch.0.load(Ordering::Acquire);
        if epoch == self.seen_flush_epoch {
            return read;
        }
        let target = self.inner.flush_target.0.load(Ordering::Relaxed);
        let write = self.inner.write_idx.0.load(Ordering::Acquire);
        self.seen_flush_epoch = epoch;
        if target != read && target.wrapping_sub(read) <= write.wrapping_sub(read) {
            self.inner.read_idx.0.store(target, Ordering::Release);
            target
        } else {
            read
        }
    }

    /// Pops up to `out.len()` samples without blocking; returns count read.
    ///
    /// Any samples written before the producer's most recent [`SampleRingProducer::request_flush`]
    /// are discarded automatically without skipping newly pushed post-seek samples.
    pub fn pop_slice(&mut self, out: &mut [f32]) -> usize {
        let mut read = self.inner.read_idx.0.load(Ordering::Relaxed);
        read = self.sync_flush(read);
        if out.is_empty() {
            return 0;
        }
        let write = self.inner.write_idx.0.load(Ordering::Acquire);
        let available = write.wrapping_sub(read);
        let to_read = out.len().min(available);
        if to_read == 0 {
            return 0;
        }
        for (i, dst) in out.iter_mut().take(to_read).enumerate() {
            let idx = read.wrapping_add(i) & self.inner.mask;
            *dst = f32::from_bits(self.inner.buffer[idx].load(Ordering::Relaxed));
        }
        self.inner
            .read_idx
            .0
            .store(read.wrapping_add(to_read), Ordering::Release);
        to_read
    }

    /// Discards any pending pre-seek samples right away without reading audio.
    pub fn poll_flush(&mut self) {
        let read = self.inner.read_idx.0.load(Ordering::Relaxed);
        let _ = self.sync_flush(read);
    }

    /// Available samples waiting to be read (accounting for any pending flush epoch).
    pub fn available_len(&self) -> usize {
        let read = self.inner.read_idx.0.load(Ordering::Relaxed);
        let epoch = self.inner.flush_epoch.0.load(Ordering::Acquire);
        let write = self.inner.write_idx.0.load(Ordering::Acquire);
        if epoch != self.seen_flush_epoch {
            let target = self.inner.flush_target.0.load(Ordering::Relaxed);
            if target.wrapping_sub(read) <= write.wrapping_sub(read) {
                return write.wrapping_sub(target);
            }
        }
        write.wrapping_sub(read)
    }

    /// Actual power-of-two ring capacity in `f32` samples.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.inner.capacity
    }
}

// -----------------------------------------------------------------------------
// 2. Bounded lock-free SPSC ring buffer for typed control & GC messages
// -----------------------------------------------------------------------------

#[allow(unsafe_code)]
struct CommandRingInner<T> {
    slots: Box<[UnsafeCell<MaybeUninit<T>>]>,
    capacity: usize,
    mask: usize,
    write_idx: CachePadded<AtomicUsize>,
    read_idx: CachePadded<AtomicUsize>,
}

// SAFETY: Only the unique `CommandProducer` writes slots before advancing `write_idx`
// with `Release`, and only the unique `CommandConsumer` reads slots after observing
// `write_idx` with `Acquire` and before advancing `read_idx` with `Release`.
#[allow(unsafe_code)]
unsafe impl<T: Send> Send for CommandRingInner<T> {}
#[allow(unsafe_code)]
unsafe impl<T: Send> Sync for CommandRingInner<T> {}

#[allow(unsafe_code)]
impl<T> Drop for CommandRingInner<T> {
    fn drop(&mut self) {
        // NOTE: Callers should drain queues on the non-RT thread before final teardown
        // to avoid freeing queued payloads on an audio thread.
        let mut read = *self.read_idx.0.get_mut();
        let write = *self.write_idx.0.get_mut();
        while read != write {
            let idx = read & self.mask;
            // SAFETY: Every slot in `[read, write)` is initialized and no aliases remain in `&mut self`.
            unsafe {
                (*self.slots[idx].get()).assume_init_drop();
            }
            read = read.wrapping_add(1);
        }
    }
}

/// Producer endpoint (simulation/game thread for commands, or audio thread for GC return rings).
pub struct CommandProducer<T> {
    inner: Arc<CommandRingInner<T>>,
}

/// Consumer endpoint (real-time audio callback for commands, or game thread for GC return rings).
pub struct CommandConsumer<T> {
    inner: Arc<CommandRingInner<T>>,
}

/// Creates a bounded power-of-two lock-free SPSC command ring buffer.
///
/// Returns `None` if `min_capacity` overflows `usize` on power-of-two rounding or exceeds
/// [`MAX_COMMAND_RING_CAPACITY`].
#[allow(unsafe_code)]
pub fn command_ring<T: Send>(
    min_capacity: usize,
) -> Option<(CommandProducer<T>, CommandConsumer<T>)> {
    let capacity = checked_ring_capacity(min_capacity, MAX_COMMAND_RING_CAPACITY)?;
    let mut slots = Vec::with_capacity(capacity);
    for _ in 0..capacity {
        slots.push(UnsafeCell::new(MaybeUninit::uninit()));
    }
    let inner = Arc::new(CommandRingInner {
        slots: slots.into_boxed_slice(),
        capacity,
        mask: capacity - 1,
        write_idx: CachePadded(AtomicUsize::new(0)),
        read_idx: CachePadded(AtomicUsize::new(0)),
    });
    Some((
        CommandProducer {
            inner: Arc::clone(&inner),
        },
        CommandConsumer { inner },
    ))
}

impl<T: Send> CommandProducer<T> {
    /// Attempts to enqueue a message without blocking or allocating.
    /// Returns `Err(item)` if the ring is currently full.
    #[allow(unsafe_code)]
    pub fn try_push(&mut self, item: T) -> Result<(), T> {
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        let read = self.inner.read_idx.0.load(Ordering::Acquire);
        if write.wrapping_sub(read) >= self.inner.capacity {
            return Err(item);
        }
        let idx = write & self.inner.mask;
        // SAFETY: `write - read < capacity`, so slot `idx` is not readable by the consumer.
        unsafe {
            (*self.inner.slots[idx].get()).write(item);
        }
        self.inner
            .write_idx
            .0
            .store(write.wrapping_add(1), Ordering::Release);
        Ok(())
    }

    /// Approximate number of queued items observed from the producer side.
    pub fn len(&self) -> usize {
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        let read = self.inner.read_idx.0.load(Ordering::Acquire);
        write.wrapping_sub(read)
    }

    /// Returns `true` if queue appears empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Actual power-of-two slot capacity.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.inner.capacity
    }
}

impl<T: Send> CommandConsumer<T> {
    /// Pops the next queued item without blocking or allocating.
    #[allow(unsafe_code)]
    pub fn try_pop(&mut self) -> Option<T> {
        let read = self.inner.read_idx.0.load(Ordering::Relaxed);
        let write = self.inner.write_idx.0.load(Ordering::Acquire);
        if read == write {
            return None;
        }
        let idx = read & self.inner.mask;
        // SAFETY: `read != write` after `Acquire` load of `write_idx`, so slot `idx` is initialized.
        let value = unsafe { (*self.inner.slots[idx].get()).assume_init_read() };
        self.inner
            .read_idx
            .0
            .store(read.wrapping_add(1), Ordering::Release);
        Some(value)
    }

    /// Actual power-of-two slot capacity.
    #[inline]
    pub fn capacity(&self) -> usize {
        self.inner.capacity
    }
}
