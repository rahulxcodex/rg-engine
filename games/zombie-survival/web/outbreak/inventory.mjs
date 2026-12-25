// The order of the scene entries matches Game.init().
export const models = [
  "infected",
  "ar30-v1",
  "breacher",
  "sidearm",
  "door-v1",
  "medkit-v1",
  "rain-v1",
  "walker-v1",
  "pack-v1",
  "ammo-v1",
  "smoke-v1",
];
export const effects = [
  "shot",
  "reload",
  "blast",
  "growl",
  "asphalt",
  "tile",
  "metal",
  "gravel",
  "pack",
  "grit",
  "ring",
  "hiss",
  "wind",
  "room",
];
const textures = [
  "rocky_terrain_02",
  "aerial_asphalt_01",
  "red_brick_03",
  "concrete_wall_007",
  "rusty_metal_02",
  "plastered_wall_02",
];
export const files = [
  ...models.map((n) => n + ".glb"),
  ...effects.map((n) => n + ".ogg"),
  ...textures.flatMap((n) =>
    ["diff", "nor_gl"].map((c) => n + "_" + c + "_1k.jpg"),
  ),
  "the_sky_is_on_fire.hdr",
  "valley.png",
];
