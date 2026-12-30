/**
 * Continuous C^1 Karst Valley elevation field, micro-relief, and ground masks.
 * Single source of truth shared between terrain meshes, road curbs, vegetation
 * exclusions, building/vehicle grounding, and player/enemy collision.
 *
 * Mirrors blender/scripts/phase11_map/build_karst_valley_map.py and landscape.py.
 */

export function smoothstep(t) {
  const c = t < 0 ? 0 : t > 1 ? 1 : t;
  return c * c * (3 - 2 * c);
}

export function clamp01(t) {
  return t < 0 ? 0 : t > 1 ? 1 : t;
}

export function pointToSegDist(px, py, ax, ay, bx, by) {
  const dx = bx - ax;
  const dy = by - ay;
  const denom = dx * dx + dy * dy;
  if (denom < 1e-12) return Math.hypot(px - ax, py - ay);
  const t = clamp01(((px - ax) * dx + (py - ay) * dy) / denom);
  return Math.hypot(px - (ax + t * dx), py - (ay + t * dy));
}

function pointToPolyDist(px, py, pts) {
  let best = Infinity;
  for (let i = 0; i < pts.length - 1; i++) {
    const d = pointToSegDist(px, py, pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1]);
    if (d < best) best = d;
  }
  return best;
}

function gauss2(x, y, cx, cy, sx, sy) {
  const dx = (x - cx) / sx;
  const dy = (y - cy) / sy;
  return Math.exp(-(dx * dx + dy * dy));
}

function hash2(ix, iy) {
  const n = Math.sin(ix * 127.1 + iy * 311.7) * 43758.5453123;
  return n - Math.floor(n);
}

function vnoise(x, y) {
  const ix = Math.floor(x);
  const iy = Math.floor(y);
  const fx = x - ix;
  const fy = y - iy;
  const ux = fx * fx * (3 - 2 * fx);
  const uy = fy * fy * (3 - 2 * fy);
  const a = hash2(ix, iy);
  const b = hash2(ix + 1, iy);
  const c = hash2(ix, iy + 1);
  const d = hash2(ix + 1, iy + 1);
  return a + (b - a) * ux + (c - a) * uy + (a - b - c + d) * ux * uy;
}

function ridgeFbm(x, y) {
  let val = 0;
  let amp = 1.0;
  let freq = 0.00085;
  let ang = 0.42;
  for (let oct = 0; oct < 5; oct++) {
    const ca = Math.cos(ang);
    const sa = Math.sin(ang);
    const rx = (x * ca - y * sa) * freq + oct * 17.3;
    const ry = (x * sa + y * ca) * freq - oct * 11.7;
    const n = Math.sin(rx + Math.sin(ry * 1.13)) * Math.cos(ry * 0.91 - Math.cos(rx * 0.87));
    val += (1 - Math.abs(n)) * amp;
    amp *= 0.5;
    freq *= 2.05;
    ang += 0.53;
  }
  return val;
}

export const DAM_CREST_PTS = [
  [6330, 5320],
  [6580, 5520],
  [6870, 5620],
  [7140, 5650],
];

export const LAKE_VELA = { cx: 4980, cy: 5050, rx: 560, ry: 420, z: 152.0 };
export const E4_SUMP = { cx: 510, cy: 3680, rx: 80, ry: 65, z: 53.0 };
export const PLUNGE_CENTER = [6860, 5020];
export const PLUNGE_RADIUS = 210;
export const PIT_CENTER = [1640, 2480];
export const PIT_RADIUS = 230;
export const BOWL_CENTER = [3820, 4520];
export const BOWL_RADIUS = 195;
export const BRIDGE_CROSS_XY = [1046.1, 3011.8];
export const CIVIC_SQUARE_CENTER = [2980, 3020];

