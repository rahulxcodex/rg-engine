// Derive the field notes from the same facts used by the checkpoint.
export function notes(opening, fight) {
  const step = opening.step;
  if (!step || step > 11) return '';
  if (step === 11) return 'M01   /   COMPLETE\nTake a number\n✓ Pocket receiver   ·   Dry cot at I2';
  if (step >= 9) {
    const checked = [step === 10, fight.lines & 1, fight.lines & 2];
    return 'WEST ROAD   /   FIELD PHONE\n' +
      checked.map((on, i) => (on ? '● ' : '○ ') + '0' + (i+1)).join('     ') +
      '\n' + (checked.every(Boolean) ? 'Match all three to the badge' : 'Listen for the same voice');
  }
  if (step >= 7) return 'I2   /   HELIPAD\nCars or drainage dip\nV   Knock    ·    2   Call Inez';
  if (step >= 5) return 'INTAKE   /   09\nTransfer tomorrow\n✕ CANCELLED YESTERDAY';
  if (fight.caseLost) return 'CASE MISSING\nCheck under the intake desk';
  if (step === 4) return opening.inventory.includes('Chalk map')
    ? 'CHALK MAP   /   I1\nShutter ↑ Linen hatch\nPharmacy release → east'
    : 'I1   /   SERVICE ACCESS\nLinen hatch left of sink';
  return step === 3 ? 'MEDICAL CASE\nListen at the shutter' : 'VOICE SERVICE\nLEV ORRA   /   DISPATCH';
}
export function loseCase(opening, fight) {
  if ([3,4].includes(opening.step) && opening.inventory.includes('Medical case'))
    fight.caseLost = true;
}
export function recoverCase(fight, distance, visible) {
  if (!fight.caseLost || !(distance <= 1.85) || !visible) return false;
  fight.caseLost = false;
  return true;
}
