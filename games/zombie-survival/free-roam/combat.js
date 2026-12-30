// A rifle round can cross one pane or retracting panel. Never discard
// a second intersection just because it belongs to the same building.
export function resolveShot(hits, rifle) {
  let layer = null;
  for (const hit of hits.sort((a, b) => a.distance - b.distance)) {
    if (hit.thin && rifle) {
      if (!layer) {
        layer = hit;
        continue;
      }
      if (hit.object === layer.object && hit.distance - layer.distance < 0.18) continue;
    }
    return { hit, penetrated: !!layer };
  }
  return { hit: layer, penetrated: false };
}

export function hitDamage(head, rifle, penetrated) {
  if (!head) return 1;
  return rifle && !penetrated ? 3 : 2;
}