export function createWorldField(world) {
  const sites = world.sites;
  const ab = sites.filter((a) => a.id[0] === "A" || a.id[0] === "B");
  const cd = sites.filter((a) => a.id[0] === "C" || a.id[0] === "D");
  const ea = sites.filter((a) => a.id[0] === "E");
  const fgh = sites.filter((a) => a.id[0] === "F" || a.id[0] === "G" || a.id[0] === "H");
  const allAnchors = sites.map((a) => [a.east_m, a.north_m, a.elev_m, a.id]);
  const ijklAnchors = sites.filter((a) => "IJKL".includes(a.id[0])).map((a) => [a.east_m, a.north_m]);
  const arrival = world.features?.arrival_hut_pos || [7860, 5480, 174];
  const lakeCx = world.features?.lake_center_m?.[0] ?? LAKE_VELA.cx;
  const lakeCy = world.features?.lake_center_m?.[1] ?? LAKE_VELA.cy;
  const lakeRx = world.features?.lake_radii_m?.[0] ?? LAKE_VELA.rx;
  const lakeRy = world.features?.lake_radii_m?.[1] ?? LAKE_VELA.ry;
  const lakeZ = world.features?.lake_surface_m ?? LAKE_VELA.z;

  const lakeDist = (x, y) => {
    const dx = (x - lakeCx) / lakeRx;
    const dy = (y - lakeCy) / lakeRy;
    const ang = Math.atan2(dy, dx);
    const wobble = 0.14 * Math.sin(ang * 3.0 + 0.7) + 0.08 * Math.cos(ang * 5.0);
    return Math.hypot(dx, dy) + wobble;
  };

  // Build spatial bucket index of ground route segments for fast O(1)-ish mask evaluation
  const groundRoutes = world.routes.filter((r) => !["lift", "overhead"].includes(r.kind));
  const segs = [];
  for (const r of groundRoutes) {
    const pts = r.points;
    for (let i = 0; i < pts.length - 1; i++) {
      const ax = pts[i].east_m;
      const ay = pts[i].north_m;
      const bx = pts[i + 1].east_m;
      const by = pts[i + 1].north_m;
      const dx = bx - ax;
      const dy = by - ay;
      segs.push({
        ax,
        ay,
        dx,
        dy,
        lenSq: Math.max(dx * dx + dy * dy, 1e-9),
        halfW: r.width_m * 0.5,
        kind: r.kind,
        minX: Math.min(ax, bx) - r.width_m - 6,
        maxX: Math.max(ax, bx) + r.width_m + 6,
        minY: Math.min(ay, by) - r.width_m - 6,
        maxY: Math.max(ay, by) + r.width_m + 6,
      });
    }
  }

  // Site flat pads matching landscape.py
  const padSites = [];
  sites.forEach((a, i) => {
    padSites.push({ x: a.east_m, y: a.north_m, w: 20 + (i % 4) * 3, h: 16 + (i % 3) * 3 });
  });
  for (const o of world.objects) {
    if (o.role === "homes") padSites.push({ x: o.x, y: o.z, w: 11, h: 9 });
    else if (o.role === "vehicles") padSites.push({ x: o.x, y: o.z, w: 4, h: 3 });
  }

  const CELL = 200;
  const segBuckets = new Map();
  for (const s of segs) {
    const x0 = Math.floor(s.minX / CELL);
    const x1 = Math.floor(s.maxX / CELL);
    const y0 = Math.floor(s.minY / CELL);
    const y1 = Math.floor(s.maxY / CELL);
    for (let by = y0; by <= y1; by++) {
      for (let bx = x0; bx <= x1; bx++) {
        const key = bx * 1024 + by;
        let arr = segBuckets.get(key);
        if (!arr) {
          arr = [];
          segBuckets.set(key, arr);
        }
        arr.push(s);
      }
    }
  }
  const padBuckets = new Map();
  for (const p of padSites) {
    const key = Math.floor(p.x / CELL) * 1024 + Math.floor(p.y / CELL);
    let arr = padBuckets.get(key);
    if (!arr) {
      arr = [];
      padBuckets.set(key, arr);
    }
    arr.push(p);
  }

  function elevAB(x, y) {
    let num = 0, den = 0, nearD = Infinity, nearZ = 190;
    for (let i = 0; i < ab.length; i++) {
      const a = ab[i];
      const dx = x - a.east_m;
      const dy = y - a.north_m;
      const d2 = dx * dx + dy * dy;
      if (d2 < 4) return a.elev_m;
      const d = Math.sqrt(d2);
      if (d < nearD) {
        nearD = d;
        nearZ = a.elev_m;
      }
      const rad = a.id === "A2" || a.id === "A3" ? 540 : 680;
      const w = 1 / Math.pow(1 + d2 / (rad * rad), 2.2);
      num += w * a.elev_m;
      den += w;
    }
    const base = den > 0 ? num / den : 190;
    const und =
      (Math.sin(x * 0.0042) * Math.cos(y * 0.0045) * 9.0 +
        Math.sin(x * 0.011 + y * 0.008) * 3.0) *
      smoothstep((nearD - 36) / 95);
    const db = Math.hypot(x - BOWL_CENTER[0], y - BOWL_CENTER[1]);
    const bowl = db < BOWL_RADIUS ? Math.pow(1 - db / BOWL_RADIUS, 2) * 24 : 0;
    const dTun = pointToSegDist(x, y, 550, 4310, 1230, 4600);
    const tunnelCut =
      dTun < 70 && x > 580 && x < 1200 ? Math.pow(1 - dTun / 70, 2) * 6.5 : 0;
    let h = base + und - bowl - tunnelCut;
    if (nearD < 78) h = nearZ + (h - nearZ) * smoothstep((nearD - 40) / 38);
    return h;
  }

  function elevCD(x, y) {
    let num = 0, den = 0, nearD = Infinity, nearZ = 154;
    for (let i = 0; i < cd.length; i++) {
      const a = cd[i];
      const dx = x - a.east_m;
      const dy = y - a.north_m;
      const d2 = dx * dx + dy * dy;
      if (d2 < 4) return a.elev_m;
      const d = Math.sqrt(d2);
      if (d < nearD) {
        nearD = d;
        nearZ = a.elev_m;
      }
      const rad = a.id === "C3" || a.id === "D4" ? 520 : 680;
      const w = 1 / Math.pow(1 + d2 / (rad * rad), 2.1);
      num += w * a.elev_m;
      den += w;
    }
    const base = den > 0 ? num / den : 154;
    const und =
      (Math.sin(x * 0.0046) * Math.cos(y * 0.0043) * 5.2 +
        Math.sin(x * 0.011 - y * 0.009) * 1.8) *
      smoothstep((nearD - 38) / 95);
    let h = base + und;
    const ld = lakeDist(x, y);
    if (ld < 1.18) {
      const t = smoothstep(1 - ld / 1.18);
      const targetBed = lakeZ - 1.4 - 9.5 * Math.pow(Math.max(0, 1 - ld / 1.02), 1.15);
      h = ld < 1.02 ? Math.min(h, targetBed) : h * (1 - t * 0.85) + (lakeZ + 1.2) * (t * 0.85);
    }
    const dHut = Math.hypot(x - arrival[0], y - arrival[1]);
    if (dHut < 260) {
      const wh = smoothstep(1 - dHut / 260);
      h = h * (1 - wh) + arrival[2] * wh;
    }
    const dCrest = pointToPolyDist(x, y, DAM_CREST_PTS);
    if (dCrest < 110) {
      const wc = smoothstep(1 - dCrest / 110);
      h = h * (1 - wc * 0.72) + 163.5 * (wc * 0.72);
    }
    const dp = Math.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1]);
    if (dp < PLUNGE_RADIUS) {
      h -= Math.pow(smoothstep(1 - dp / PLUNGE_RADIUS), 1.25) * 28;
    }
    if (nearD < 72) h = nearZ + (h - nearZ) * smoothstep((nearD - 38) / 34);
    return h;
  }

  function elevE(x, y) {
    let num = 0, den = 0, nearD = Infinity, nearZ = 100;
    for (let i = 0; i < ea.length; i++) {
      const a = ea[i];
      const dx = x - a.east_m;
      const dy = y - a.north_m;
      const d2 = dx * dx + dy * dy;
      if (d2 < 4) return a.elev_m;
      const d = Math.sqrt(d2);
      if (d < nearD) {
        nearD = d;
        nearZ = a.elev_m;
      }
      const rad = a.id === "E3" ? 520 : 680;
      const w = 1 / Math.pow(1 + d2 / (rad * rad), 2.1);
      num += w * a.elev_m;
      den += w;
    }
    const base = den > 0 ? num / den : 100;
    const und =
      (Math.sin(x * 0.0046) * Math.cos(y * 0.0043) * 5.0 +
        Math.sin(x * 0.011 - y * 0.009) * 1.6) *
      smoothstep((nearD - 38) / 95);
    let h = base + und;
    const dpit = Math.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1]);
    if (dpit < PIT_RADIUS) {
      const t = 1 - dpit / PIT_RADIUS;
      h -= (Math.floor(t * 4) * 0.25 * 0.55 + t * 0.45) * 22;
    }
    const dBr = Math.hypot(x - BRIDGE_CROSS_XY[0], y - BRIDGE_CROSS_XY[1]);
    if (dBr < 130) {
      const wb = smoothstep(1 - dBr / 130);
      h = h * (1 - wb * 0.85) + 84.4 * (wb * 0.85);
    }
    if (nearD < 70) h = nearZ + (h - nearZ) * smoothstep((nearD - 34) / 36);
    return h;
  }

  function elevFGH(x, y) {
    let num = 0, den = 0, nearD = Infinity, nearZ = 44;
    for (let i = 0; i < fgh.length; i++) {
      const a = fgh[i];
      const dx = x - a.east_m;
      const dy = y - a.north_m;
      const d2 = dx * dx + dy * dy;
      if (d2 < 4) return a.elev_m;
      const d = Math.sqrt(d2);
      if (d < nearD) {
        nearD = d;
        nearZ = a.elev_m;
      }
      const rad =
        a.id === "F1" || a.id === "F4" || a.id === "G1" || a.id === "G4" ? 640 : 560;
      const w = 1 / Math.pow(1 + d2 / (rad * rad), 2.2);
      num += w * a.elev_m;
      den += w;
    }
    const base = den > 0 ? num / den : 44;
    const hFlat = 1 - 0.72 * smoothstep((x - 5950) / 450);
    const und =
      (Math.sin(x * 0.0044) * Math.cos(y * 0.0042) * 4.2 +
        (ridgeFbm(x * 1.4, y * 1.4) - 0.9) * 3.8) *
      hFlat *
      smoothstep((nearD - 38) / 90);
    let h = base + und;
    if (x < 4100) {
      const dSq = Math.hypot(x - CIVIC_SQUARE_CENTER[0], y - CIVIC_SQUARE_CENTER[1]);
      if (dSq < 620) {
        const wf = smoothstep(1 - dSq / 620) * 0.52;
        h = h * (1 - wf) + Math.round(h / 4.5) * 4.5 * wf;
      }
    }
    const dUp = pointToSegDist(x, y, 6755, 2521, 7095, 2648);
    if (dUp < 24) {
      const wu = smoothstep(1 - dUp / 24);
      h = h * (1 - wu) + 25.5 * wu;
    }
    if (nearD < 72) h = nearZ + (h - nearZ) * smoothstep((nearD - 36) / 36);
    return h;
  }

  function elevIJKL(x, y) {
    let base;
    if (x < 2000) base = 18;
    else if (x < 4000) base = 18 - 3 * smoothstep((x - 2000) / 2000);
    else if (x < 6000) base = 15 - 6 * smoothstep((x - 4000) / 2000);
    else base = 9 - 6.6 * smoothstep((x - 6000) / 620);
    const ridge =
      Math.sin(x * 0.0038 + y * 0.0031) * Math.cos(y * 0.0044 - x * 0.0019) * 1.15 +
      Math.sin(x * 0.01 - y * 0.008) * 0.35;
    let minD2 = 127 * 127;
    for (let i = 0; i < ijklAnchors.length; i++) {
      const dx = x - ijklAnchors[i][0];
      const dy = y - ijklAnchors[i][1];
      const d2 = dx * dx + dy * dy;
      if (d2 < minD2) minD2 = d2;
    }
    const minD = Math.sqrt(minD2);
    let z = base + ridge * smoothstep((minD - 32) / 95);
    if (x > 6020 && y < 2100) {
      let basin = gauss2(x, y, 6850, 1460, 260, 210);
      const dCh = Math.min(
        pointToSegDist(x, y, 6240, 880, 6850, 1280),
        pointToSegDist(x, y, 6850, 1280, 7420, 560),
        pointToSegDist(x, y, 7420, 560, 7730, 1220),
      );
      if (dCh < 155) basin = Math.max(basin, smoothstep(1 - dCh / 155));
      z -= basin * 4.8;
      for (const [sx, sy, sr] of [
        [6220, 950, 38],
        [6675, 1500, 32],
        [7710, 1280, 42],
      ]) {
        const ds = Math.hypot(x - sx, y - sy);
        if (ds < sr) z = Math.max(z, 0.35 + (1 - ds / sr) * 0.25);
      }
    }
    return z;
  }

  function rowNorth(x, y) {
    const t = smoothstep((x - 3840) / 320);
    return elevAB(x, y) * (1 - t) + elevCD(x, y) * t;
  }

  function rowMid(x, y) {
    const t = smoothstep((x - 1840) / 320);
    return elevE(x, y) * (1 - t) + elevFGH(x, y) * t;
  }

  function baseElevation(x, y) {
    const cx = x < 0 ? 0 : x > 8000 ? 8000 : x;
    const cy = y < 0 ? 0 : y > 6000 ? 6000 : y;
    if (cy <= 1840) return elevIJKL(cx, cy);
    if (cy >= 4160) return rowNorth(cx, cy);
    if (cy >= 2160 && cy <= 3840) return rowMid(cx, cy);
    if (cy < 2160) {
      const t = smoothstep((cy - 1840) / 320);
      return elevIJKL(cx, cy) * (1 - t) + rowMid(cx, cy) * t;
    }
    const t = smoothstep((cy - 3840) / 320);
    return rowMid(cx, cy) * (1 - t) + rowNorth(cx, cy) * t;
  }

  function voidPreserve(x, y, z) {
    if (x > 6020 && y < 2050 && z < 0.8) return 0;
    const dx = (x - lakeCx) / lakeRx;
    const dy = (y - lakeCy) / lakeRy;
    if (dx * dx + dy * dy < 1.15) return 0;
    if (Math.hypot(x - PLUNGE_CENTER[0], y - PLUNGE_CENTER[1]) < PLUNGE_RADIUS * 0.85) return 0;
    if (Math.hypot(x - PIT_CENTER[0], y - PIT_CENTER[1]) < PIT_RADIUS * 0.65) return 0;
    return 1;
  }

  function queryNearbySegs(x, y) {
    const key = Math.floor(x / CELL) * 1024 + Math.floor(y / CELL);
    return segBuckets.get(key) || null;
  }

  function queryNearbyPads(x, y) {
    const bx = Math.floor(x / CELL);
    const by = Math.floor(y / CELL);
    const out = [];
    for (let dy = -1; dy <= 1; dy++) {
      for (let dx = -1; dx <= 1; dx++) {
        const arr = padBuckets.get((bx + dx) * 1024 + (by + dy));
        if (arr) for (let i = 0; i < arr.length; i++) out.push(arr[i]);
      }
    }
    return out;
  }

  function routeDistance(x, y) {
    const local = queryNearbySegs(x, y);
    if (!local) return 100;
    let best = 100;
    for (let i = 0; i < local.length; i++) {
      const s = local[i];
      if (x < s.minX || x > s.maxX || y < s.minY || y > s.maxY) continue;
      const t = clamp01(((x - s.ax) * s.dx + (y - s.ay) * s.dy) / s.lenSq);
      const d = Math.hypot(x - s.ax - t * s.dx, y - s.ay - t * s.dy) - s.halfW;
      if (d < best) best = d;
    }
    return best;
  }

  /**
   * Sample exact height + all 7 biome/road masks at world (x, y = east_m, north_m).
   * Matches landscape.py micro-relief so rendered terrain and physics height match 1:1.
   */
  function sampleFull(x, y, localPads = null) {
    const baseZ = baseElevation(x, y);
    const grain = Math.sin(x * 0.83 + y * 0.62) * Math.cos(y * 0.95 - x * 0.28);
    const ripple = Math.sin(0.16 * x + 0.24 * y) + Math.cos(0.19 * y - 0.14 * x);
    const patch =
      Math.cos(0.025 * x + 0.051 * y) + Math.sin(0.073 * x - 0.038 * y) + ripple * 0.35;

    let dist = 100;
    let asphalt = 0;
    let rail = 0;
    let foot = 0;
    let service = 0;
    let tyre = 0;
    const local = queryNearbySegs(x, y);
    if (local) {
      for (let i = 0; i < local.length; i++) {
        const s = local[i];
        if (x < s.minX || x > s.maxX || y < s.minY || y > s.maxY) continue;
        const t = clamp01(((x - s.ax) * s.dx + (y - s.ay) * s.dy) / s.lenSq);
        const d = Math.hypot(x - s.ax - t * s.dx, y - s.ay - t * s.dy);
        const edge = d - s.halfW;
        if (edge < dist) dist = edge;
        if (s.kind === "road") {
          const a = clamp01(s.halfW - d + 0.42 + 0.22 * grain);
          if (a > asphalt) asphalt = a;
        } else if (s.kind === "rail") {
          const rl = clamp01(s.halfW - d + 0.65);
          if (rl > rail) rail = rl;
        } else if (s.kind === "service") {
          const sv = clamp01(s.halfW - d + 0.35 + 0.18 * grain);
          if (sv > service) service = sv;
        } else if (s.kind === "foot") {
          const ft = clamp01(s.halfW - d + 0.25 + 0.15 * grain);
          if (ft > foot) foot = ft;
        }
        if (s.halfW > 1.4 && s.kind !== "foot") {
          const ty = clamp01(1 - Math.abs(d - 0.95) * 1.8);
          if (ty > tyre) tyre = ty;
        }
      }
    }

    let yard = 0;
    const pads = localPads || queryNearbyPads(x, y);
    for (let i = 0; i < pads.length; i++) {
      const p = pads[i];
      if (Math.abs(x - p.x) > 40 || Math.abs(y - p.y) > 40) continue;
      const edge = Math.max(Math.abs(x - p.x + 0.18 * (y - p.y)) - p.w, Math.abs(y - p.y) - p.h);
      if (edge < 5) {
        const yv = clamp01(0.65 - edge * 0.4 + ripple * 0.25 + grain * 0.3);
        if (yv > yard) yard = yv;
      }
    }

    const ditch = clamp01(1 - Math.abs(dist - 1.65 + 0.24 * ripple) * 0.83);
    const wear = clamp01(0.65 - dist + 0.35 * ripple);
    const pits = clamp01((grain - 0.66) * 3) * wear;
    const vp = voidPreserve(x, y, baseZ);

    const z =
      baseZ +
      (0.13 * ripple + 0.06 * grain + 0.26 * patch) * clamp01(dist / 6) * (1 - yard) * vp -
      (0.24 * ditch + 0.055 * tyre + 0.11 * pits) * (1 - yard) * vp;

    const forestCore = (x >= 1850 && y >= 4000) || (x < 3900 && y < 4000);
    const woods = clamp01((forestCore ? 0.72 + 0.14 * patch : 0.28 + 0.12 * patch));
    const extraDrain =
      (x > 6050 && y < 2050 && z < 1.2) ||
      (x > 4200 && x < 5700 && y > 4400 && y < 5600 && z < 153.5)
        ? 0.9
        : 0;
    const extraDust =
      x < 2000 && y >= 2000 && y < 4000 ? 0.42 : x >= 4000 && x < 6000 && y < 2000 ? 0.16 : 0.05;

    return {
      z,
      dist,
      dust: clamp01(0.45 + 0.32 * patch + extraDust),
      litter: woods,
      moss: woods * clamp01(0.33 + 0.45 * patch),
      drainage: clamp01(ditch + 0.6 * pits + woods * clamp01(-patch - 0.9) + extraDrain),
      apron: yard,
      ballast: clamp01(wear + 0.55 * yard + 0.33 * tyre + 0.23 * grain * yard + rail * 0.85 + service * 0.55 + foot * 0.25),
      road: asphalt * (1 - 0.6 * pits - 0.22 * tyre),
      rail,
      service,
      foot,
      forest: forestCore,
    };
  }

  function height(x, z) {
    return sampleFull(x, z).z;
  }

  function normalAt(x, z, eps = 0.5) {
    const hl = height(x - eps, z);
    const hr = height(x + eps, z);
    const hd = height(x, z - eps);
    const hu = height(x, z + eps);
    // Three.js space: +X = east, +Y = up, +Z = -north
    const nx = hl - hr;
    const ny = 2 * eps;
    const nz = hu - hd;
    const len = Math.hypot(nx, ny, nz) || 1;
    return [nx / len, ny / len, nz / len];
  }

  function isWater(x, z) {
    if (x > 6020 && z < 2050 && height(x, z) < 0.05) return true;
    if (z > 4400 && lakeDist(x, z) < 1.02 && height(x, z) < lakeZ + 0.05) return true;
    if (Math.hypot((x - E4_SUMP.cx) / E4_SUMP.rx, (z - E4_SUMP.cy) / E4_SUMP.ry) < 1.02) return true;
    return false;
  }

  return {
    height,
    baseElevation,
    sampleFull,
    normalAt,
    routeDistance,
    queryNearbyPads,
    lakeDist,
    isWater,
    lake: { cx: lakeCx, cy: lakeCy, rx: lakeRx, ry: lakeRy, z: lakeZ },
    sump: E4_SUMP,
    damPts: DAM_CREST_PTS,
    groundRoutes,
  };
}
