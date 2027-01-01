import test from 'node:test';
import assert from 'node:assert/strict';
import { adaptiveSize } from '../adaptive-size.js';
import { resolve } from '../resolve-p01.js';

for (const width of [720, 960]) {
  test('Survival scaling preserves the campaign aspect and ceiling at ' + width, () => {
    const sizes = [];
    const observe = adaptiveSize(width, (w,h) => sizes.push([w,h]));
    for (let i=0; i<60; i++) {
      observe(50);
      observe(0); // idle
      observe(500); // resumed
    }
    assert.deepEqual(sizes, []);
    for (let i=0; i<120; i++) observe(50);
    assert.equal(sizes.length, 3);
    for (const [w,h] of sizes) {
      assert.equal(w, 2*h);
      assert.ok(w < width);
    }
    for (let i=0; i<1200; i++) observe(16);
    assert.equal(sizes.length, 6);
    assert.deepEqual(sizes.at(-1), [width, width/2]);
  });
}

test('Campaign compositor resizes both history buffers and the scene together', () => {
  const renderer = {
    domElement: { width: 720, height: 360 },
    setSize(w,h,css) { assert.deepEqual([w,h,css], [600,300,false]); },
  };
  const draw = resolve(renderer, {}, {}, [], {ground:()=>0}, true);
  draw.resize(600,300);
  for (const target of draw.renderTargets) {
    assert.deepEqual([target.width,target.height], [600,300]);
    target.dispose();
  }
});

import { soundscape } from '../soundscape.js';

test('Ambience switches once at shelter, stops on pause and resumes after mute', () => {
  const original = globalThis.Audio;
  const events = [];
  globalThis.Audio = class {
    constructor(url) { this.url = url; }
    async play() { events.push('play ' + this.url); }
    pause() { events.push('pause ' + this.url); }
  };
  try {
    const audio = soundscape();
    audio.ambience('wind');
    audio.ambience('wind');
    audio.ambience('room');
    audio.ambience(null);
    assert.deepEqual(events, ['play ./assets/audio/second-bell/staging/wind.ogg','pause ./assets/audio/second-bell/staging/wind.ogg',
      'play ./pkg/room.wav','pause ./pkg/room.wav']);
    audio.toggle();
    const count = events.length;
    audio.ambience('wind');
    assert.equal(events.length, count);
    audio.toggle();
    audio.ambience('wind');
    assert.equal(events.at(-1), 'play ./assets/audio/second-bell/staging/wind.ogg');
  } finally {
    globalThis.Audio = original;
  }
});
