// Keep transient graphics outside the checkpointed encounter. Copy positions
// on commit so the shock front stays at its origin when Lev moves.
export function recordCast(local, result, fight, p, parked, recoilRange = 4) {
  local.hush = result.hush;
  if (result.winding && local.winding !== result.winding) local.windTick = fight.ticks;
  local.winding = result.winding;
  if (!(result.power > 0)) return;
  const target = result.power === 1 ? parked[result.targets[0]-1] : p;
  if (!target) return;
  local.cast = { id: result.power, tick: fight.ticks, x: target.x, z: target.z, deck: target.deck ?? 0, yaw: p.yaw ?? 0, recoilRange };
}
