const supplies = {
  KeyU: { id: 'IC02', name: 'medkit' },
  KeyI: { id: 'IC03', name: 'armor plate' },
  KeyO: { id: 'IC04', name: 'energy boost' },
};

export function beginUse(key, local, tick, fight, stamina, room) {
  const item = supplies[key];
  if (!item || local.useTick != null || fight.reload || fight.hurt) return;
  if (item.id === 'IC02' && fight.hp >= 100) return 'Already at full health';
  if (item.id === 'IC03' && fight.armor > 0) return 'Plate already fitted';
  if (item.id === 'IC04' && stamina.value >= 100) return 'Stamina full';
  const row = JSON.parse(room.inv_view()).register.find((r) => r.ic_id === item.id);
  if (!row?.carried) return 'No ' + item.name + ' available';
  local.useTick = tick;
  local.item = item;
  return 'Using ' + item.name + '…';
}

// The inventory owns the spend. Never grant effects for a cancelled or rejected use.
export function advanceUse(local, tick, fight, stamina, room, enabled) {
  if (local.useTick == null) return;
  const interrupted = !enabled || fight.hurt || fight.hp <= 0;
  if (!interrupted && tick - local.useTick < 58) return;
  local.useTick = null;
  if (interrupted) return 'Interrupted';
  const { id } = local.item;
  if (room.inv_action('use:' + id) !== 'Use ' + id + ': Consumed') return 'Item unavailable';
  if (id === 'IC02') {
    fight.hp = Math.min(100, fight.hp + 40);
    return 'Medkit applied';
  }
  if (id === 'IC03') {
    fight.armor = 25;
    return 'Plate fitted · 25 armor';
  }
  Object.assign(stamina, { value: 100, delayTicks: 0, exhausted: false });
  return 'Stamina restored';
}
