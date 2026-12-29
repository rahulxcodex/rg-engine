// Site pads end at 12 m. Keep the flooded side off the southern approach road.
export function shorelines(byId, elevation) {
  const pools = [];
  for (const id of ['C3', 'L1', 'L2', 'L3', 'L4']) {
    const site = byId.get(id);
    if (!site) continue;
    const { x } = site, z = site.z + 30;
    pools.push({ id, x, z, y: elevation(x, z), width: id === 'C3' ? 14 : 24, length: 16 });
  }
  function bank(pool, x, z) {
    return Math.min(pool.width / 2 - Math.abs(x - pool.x), pool.length / 2 - Math.abs(z - pool.z));
  }
  return {
    pools,
    terrain(x, z, dry) {
      for (const pool of pools) {
        const inset = bank(pool, x, z);
        if (inset < -5) continue;
        // Sloped banks allow recovery anywhere, including below the ladders.
        const weight = Math.min(1, (inset + 5) / 4);
        const bed = pool.y - Math.min(2.25, inset * 0.56);
        return dry + weight * (bed - dry);
      }
      return dry;
    },
    depth(x, z) {
      for (const pool of pools) {
        const inset = bank(pool, x, z);
        if (inset > 0) return Math.min(2.25, inset * 0.56);
      }
      return 0;
    },
  };
}
