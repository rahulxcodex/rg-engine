export const dispatch = [
  [
    0,
    'Day zero · Dispatch',
    'Inez, telephone · West Road. Eight made up. I can get a ninth under the window.\nLev · Put me down for the one by the window.',
  ],
  [12, 'Chalk Step', 'Inez · Nine. Lev, why’s it daylight over there?'],
  [24, 'Signal lost', 'Lev · West Road? West Road, answer.'],
  [38, 'Locked door', 'Lev · Marek? Try the other handle.'],
  [53, 'Three calls', 'Lev · Dispatch. I’m here.'],
  [65, 'Six days later · West Road', ''],
];

// Simulation ticks drive both tracks, including pause, skip and replay.
const lines = dispatch.flatMap(([sec, , caption]) =>
  caption.split('\n').map((text, i) => [(sec + (i || sec === 53 ? 6 : sec === 24 ? 2 : sec === 38 ? 7 : 0)) * 60, text]));
export function dispatchVoice(tick) {
  const [start, text] = lines.findLast(([at]) => at <= tick);
  return text ? { id: 'dispatch', text, cursor: tick - start } : null;
}
export const dispatchEffects = new Map([
  [1, 'tally'], [4, 'clock'], [18, 'hand'], [19, 'quarry'], [24, 'roof'],
  [25, 'drop'], [31, 'cuff'], [39, 'jack'], [44, 'handle'], [49, 'handle'],
  [53, 'phones'], [58, 'lift'],
]);
