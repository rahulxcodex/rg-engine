// Run from web/outbreak after changing exports. Inventory covers the game assets,
// including the cover, but excludes build tools, libraries, fonts and WASM.
import { files } from "./inventory.mjs";
import { readFile, writeFile } from "node:fs/promises";
const source = await readFile("credits.txt", "utf8");
const records = [];
const info = {
  "door-v1": ["clinic", "enamel, steel", "jambs and lintel", "metal", ""],
  "medkit-v1": ["clinic", "polymer, steel", "pickup", "tile", "collect"],
  "ammo-v1": ["clinic", "paper, tape", "pickup", "ground", "collect"],
  "pack-v1": ["clinic", "canvas, webbing", "pickup", "ground", "collect"],
  "smoke-v1": [
    "clinic",
    "steel, paint",
    "projectile",
    "by contact",
    "throw, bounce, hiss",
  ],
  "rain-v1": ["clinic", "water", "floor ellipse", "wet", "impact"],
  "ar30-v1": [
    "models",
    "blued steel, polymer, canvas, leather",
    "first person",
    "weapon",
    "fire, reload 0/20/42/67/87",
  ],
  "walker-v1": [
    "models",
    "cloth, skin, rubber",
    "body spheres, tracked head",
    "by contact",
    "stride, strike, hit, stun, fall",
  ],
  infected: [
    "models",
    "cloth, metal, skin",
    "body spheres",
    "by contact",
    "stride, strike, hit, stun, fall",
  ],
  breacher: [
    "models",
    "steel, polymer, leather",
    "first person",
    "weapon",
    "fire, reload 114",
  ],
  sidearm: [
    "models",
    "steel, polymer, leather",
    "first person",
    "weapon",
    "fire, reload 65",
  ],
};
for (const file of files) {
  const bytes = (await readFile("assets/" + file)).length;
  const [id, type] = file.split(".");
  const record = {
    id,
    export: "web/outbreak/assets/" + file,
    bytes,
    reviewer: "unassigned",
    status: "candidate",
  };
  if (type === "glb") {
    const [generator, material, collision, surface, events] = info[id];
    Object.assign(record, {
      author: "RG Engine project / Codex",
      source: "scripts/outbreak/" + generator + ".py",
      rights: "project asset, confirm release terms",
      scale: "metres",
      material,
      collision,
      surface,
      events,
      lods: 1,
      texture: "material factors",
    });
  } else if (type === "ogg") {
    Object.assign(record, {
      author: "Sound",
      source: "art/deadzone/" + id + ".wav",
      rights: "generated for this project, confirm release terms",
      channels: ["room", "wind"].includes(id) ? 2 : 1,
      events: id,
    });
  } else if (type === "png") {
    Object.assign(record, {
      author: "OpenAI ImageGen",
      source: "generated menu key art",
      rights: "generated for this project, confirm release terms",
    });
  } else {
    const key = id.replace(/_(diff|nor_gl)_1k$/, "");
    const [url, author] = source
      .split("\n")
      .find((line) => line.startsWith("https://polyhaven.com/a/" + key))
      .split(" — ");
    Object.assign(record, {
      author,
      source: url,
      rights: "CC0, redistribution allowed",
      texture:
        type === "hdr"
          ? "1K HDR"
          : id.includes("nor_gl")
            ? "1024x1024 linear normal"
            : "1024x1024 sRGB",
    });
  }
  records.push(record);
}
await writeFile(
  "../../art/deadzone/inventory.json",
  JSON.stringify(records, null, 2) + "\n",
);
