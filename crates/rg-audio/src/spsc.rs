//! Lock-free, wait-free, cache-line-aligned single-producer single-consumer (SPSC) ring buffers
//! for real-time safe audio callbacks (`docs/logic/03-audio.md` §03.3 step 5).
//!
//! - [`sample_ring`]: **100% safe Rust** (`AtomicU32` bit-cast `f32`, zero `unsafe`!) for PCM samples.
//! - [`command_ring`]: Strictly encapsulated, bounded, zero-allocation SPSC queue for typed
//!   `AudioCommand` messages (`Acquire`/`Release` memory ordering, cache-line-padded indices).

use core::cell::UnsafeCell;
use core::mem::MaybeUninit;
use core::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;

#[repr(align(64))]
struct CachePadded<T>(T);

// -----------------------------------------------------------------------------
// 1. Zero-unsafe lock-free SPSC ring buffer for f32 audio samples
// -----------------------------------------------------------------------------

struct SampleRingInner {
    buffer: Box<[AtomicU32]>,
    capacity: usize,
    mask: usize,
    write_idx: CachePadded<AtomicUsize>,
    read_idx: CachePadded<AtomicUsize>,
}

/// Producer endpoint for lock-free `f32` PCM sample streaming.
pub struct SampleRingProducer {
    inner: Arc<SampleRingInner>,
}

/// Consumer endpoint read inside the real-time audio callback (never blocks or allocates).
pub struct SampleRingConsumer {
    inner: Arc<SampleRingInner>,
}

/// Creates a power-of-two sized lock-free `f32` SPSC ring buffer.
pub fn sample_ring(min_capacity: usize) -> (SampleRingProducer, SampleRingConsumer) {
    let capacity = min_capacity.max(2).next_power_of_two();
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
    });
    (
        SampleRingProducer {
            inner: Arc::clone(&inner),
        },
        SampleRingConsumer { inner },
    )
}

impl SampleRingProducer {
    /// Pushes as many samples as fit without blocking; returns count written.
    pub fn push_slice(&mut self, samples: &[f32]) -> usize {
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        let read = self.inner.read_idx.0.load(Ordering::Acquire);
        let free = self.inner.capacity - write.wrapping_sub(read);
        let to_write = samples.len().min(free);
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

    /// Free sample slots available.
    pub fn free_len(&self) -> usize {
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        let read = self.inner.read_idx.0.load(Ordering::Acquire);
        self.inner.capacity - write.wrapping_sub(read)
    }
}

impl SampleRingConsumer {
    /// Pops up to `out.len()` samples without blocking; returns count read.
    pub fn pop_slice(&mut self, out: &mut [f32]) -> usize {
        let read = self.inner.read_idx.0.load(Ordering::Relaxed);
        let write = self.inner.write_idx.0.load(Ordering::Acquire);
        let available = write.wrapping_sub(read);
        let to_read = out.len().min(available);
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

    /// Available samples waiting to be read.
    pub fn available_len(&self) -> usize {
        let read = self.inner.read_idx.0.load(Ordering::Relaxed);
        let write = self.inner.write_idx.0.load(Ordering::Acquire);
        write.wrapping_sub(read)
    }
}

// -----------------------------------------------------------------------------
// 2. Bounded lock-free SPSC ring buffer for typed AudioCommands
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

/// Producer endpoint (simulation/game thread) for lock-free control commands.
pub struct CommandProducer<T> {
    inner: Arc<CommandRingInner<T>>,
}

/// Consumer endpoint (real-time audio callback) for lock-free control commands.
pub struct CommandConsumer<T> {
    inner: Arc<CommandRingInner<T>>,
}

/// Creates a bounded power-of-two lock-free SPSC command ring buffer.
#[allow(unsafe_code)]
pub fn command_ring<T: Send>(min_capacity: usize) -> (CommandProducer<T>, CommandConsumer<T>) {
    let capacity = min_capacity.max(2).next_power_of_two();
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
    (
        CommandProducer {
            inner: Arc::clone(&inner),
        },
        CommandConsumer { inner },
    )
}

impl<T: Send> CommandProducer<T> {
    /// Attempts to enqueue a command without blocking or allocating.
    /// Returns `Err(item)` if the ring is currently full.
    #[allow(unsafe_code)]
    pub fn try_push(&mut self, item: T) -> Result<(), T> {
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        let read = self.inner.read_idx.0.load(Ordering::Acquire);
        if write.wrapping_sub(read) >= self.inner.capacity {
            return Err(item);
        }
        let idx = write & self.inner.mask;
        // SAFETY: `write - read < capacity`, so slot `idx` is not readable by consumer.
        unsafe {
            (*self.inner.slots[idx].get()).write(item);
        }
        self.inner
            .write_idx
            .0
            .store(write.wrapping_add(1), Ordering::Release);
        Ok(())
    }

    /// Number of queued items (approximate from producer side).
    pub fn len(&self) -> usize {
        let write = self.inner.write_idx.0.load(Ordering::Relaxed);
        let read = self.inner.read_idx.0.load(Ordering::Acquire);
        write.wrapping_sub(read)
    }

    /// Returns `true` if queue appears empty.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<T: Send> CommandConsumer<T> {
    /// Pops the next queued command without blocking or allocating.
    #[allow(unsafe_code)]
    pub fn try_pop(&mut self) -> Option<T> {
        let read = self.inner.read_idx.0.load(Ordering::Relaxed);
        let write = self.inner.write_idx.0.load(Ordering::Acquire);
        if read == write {
            return None;
        }
        let idx = read & self.inner.mask;
        // SAFETY: `read != write` after `Acquire` load of `write_idx`, so slot `idx` is fully initialized.
        let value = unsafe { (*self.inner.slots[idx].get()).assume_init_read() };
        self.inner
            .read_idx
            .0
            .store(read.wrapping_add(1), Ordering::Release);
        Some(value)
    }
}
