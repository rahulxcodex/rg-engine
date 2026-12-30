/**
 * Prioritized, reference-counted asset streaming queue with generation expiry
 * and KTX2 transcoder support policy.
 *
 * Guarantees:
 * - Nearest missing assets (top 2) are queued first, with velocity prefetch bias.
 * - Concurrent decodes capped at 2 on Low (configurable on High).
 * - Stale in-flight requests from earlier generations are discarded on travel/restore.
 * - Shared resources are disposed ONLY when the last owning handle leaves.
 */

export function getKtx2Policy(low = true) {
  return {
    opaqueAlbedoCodec: 'ETC1S',
    dataAndCutoutCodec: 'UASTC',
    preserveSrgbAlbedo: true,
    preserveLinearDataMaps: true,
    preserveAlphaCoverageMips: true,
    transcoderPath: './pkg/basis/',
    maxDimensionPx: {
      prop: low ? 256 : 512,
      structure: low ? 512 : 1024,
      firstPerson: low ? 1024 : 2048,
    },
    fallbackToUncompressed: true,
  };
}

/**
 * Configure a Three.js KTX2Loader instance when the addon and local Basis transcoder
 * are available. Always calls `detectSupport(renderer)` per loader instance.
 */
export async function attachKtx2Loader(gltfLoader, renderer, { baseUrl = './pkg/basis/', KTX2LoaderClass = null } = {}) {
  if (!gltfLoader || !renderer) return { enabled: false, reason: 'missing_loader_or_renderer' };
  let KTX2Ctor = KTX2LoaderClass;
  if (!KTX2Ctor) {
    try {
      const mod = await import('three/addons/loaders/KTX2Loader.js');
      KTX2Ctor = mod.KTX2Loader;
    } catch {
      return { enabled: false, reason: 'addon_unavailable' };
    }
  }
  try {
    const ktx2 = new KTX2Ctor();
    ktx2.setTranscoderPath(baseUrl);
    ktx2.detectSupport(renderer);
    if (typeof gltfLoader.setKTX2Loader === 'function') {
      gltfLoader.setKTX2Loader(ktx2);
    }
    return { enabled: true, loader: ktx2 };
  } catch (err) {
    return { enabled: false, reason: String(err?.message ?? err) };
  }
}

/**
 * Load pkg/ktx2/ktx2_staging_report.json if present and return a Set of relative
 * GLB paths (without leading "./" or "ktx2/") that compressed cleanly.
 */
export async function loadKtx2Manifest(baseUrl = './pkg/ktx2/ktx2_staging_report.json', fetchFn = globalThis.fetch) {
  if (typeof fetchFn !== 'function') return new Set();
  try {
    const res = await fetchFn(baseUrl);
    if (!res?.ok) return new Set();
    const rows = await res.json();
    const available = new Set();
    if (Array.isArray(rows)) {
      for (const row of rows) {
        if (row && !row.error && row.ktx2_bytes > 0 && typeof row.file === 'string') {
          available.add(row.file.replace(/\\/g, '/'));
        }
      }
    }
    return available;
  } catch {
    return new Set();
  }
}

/**
 * Pick the KTX2 URL when transcoder support is active and the staged report lists the file;
 * otherwise return the original uncompressed GLB URL.
 */
export function resolveGlbUrl(name, baseMetaUrl, { enabled = false, availableFiles = null } = {}) {
  const rel = `${name}.glb`.replace(/^\/+/, '');
  const fallback = new URL(rel, baseMetaUrl).href;
  if (enabled && availableFiles && availableFiles.has(rel)) {
    return { url: new URL(`ktx2/${rel}`, baseMetaUrl).href, fallback, isKtx2: true };
  }
  return { url: fallback, fallback, isKtx2: false };
}

export async function loadGlbWithKtx2Fallback(gltfLoader, name, baseMetaUrl, ktx2State = {}) {
  const resolved = resolveGlbUrl(name, baseMetaUrl, ktx2State);
  if (resolved.isKtx2) {
    try {
      return await gltfLoader.loadAsync(resolved.url);
    } catch {
      // Transcode or network failure falls back cleanly to the uncompressed GLB.
    }
  }
  return gltfLoader.loadAsync(resolved.fallback);
}

export function disposeObject3D(root) {
  if (!root) return;
  const geos = new Set();
  const mats = new Set();
  const texs = new Set();
  root.traverse?.((obj) => {
    if (obj.geometry) geos.add(obj.geometry);
    if (obj.material) {
      for (const m of Array.isArray(obj.material) ? obj.material : [obj.material]) {
        if (!m) continue;
        mats.add(m);
        for (const slot of ['map', 'normalMap', 'roughnessMap', 'metalnessMap', 'emissiveMap', 'aoMap', 'alphaMap']) {
          if (m[slot]) texs.add(m[slot]);
        }
      }
    }
  });
  for (const g of geos) g.dispose?.();
  for (const t of texs) t.dispose?.();
  for (const m of mats) m.dispose?.();
}

