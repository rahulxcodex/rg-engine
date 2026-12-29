// Supplemental English subtitle scripts. Times are seconds within the local event.
// Keep these outside the recorded take bank until performances are available.
const scripts = {
  B3_reel: [
    [0, 5, 'Ana', 'Pine Line weather. First report. Wind from the west, rain by noon.'],
    [5, 10, 'Ana', 'Correction. Rain now. I had the window shut.'],
  ],
  K4_fifth_stamp: [[0, 4, 'Bo', 'Well? Did the card survive all five waves?']],
  L1_beached_row: [[0, 5, 'Ota', 'Oars in. Shortest crossing on record. Same bank, too.']],
  PA_buy_time: [
    [0, 3, 'Voice 1', 'You said you’d hold the door!'],
    [3, 6, 'Voice 2', 'I am holding it. Where’s the key?'],
    [6, 9, 'Voice 1', 'On the blue cord. Around your neck.'],
    [9, 12, 'Voice 2', 'Then take the door a second, will you?'],
  ],
  PA_reply_1: [[0, 4, 'Resident', 'Dispatch, that argument’s coming through our wall again.']],
  PA_reply_2: [[0, 4, 'Resident', 'We heard them find the key. Can you cut the speaker?']],
};

export function districtSubtitle(event, ticks) {
  const line = scripts[event]?.find(([start, end]) => ticks >= start * 60 && ticks < end * 60);
  return line ? { speaker: line[2], text: line[3] } : null;
}
