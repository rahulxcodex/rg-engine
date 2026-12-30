/**
 * Valley renderer diagnostics collector (2 Hz sampling, deduplicated GPU buffers).
 * Tracks memory estimates across geometry, textures, mip chains, render targets,
 * environment probes, shadow/depth buffers, weapon maps, and browser compositor.
 * Hardware driver residency readings remain UNTESTED until supplied externally.
 */

const DEFAULT_SAMPLE_INTERVAL_SEC = 0.5; // 2 Hz

function bytesPerFormat(format, type) {
  // Three.js numeric enum fallbacks keep unit tests free of WebGL constants.
  // RGBAFormat=1023, RGBFormat=1022, RedFormat=1028, DepthFormat=1026.
  // UnsignedByteType=1009, HalfFloatType=1016, FloatType=1015, UnsignedIntType=1014.
  let channels = 4;
  if (format === 1022) channels = 3;
  else if (format === 1028 || format === 1026) channels = 1;
  else if (format === 1030) channels = 2; // RGFormat
  let bpc = 1;
  if (type === 1016) bpc = 2;
  else if (type === 1015 || type === 1014) bpc = 4;
  else if (type === 1012) bpc = 2; // UnsignedShortType
  return channels * bpc;
}

function estimateTextureBytes(tex) {
  if (!tex) return 0;
  const img = tex.image;
  if (!img) return 0;
  const w = img.width || img.naturalWidth || 0;
  const h = img.height || img.naturalHeight || 0;
  if (!w || !h) return 0;
  // Compressed textures carry explicit mip byte lengths in tex.mipmaps.
  if (tex.isCompressedTexture && Array.isArray(tex.mipmaps) && tex.mipmaps.length) {
    let total = 0;
    for (const mip of tex.mipmaps) {
      total += mip?.data?.byteLength ?? 0;
    }
    return total;
  }
  const bpp = bytesPerFormat(tex.format, tex.type);
  const mipFactor = tex.generateMipmaps !== false ? 4 / 3 : 1;
  return Math.round(w * h * bpp * mipFactor);
}

/**
 * Measure unique geometry index and attribute buffers once per underlying buffer.
 * Accepts any Three.js Scene/Object3D graph (or lightweight mock for Node tests).
 */
export function measureUniqueGeometryBytes(roots) {
  const list = Array.isArray(roots) ? roots : [roots];
  const seen = new Set();
  let bytes = 0;
  let uniqueBuffers = 0;
  let geometries = 0;
  const seenGeos = new Set();

  const record = (attr) => {
    if (!attr || !attr.array) return;
    const key = attr.array.buffer ?? attr.uuid ?? attr;
    if (seen.has(key)) return;
    seen.add(key);
    uniqueBuffers++;
    bytes += attr.array.byteLength ?? 0;
  };

  for (const root of list) {
    root?.traverse?.((obj) => {
      const geo = obj.geometry;
      if (!geo) return;
      if (!seenGeos.has(geo.uuid ?? geo)) {
        seenGeos.add(geo.uuid ?? geo);
        geometries++;
      }
      if (geo.index) record(geo.index);
      const attrs = geo.attributes ?? {};
      for (const name of Object.keys(attrs)) record(attrs[name]);
    });
  }

  return { bytes, uniqueBuffers, geometries };
}

/**
 * Collect unique texture sources across one or more scene graphs.
 */
export function measureUniqueTextures(roots, extraTextures = [], sharedSources = new Set(), sharedTextures = new Set()) {
  const list = Array.isArray(roots) ? roots : [roots];
  let bytes = 0;
  let mipBytes = 0;
  let textureCount = 0;
  let sourceCount = 0;

  const visitTex = (tex) => {
    if (!tex) return;
    const texKey = tex.uuid ?? tex;
    if (sharedTextures.has(texKey)) return;
    sharedTextures.add(texKey);
    textureCount++;
    const srcKey = tex.source?.uuid ?? tex.image ?? texKey;
    if (sharedSources.has(srcKey)) return;
    sharedSources.add(srcKey);
    sourceCount++;
    const est = estimateTextureBytes(tex);
    bytes += est;
    if (!tex.isCompressedTexture && tex.generateMipmaps !== false) {
      mipBytes += Math.round(est * 0.25); // extra ~1/3 above base level (0.25 of total)
    }
  };

  const visitMat = (mat) => {
    if (!mat) return;
    for (const slot of [
      'map',
      'normalMap',
      'roughnessMap',
      'metalnessMap',
      'emissiveMap',
      'aoMap',
      'alphaMap',
      'bumpMap',
    ]) {
      visitTex(mat[slot]);
    }
  };

  for (const root of list) {
    root?.traverse?.((obj) => {
      if (!obj.material) return;
      if (Array.isArray(obj.material)) obj.material.forEach(visitMat);
      else visitMat(obj.material);
    });
  }
  for (const t of extraTextures) visitTex(t);

  return { bytes, mipBytes, textureCount, sourceCount };
}

export function estimateRenderTargetBytes(rt, isCube = false) {
  if (!rt) return 0;
  const w = rt.width ?? 0;
  const h = rt.height ?? 0;
  if (!w || !h) return 0;
  const faces = isCube ? 6 : 1;
  const colorTex = rt.texture ?? rt.textures?.[0];
  const bpp = bytesPerFormat(colorTex?.format, colorTex?.type);
  const mipFactor = colorTex?.generateMipmaps ? 4 / 3 : 1;
  let total = Math.round(w * h * faces * bpp * mipFactor);
  if (rt.depthBuffer || rt.depthTexture) {
    total += Math.round(w * h * faces * 4); // 24/32-bit depth attachment estimate
  }
  return total;
}

