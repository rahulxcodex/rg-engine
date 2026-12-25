import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { validateBytes } from "gltf-validator";
import { models, files } from "./inventory.mjs";
test("Runtime inventory is complete", async () => {
  assert.equal(files.length, new Set(files).size);
  for (const name of files)
    assert((await readFile("assets/" + name)).length > 0, name);
});
for (const name of models)
  test("glTF validation: " + name, async () => {
    const bytes = await readFile("assets/" + name + ".glb");
    const { issues } = await validateBytes(new Uint8Array(bytes));
    assert.equal(
      issues.numErrors,
      0,
      JSON.stringify(issues.messages.slice(0, 3)),
    );
    const data = JSON.parse(
      bytes.subarray(20, 20 + bytes.readUInt32LE(12)).toString(),
    );
    const names = new Set(data.nodes.map((n) => n.name));
    const required = {
      "ar30-v1": [
        "Muzzle",
        "Grip",
        "Support",
        "SupportSleeve",
        "Trigger",
        "Bolt",
        "Magazine",
        "MagazineSocket",
        "SupportSocket",
        "GripSocket",
      ],
      "walker-v1": [
        "Chest",
        "Jaw",
        "Head",
        "LeftKnee",
        "RightKnee",
        "Leftarm",
        "Rightarm",
      ],
      "door-v1": ["Jamb", "Threshold", "Lintel"],
      "medkit-v1": ["Seal", "Shell", "Grip"],
      "rain-v1": ["Puddle"],
    };
    for (const part of required[name] ?? []) assert(names.has(part), part);
    if (name === "ar30-v1" || name === "walker-v1") assert(data.skins?.length);
  });
