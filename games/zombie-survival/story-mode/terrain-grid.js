// Maximum spacing by 160 m tile for this campaign layout. Derived from the
// full shoulder sweep in qa/story-map-audit.mjs (5 cm near/mid, 10 cm far).
const fineTiles = new Set([
  '2,23','20,34','20,33','22,29','16,27','15,27','47,20','3,9','4,9','47,8',
  '6,6', // West Road drainage
  '47,22','47,23','47,24','3,22','3,23','3,24',
  '16,28','42,9','3,26','19,34','23,29','5,32',
]);
const shoreTiles = new Set(['33,31','38,6','46,3','48,8','42,9']);
const midTiles = new Set(['10,34','4,26','6,33','27,28','28,28','46,27','18,20','35,19','14,8','21,9','41,9']);
export function terrainSpacing(x, z, requested) {
  const key = Math.floor(x / 160) + ',' + Math.floor(z / 160);
  if (shoreTiles.has(key)) return Math.min(requested, 1); // shorelines
  if (fineTiles.has(key)) return Math.min(requested, 2.5);
  if (midTiles.has(key)) return Math.min(requested, 4);
  return requested;
}
