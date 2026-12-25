import assert from "node:assert/strict";
import { MobileResolution } from "./resolution.mjs";

const resolution = new MobileResolution();
const sample = (windows, stride) => {
    for (let i = 0; i < 75 * windows; i++) resolution.observe(20, i % stride === 0);
};
assert.equal(resolution.scale(1280, 720, 3), 1);
assert.equal(resolution.scale(720, 1280, 3), 1);
sample(1, 2);
assert.equal(resolution.level, 1);
sample(6, 2);
assert.equal(resolution.level, 3);
sample(4, 1); // 50 Hz is in the dead band
assert.equal(resolution.level, 3);
for (let i = 0; i < 200; i++) resolution.observe(15, true);
assert.equal(resolution.level, 3);
resolution.observe(5000, false);
for (let i = 0; i < 300; i++) resolution.observe(15, true);
assert.equal(resolution.level, 2);
assert.equal(resolution.scale(320, 240, 1), 1);
