// Fill the spaces between authored sites with irregular stands and open meadows.
// Use a separate seed so changes here never move the original trees or gates.
export function plantGroves({ width, depth, ground, water, roadDist, sites, walls, trees, footprints = [] }) {
  let seed = 73519;
  const random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  const grid = new Map();
  const key = (x, z) => Math.floor(x / 32) + 1024 * Math.floor(z / 32);
  function index(w) {
    const rx = w.w / 2 + 3.5,
      rz = w.d / 2 + 3.5;
    for (let i = Math.floor((w.x - rx) / 32); i <= Math.floor((w.x + rx) / 32); i++)
      for (let j = Math.floor((w.z - rz) / 32); j <= Math.floor((w.z + rz) / 32); j++) {
        const k = i + j * 1024;
        if (!grid.has(k)) grid.set(k, []);
        grid.get(k).push(w);
      }
  }
  walls.forEach(index);
  for (const { x, z, r } of footprints) index({ x, z, w: 2 * r, d: 2 * r });
  function occupied(x, z) {
    return grid
      .get(key(x, z))
      ?.some((w) => Math.abs(x - w.x) < w.w / 2 + 3.5 && Math.abs(z - w.z) < w.d / 2 + 3.5);
  }
  for (let row = 0; row < depth; row += 160)
    for (let col = 0; col < width; col += 160) {
      if (random() < 0.23) continue;
      const cx = col + 160 * random(),
        cz = row + 160 * random();
      const pineChance = random() < 0.55 ? 0.86 : 0.28;
      const count = 12 + Math.floor(random() * 18);
      for (let i = 0; i < count; i++) {
        const angle = random() * Math.PI * 2,
          r = 5 + random() * 56;
        const x = cx + r * Math.sin(angle),
          z = cz + r * Math.cos(angle);
        if (x < 5 || z < 5 || x > width - 5 || z > depth - 5 || occupied(x, z)) continue;
        if (x > 910 && x < 1725 && z > 900 && z < 1430) continue;
        if (
          water.depth(x, z) > 0 ||
          roadDist(x, z) < 7 ||
          sites.some((s) => Math.abs(x - s.x) < 22 && Math.abs(z - s.z) < 22)
        )
          continue;
        trees.push({
          x,
          z,
          y: ground(x, z),
          angle,
          type: random() < pineChance ? 'pine' : 'birch',
          size: 0.58 + random() * 0.72,
        });
        const trunk = { x, z, w: 0.44, d: 0.44 };
        walls.push(trunk);
        index(trunk);
      }
    }
}

// Sample broad contact shade at terrain vertices. Shared world coordinates keep
// adjacent tiles continuous without extra shadow maps or transparent decals.
export function groundShade(world) {
  const grid = new Map();
  const key = (i, j) => i + j * 2048;
  function cast(x, z, w, d, reach, depth) {
    const patch = { x, z, w, d, reach, depth };
    for (let i = Math.floor((x - w - reach) / 8); i <= Math.floor((x + w + reach) / 8); i++)
      for (let j = Math.floor((z - d - reach) / 8); j <= Math.floor((z + d + reach) / 8); j++) {
        const k = key(i, j);
        if (!grid.has(k)) grid.set(k, []);
        grid.get(k).push(patch);
      }
  }
  for (const t of world.trees) cast(t.x, t.z, 0, 0, Math.max(3, t.size * 6), 0.58);
  for (const s of world.sites) cast(s.x, s.z, s.hx ?? s.w / 2, s.hz ?? s.d / 2, 4, 0.62);
  for (const h of world.neighborhood.footprints) cast(h.x, h.z, h.r * 0.52, h.r * 0.52, 4, 0.56);
  return (x, z) => {
    const nearby = grid.get(key(Math.floor(x / 8), Math.floor(z / 8)));
    if (!nearby) return 1;
    let shade = 0;
    for (const p of nearby) {
      const dx = Math.max(0, Math.abs(x - p.x) - p.w),
        dz = Math.max(0, Math.abs(z - p.z) - p.d);
      const fade = Math.max(0, 1 - (dx * dx + dz * dz) / (p.reach * p.reach));
      shade = Math.max(shade, p.depth * fade * fade);
    }
    return 1 - shade;
  };
}