export function createAssetStream({
  loadFn,
  disposeFn = disposeObject3D,
  maxConcurrent = 2,
  prefetchSeconds = 2.0,
} = {}) {
  if (typeof loadFn !== 'function') throw new TypeError('loadFn must be a function');
  const cache = new Map(); // key -> { asset, owners: Set<string>, lastUsed }
  const pending = new Map(); // key -> { key, x, z, generation, owners: Set<string>, promise, resolve, reject }
  const inFlight = new Map(); // key -> { key, generation, promise }
  let generation = 0;
  let active = 0;
  let hits = 0;
  let misses = 0;
  let expired = 0;
  let disposed = 0;
  let peakActive = 0;
  let pumpScheduled = false;
  let refPos = { x: 0, z: 0 };
  let refVel = { x: 0, z: 0 };

  function scoreCandidate(item) {
    const px = refPos.x + refVel.x * prefetchSeconds;
    const pz = refPos.z + refVel.z * prefetchSeconds;
    // Distance from current position weighted with projected velocity position.
    const dNow = Math.hypot((item.x ?? 0) - refPos.x, (item.z ?? 0) - refPos.z);
    const dAhead = Math.hypot((item.x ?? 0) - px, (item.z ?? 0) - pz);
    return Math.min(dNow, dAhead * 0.92);
  }

  function schedulePump() {
    if (pumpScheduled) return;
    pumpScheduled = true;
    queueMicrotask(() => {
      pumpScheduled = false;
      pump();
    });
  }

  function resolveWaiters(list, value) {
    for (const w of list) w.resolve(value);
  }

  function rejectWaiters(list, err) {
    for (const w of list) w.reject(err);
  }

  function pump() {
    while (active < maxConcurrent && pending.size > 0) {
      // Explicitly rank pending candidates so the two nearest missing assets go first.
      const ranked = [...pending.values()].sort((a, b) => scoreCandidate(a) - scoreCandidate(b));
      const next = ranked[0];
      pending.delete(next.key);
      if (next.generation !== generation) {
        expired++;
        resolveWaiters(next.waiters, null);
        continue;
      }
      if (cache.has(next.key)) {
        const entry = cache.get(next.key);
        for (const o of next.owners) entry.owners.add(o);
        hits++;
        resolveWaiters(next.waiters, entry.asset);
        continue;
      }
      active++;
      if (active > peakActive) peakActive = active;
      const ticket = {
        key: next.key,
        generation: next.generation,
        owners: new Set(next.owners),
        waiters: next.waiters,
      };
      inFlight.set(next.key, ticket);
      Promise.resolve()
        .then(() => loadFn(next.key))
        .then(
          (asset) => {
            inFlight.delete(next.key);
            active--;
            if (ticket.generation !== generation || ticket.owners.size === 0) {
              expired++;
              disposeFn(asset);
              disposed++;
              resolveWaiters(ticket.waiters, null);
            } else {
              cache.set(next.key, { asset, owners: ticket.owners, key: next.key });
              resolveWaiters(ticket.waiters, asset);
            }
            pump();
          },
          (err) => {
            inFlight.delete(next.key);
            active--;
            rejectWaiters(ticket.waiters, err);
            pump();
          },
        );
    }
  }

  return {
    setView(pos, vel = { x: 0, z: 0 }) {
      refPos = { x: pos.x ?? 0, z: pos.z ?? 0 };
      refVel = { x: vel.x ?? 0, z: vel.z ?? 0 };
    },
    get generation() {
      return generation;
    },
    bumpGeneration() {
      generation++;
      for (const [key, item] of pending) {
        pending.delete(key);
        expired++;
        resolveWaiters(item.waiters, null);
      }
      return generation;
    },
    has(key) {
      return cache.has(key);
    },
    get(key) {
      return cache.get(key)?.asset ?? null;
    },
    owners(key) {
      return cache.get(key)?.owners.size ?? 0;
    },
    request(key, ownerId, { x = 0, z = 0 } = {}) {
      const existing = cache.get(key);
      if (existing) {
        if (ownerId != null) existing.owners.add(ownerId);
        hits++;
        return Promise.resolve(existing.asset);
      }
      if (inFlight.has(key)) {
        const ticket = inFlight.get(key);
        if (ticket.generation === generation) {
          if (ownerId != null) ticket.owners.add(ownerId);
          return new Promise((resolve, reject) => {
            ticket.waiters.push({ resolve, reject });
          });
        }
        // Ticket belongs to an older generation; enqueue a fresh request for the current generation.
      }
      if (pending.has(key)) {
        const item = pending.get(key);
        item.x = x;
        item.z = z;
        item.generation = generation;
        if (ownerId != null) item.owners.add(ownerId);
        return new Promise((resolve, reject) => {
          item.waiters.push({ resolve, reject });
        });
      }
      misses++;
      const owners = new Set();
      if (ownerId != null) owners.add(ownerId);
      const waiters = [];
      const promise = new Promise((resolve, reject) => {
        waiters.push({ resolve, reject });
      });
      pending.set(key, { key, x, z, generation, owners, waiters });
      schedulePump();
      return promise;
    },
    release(key, ownerId) {
      const entry = cache.get(key);
      if (entry) {
        entry.owners.delete(ownerId);
        if (entry.owners.size === 0) {
          cache.delete(key);
          disposeFn(entry.asset);
          disposed++;
          return true;
        }
        return false;
      }
      const p = pending.get(key);
      if (p) {
        p.owners.delete(ownerId);
        if (p.owners.size === 0) {
          pending.delete(key);
          expired++;
          resolveWaiters(p.waiters, null);
        }
      }
      const f = inFlight.get(key);
      if (f) f.owners.delete(ownerId);
      return false;
    },
    releaseOwner(ownerId) {
      let count = 0;
      for (const key of [...cache.keys()]) {
        if (this.release(key, ownerId)) count++;
      }
      for (const key of [...pending.keys()]) {
        const p = pending.get(key);
        if (p?.owners.has(ownerId)) this.release(key, ownerId);
      }
      for (const f of inFlight.values()) f.owners.delete(ownerId);
      return count;
    },
    stats() {
      return {
        generation,
        queued: pending.size,
        active,
        peakActive,
        maxConcurrent,
        resident: cache.size,
        hits,
        misses,
        expired,
        disposed,
      };
    },
  };
}