export function createDiagnostics({
  sampleIntervalSec = DEFAULT_SAMPLE_INTERVAL_SEC,
  enabled = false,
} = {}) {
  let lastSampleSec = -Infinity;
  let latest = null;
  const history = [];

  function sample({
    seconds = 0,
    renderer = null,
    scene = null,
    weaponScene = null,
    renderTargets = [],
    envProbes = [],
    shadowMaps = [],
    liveTrees = 0,
    impostorTrees = 0,
    visibleBuildings = 0,
    activeCast = 0,
    streaming = null,
    low = true,
    force = false,
  } = {}) {
    if (seconds < lastSampleSec) lastSampleSec = -Infinity;
    if (!force && seconds - lastSampleSec < sampleIntervalSec) return latest;
    lastSampleSec = seconds;

    const info = renderer?.info;
    const width = renderer?.domElement?.width ?? 0;
    const height = renderer?.domElement?.height ?? 0;

    // Deduplicate geometry buffers and textures across BOTH scenes together.
    const combinedGeo = measureUniqueGeometryBytes([scene, weaponScene]);
    const sharedSources = new Set();
    const sharedTextures = new Set();
    const worldTex = measureUniqueTextures(scene, [], sharedSources, sharedTextures);
    const weaponTex = measureUniqueTextures(weaponScene, [], sharedSources, sharedTextures);

    let renderTargetBytes = 0;
    for (const rt of renderTargets) renderTargetBytes += estimateRenderTargetBytes(rt, false);

    let environmentProbeBytes = 0;
    for (const probe of envProbes) {
      environmentProbeBytes += estimateRenderTargetBytes(probe?.target ?? probe, true);
    }

    let shadowAndDepthBytes = 0;
    for (const sm of shadowMaps) {
      const w = sm?.map?.width ?? sm?.width ?? 0;
      const h = sm?.map?.height ?? sm?.height ?? 0;
      if (w && h) shadowAndDepthBytes += w * h * 4;
    }

    // Browser compositor estimate: double-buffered RGBA8 backbuffer + depth.
    const compositorBytes = width * height * (4 * 2 + 4);
    const geometryBufferBytes = combinedGeo.bytes;
    const textureBytes = worldTex.bytes;
    const weaponMapBytes = weaponTex.bytes;
    const totalEstimatedGpuBytes =
      geometryBufferBytes +
      textureBytes +
      weaponMapBytes +
      renderTargetBytes +
      environmentProbeBytes +
      shadowAndDepthBytes +
      compositorBytes;

    latest = {
      seconds,
      hz: sampleIntervalSec > 0 ? 1 / sampleIntervalSec : 0,
      preset: low ? 'low' : 'high',
      renderBuffer: { width, height },
      rendererInfo: {
        geometries: info?.memory?.geometries ?? combinedGeo.geometries,
        textures: info?.memory?.textures ?? sharedTextures.size,
        calls: info?.render?.calls ?? 0,
        triangles: info?.render?.triangles ?? 0,
      },
      counts: {
        liveTrees,
        impostorTrees,
        visibleBuildings,
        activeCast,
        textureSourceCount: sharedSources.size,
        uniqueBuffers: combinedGeo.uniqueBuffers,
      },
      bytes: {
        geometryBufferBytes,
        textureBytes,
        mipChainBytes: worldTex.mipBytes + weaponTex.mipBytes,
        renderTargetBytes,
        environmentProbeBytes,
        shadowAndDepthBytes,
        weaponMapBytes,
        compositorBytes,
        totalEstimatedGpuBytes,
        driverAllocatedBytes: null,
        driverStatus: 'UNTESTED',
      },
      streaming: streaming ? { ...streaming } : null,
    };

    history.push(latest);
    if (history.length > 240) history.shift();
    return latest;
  }

  return {
    enabled,
    sample,
    latest: () => latest,
    history: () => history.slice(),
    reset() {
      lastSampleSec = -Infinity;
      latest = null;
      history.length = 0;
    },
  };
}

export function formatDiagnosticsCsvHeader() {
  return [
    'seconds',
    'preset',
    'width',
    'height',
    'calls',
    'triangles',
    'live_trees',
    'impostor_trees',
    'visible_buildings',
    'active_cast',
    'texture_sources',
    'unique_buffers',
    'geo_mib',
    'tex_mib',
    'mip_mib',
    'rt_mib',
    'probe_mib',
    'shadow_depth_mib',
    'weapon_mib',
    'compositor_mib',
    'total_est_mib',
    'driver_status',
  ].join(',');
}

const toMiB = (b) => (b / (1024 * 1024)).toFixed(2);

export function formatDiagnosticsCsvRow(snap) {
  if (!snap) return '';
  return [
    snap.seconds.toFixed(2),
    snap.preset,
    snap.renderBuffer.width,
    snap.renderBuffer.height,
    snap.rendererInfo.calls,
    snap.rendererInfo.triangles,
    snap.counts.liveTrees,
    snap.counts.impostorTrees,
    snap.counts.visibleBuildings,
    snap.counts.activeCast,
    snap.counts.textureSourceCount,
    snap.counts.uniqueBuffers,
    toMiB(snap.bytes.geometryBufferBytes),
    toMiB(snap.bytes.textureBytes),
    toMiB(snap.bytes.mipChainBytes),
    toMiB(snap.bytes.renderTargetBytes),
    toMiB(snap.bytes.environmentProbeBytes),
    toMiB(snap.bytes.shadowAndDepthBytes),
    toMiB(snap.bytes.weaponMapBytes),
    toMiB(snap.bytes.compositorBytes),
    toMiB(snap.bytes.totalEstimatedGpuBytes),
    snap.bytes.driverStatus,
  ].join(',');
}
