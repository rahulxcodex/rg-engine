import { frames } from "./route.mjs";
import { asset } from "./resources.js";
import * as T from "three";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { Navigation } from "./navigation.mjs";

export const V = T.Vector3;
const TAU = 2 * Math.PI;
export function canvasMap(w, h, draw) {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  draw(c.getContext("2d"));
  const tex = new T.CanvasTexture(c);
  tex.colorSpace = T.SRGBColorSpace;
  return tex;
}

export function world(scene, loader) {
  const nav = new Navigation(),
    caches = [],
    buildings = [];
  let seed = 516;
  function rand() {
    seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
    return seed / 4294967296;
  }
  function surface(name, scale, roughness = 0.9, metalness = 0) {
    const maps = ["diff", "nor_gl"].map((channel, i) => {
      const t = loader.load(
        asset("assets/" + name + "_" + channel + "_1k.jpg"),
      );
      t.wrapS = t.wrapT = T.RepeatWrapping;
      t.repeat.setScalar(1 / scale);
      t.anisotropy = 4;
      if (!i) t.colorSpace = T.SRGBColorSpace;
      return t;
    });
    return new T.MeshStandardMaterial({
      map: maps[0],
      normalMap: maps[1],
      roughness,
      metalness,
      vertexColors: true,
    });
  }
  const ground = surface("rocky_terrain_02", 5),
    road = surface("aerial_asphalt_01", 7, 0.48, 0.12),
    brick = surface("red_brick_03", 4),
    concrete = surface("concrete_wall_007", 5),
    rust = surface("rusty_metal_02", 3, 0.52, 0.58),
    plaster = surface("plastered_wall_02", 5);
  // Broken patches of wet asphalt reflect the sky at grazing angles.
  const patches = canvasMap(512, 512, (c) => {
    c.fillStyle = "#ccc";
    c.fillRect(0, 0, 512, 512);
    for (let i = 0; i < 280; i++) {
      const x = rand() * 512,
        y = rand() * 512;
      c.fillStyle = rand() < 0.65 ? "#383838" : "#797979";
      for (let k = 0; k < 24; k++) {
        c.beginPath();
        c.ellipse(
          x + rand() * 33,
          y + rand() * 21,
          2 + rand() * 18,
          1 + rand() * 8,
          0.8,
          0,
          TAU,
        );
        c.fill();
      }
    }
  });
  patches.colorSpace = T.NoColorSpace;
  patches.wrapS = patches.wrapT = T.RepeatWrapping;
  patches.repeat.setScalar(0.085);
  road.roughnessMap = patches;
  road.roughness = 0.95;
  seed = 516;
  const solid = new T.MeshStandardMaterial({
    vertexColors: true,
    roughness: 0.75,
  });
  const glass = new T.MeshStandardMaterial({
    vertexColors: true,
    roughness: 0.15,
    metalness: 0.72,
  });
  const glow = new T.MeshBasicMaterial({ vertexColors: true });
  const batches = new Map(),
    sectors = [];
  function batch(g, m, color, x, y, z, rx = 0, ry = 0, rz = 0) {
    const c = new T.Color(color),
      pos = g.attributes.position;
    const colors = new Float32Array(pos.count * 3);
    for (let i = 0; i < pos.count; i++) {
      const ao =
        m.isMeshLambertMaterial || m === glow
          ? 1
          : 0.58 + 0.42 * Math.min(1, Math.max(0, (pos.getY(i) + y) / 1.8));
      colors.set([c.r * ao, c.g * ao, c.b * ao], i * 3);
    }
    g.setAttribute("color", new T.BufferAttribute(colors, 3));
    g.rotateX(rx);
    g.rotateY(ry);
    g.rotateZ(rz);
    g.translate(x, y, z);
    const key = m.id + ":" + Math.floor(x / 32) + ":" + Math.floor(z / 32);
    if (!batches.has(key)) batches.set(key, [m, []]);
    batches.get(key)[1].push(g);
  }
  function box(m, c, x, y, z, w, h, d, block = false, rz = 0) {
    const g = new T.BoxGeometry(w, h, d);
    const uv = g.attributes.uv;
    for (let i = 0; i < 24; i++)
      uv.setXY(
        i,
        uv.getX(i) * (i < 8 ? d : w),
        uv.getY(i) * (i >= 8 && i < 16 ? d : h),
      );
    batch(g, m, c, x, y, z, 0, 0, rz);
    if (block)
      nav.add(
        x,
        z,
        w,
        d,
        y + h / 2,
        y - h / 2,
        m === rust ? "metal" : m === brick ? "brick" : "concrete",
      );
  }
  function post(c, x, y, z, r, h, m = solid, rx = 0, rz = 0) {
    batch(new T.CylinderGeometry(r, r * 1.06, h, 16), m, c, x, y, z, rx, 0, rz);
  }
  const signs = new Map();
  function sign(text, x, y, z, w, h, color = "#81351d", flip = false) {
    // Local wear cannot perturb the seeded street and tree layout.
    let wear = 313;
    const rand = () =>
      (wear = (Math.imul(1664525, wear) + 1013904223) >>> 0) / 4294967296;
    const key = text + ":" + color;
    if (!signs.has(key)) {
      const map = canvasMap(512, 112, (c) => {
        c.fillStyle = color;
        c.fillRect(0, 0, 512, 112);
        c.strokeStyle = "#f6ecd0";
        c.lineWidth = 3;
        c.strokeRect(6, 6, 500, 100);
        c.fillStyle = "#f6ecd0";
        c.textAlign = "center";
        c.font = "bold 80px sans-serif";
        c.fillText(text, 256, 85, 474);
        for (let i = 0; i < 1300; i++) {
          c.fillStyle = "rgba(12,12,10," + rand() * 0.6 + ")";
          c.fillRect(rand() * 512, rand() * 112, rand() * 5, rand() * 4);
        }
      });
      signs.set(key, new T.MeshStandardMaterial({ map }));
    }
    const mesh = new T.Mesh(new T.PlaneGeometry(w, h), signs.get(key));
    mesh.position.set(x, y, z);
    if (flip) mesh.rotation.y = Math.PI;
    scene.add(mesh);
    return mesh;
  }
  box(ground, 0xc5ba9d, 0, -0.25, 0, 230, 0.48, 230);
  for (const offset of [-56, 0, 56]) {
    box(road, 0x959895, offset, -0.1, 0, 11, 0.2, 190);
    box(road, 0x959895, 0, -0.096, offset, 190, 0.2, 11);
    for (let i = -78; i <= 78; i += 6) {
      if (Math.abs(i) < 7 || Math.abs(Math.abs(i) - 56) < 7) continue;
      box(concrete, 0xffcd72, offset, 0.005, i, 0.13, 0.009, 2.7);
      box(concrete, 0xffcd72, i, 0.009, offset, 2.7, 0.009, 0.13);
      for (let s of [-5, 5]) {
        box(concrete, 0xe6dac0, offset + s, 0.005, i, 0.095, 0.008, 5.98);
        box(concrete, 0xe6dac0, i, 0.01, offset + s, 5.98, 0.008, 0.095);
      }
    }
  }
  function crate(x, z, c = 0x787256) {
    box(rust, c, x, 0.54, z, 1.45, 1.08, 1.3, true);
    for (const s of [-1, 1]) {
      box(solid, 0x242820, x + s * 0.45, 0.56, z, 0.09, 1.13, 1.34);
      box(solid, 0x363c32, x, 0.89, z + s * 0.65, 1.44, 0.044, 0.027);
    }
  }
  function house(x, z, level, id) {
    buildings.push([x, z]);
    const h = 3.7 * level,
      m = id % 2 ? brick : plaster,
      white = id % 2 ? 0xf6e8df : 0xc4c5b4;
    for (let s of [-1, 1]) {
      // Open doors on both sides, windows cut through the ground floor.
      for (let t of [-1, 1]) {
        const a = x + t * 3.5,
          b = z + s * 5;
        box(m, white, a, 0.54, b, 4.85, 1.08, 0.35, true);
        for (let u of [-1, 1])
          box(m, white, a + u * 1.78, 1.89, b, 1.29, 1.68, 0.35, true);
        box(concrete, 0xdcd4bd, a, 1.08, b, 2.55, 0.12, 0.48);
        box(solid, 0x302c22, a, 1.8, b, 0.065, 1.46, 0.15);
        box(concrete, 0x77756a, a, 0.22, b + s * 0.18, 4.84, 0.44, 0.09);
      }
      box(m, white, x, (h + 2.65) / 2, z + s * 5, 12, h - 2.65, 0.35, true);
      box(m, white, x + s * 6, h / 2, z, 0.38, h, 10.36, true);
      for (let y = 4.5; y < h; y += 3.7) {
        box(concrete, 0x666257, x, y - 0.85, z + s * 5, 12.45, 0.24, 0.61);
        for (let a of [-4, 0, 4]) {
          box(glass, 0x233033, x + a, y + 0.77, z + s * 5.19, 2.3, 1.85, 0.058);
          box(solid, 0x323129, x + a, y + 1, z + s * 5.24, 2.29, 0.058, 0.05);
          if ((id + a + y) % 3 < 1)
            box(
              rust,
              0x966548,
              x + a,
              y + 0.54,
              z + s * 5.31,
              2.52,
              0.23,
              0.086,
              false,
              0.22,
            );
          box(
            solid,
            0x454437,
            x + a,
            y + 0.77,
            z + s * 5.24,
            0.078,
            1.85,
            0.05,
          );
          box(
            concrete,
            0xc4b8a7,
            x + a,
            y - 0.15,
            z + s * 5.21,
            2.52,
            0.14,
            0.35,
          );
          box(
            glass,
            0x394145,
            x + s * 6.2,
            y + 0.77,
            z + a * 0.83,
            0.048,
            1.85,
            1.64,
          );
        }
      }
      post(0x473e35, x + s * 5.78, h / 2, z + 5.2, 0.067, h);
      box(solid, 0x3a392e, x + s * 1.08, 1.32, z + 5.08, 0.11, 2.64, 0.32);
    }
    box(concrete, 0x766d61, x, 0.009, z, 12, 0.035, 10);
    box(concrete, 0x827e75, x, h, z, 12.75, 0.35, 10.76, true);
    if (level > 1) box(concrete, 0x6c6863, x, 3.52, z, 12, 0.3, 10, true);
    else
      for (let s of [-1, 1])
        box(
          rust,
          0x877260,
          x + s * 3.18,
          h + 1,
          z,
          6.94,
          0.19,
          11.3,
          false,
          -s * 0.28,
        );
    box(brick, 0x877569, x + 3.8, h + 1.04, z - 2, 1.25, 2.67, 1);
    box(solid, 0x262827, x + 3.8, h + 2.36, z - 2, 1.48, 0.2, 1.19);
    const clinic = id % 4 === 0;
    const title = clinic
      ? "+ CLINIC"
      : id % 4 === 1
        ? "DEPOT  " + id
        : id % 4 === 2
          ? "RATIONS"
          : "BLOCK  " + id;
    for (const s of [-1, 1])
      sign(
        title,
        x,
        3.11,
        z + s * 5.2,
        3.8,
        0.74,
        clinic ? "#316555" : "#263633",
        s < 0,
      );
    box(solid, 0x342f27, x - 3.5, 0.43, z - 3, 3, 0.85, 1.3, true);
    crate(x + 4, z + 3);
    caches.push(
      [x, z, clinic ? 1 : id % 9],
      [x + 3, z - 2, clinic ? 2 : 0],
      [x - 3, z + 2, (id % 3) + 4],
    );
  }
  // Freeze the original footprints independently of random wear on signs.
  const blocks = [
    [-70, 1, 2, 2, 1, 0, 2],
    [-41, 1, 3, 1, 0, 1, 1],
    [-15, 2, 2, 1, 0, 0, 3],
    [15, 3, 1, 3, 3, 3, 1],
    [41, 3, 2, 2, 0, 0, 2],
    [70, 1, 2, 2, 1, 2, 3],
  ];
  let id = 0;
  for (const [x, ...levels] of blocks)
    levels.forEach((level, i) => {
      if (level) house(x, [-69, -41, -15, 15, 41, 69][i], level, id++);
    });
  // West Road triage. Keep the central aisle and both sight lines open.
  for (const s of [-1, 1]) {
    box(solid, 0x548274, -41 + s * 5.79, 1.18, 41, 0.05, 0.24, 9.6);
    box(solid, 0x447869, -41 + s * 5.6, 1.16, 35.79, 0.62, 0.17, 0.08);
    box(glow, 0xffe9b8, -41, 2.8, 41 + s * 4.62, 1.24, 0.09, 0.19);
    box(solid, 0x4c5a51, -38 + s * 0.93, 1, 42.35, 0.036, 2, 0.04, true);
    box(solid, 0x3a413b, -38 + s * 0.93, 0.08, 42.35, 0.05, 0.06, 0.69);
  }
  for (let i = 0; i < 16; i++)
    box(
      solid,
      i % 2 ? 0xb7c9be : 0x9eb3ab,
      -38.9 + i * 0.12,
      1.17,
      42.35,
      0.121,
      1.52,
      0.046,
      true,
    );
  box(solid, 0xc9c2a6, -44.5, 0.9, 38, 3.12, 0.11, 1.41, true);
  box(solid, 0x477263, -44.5, 0.63, 38.67, 2.94, 0.21, 0.04);
  box(solid, 0x467366, -44.45, 0.46, 39.64, 0.58, 0.095, 0.56, true);
  box(solid, 0x487163, -44.45, 0.74, 39.9, 0.59, 0.49, 0.065, true);
  for (const x of [-44.69, -44.21])
    for (const z of [39.4, 39.88])
      box(solid, 0x373d3a, x, 0.22, z, 0.04, 0.44, 0.04);
  box(solid, 0x618375, -43.43, 0.32, 43.42, 0.07, 0.58, 0.59, true);
  box(solid, 0x618375, -43.16, 0.32, 43.71, 0.58, 0.58, 0.056, true);
  for (let i = 0; i < 13; i++) {
    box(
      solid,
      0xdad3be,
      -42.52 + Math.sin(i * 3.42) * 0.83,
      0.031 + i * 0.0004,
      37 + i * 0.52,
      0.22,
      0.004,
      0.3,
    );
    box(solid, 0x514f49, -46.55 + i * 0.9, 0.028, 41, 0.009, 0.002, 9.6);
  }
  for (let i = 0; i < 11; i++)
    box(solid, 0x514f49, -41, 0.028, 36.5 + i * 0.9, 11.6, 0.002, 0.009);
  for (let i = 0; i < 32; i++)
    box(
      solid,
      0x655f54,
      -50.53 + Math.sin(i) * 0.13,
      -0.02,
      18 + i * 0.65,
      0.21,
      0.06,
      0.63,
    );
  for (const side of [-1, 1]) {
    sign(
      "EXIT  " + (side < 0 ? "01" : "02"),
      -41,
      2.99,
      41 + side * 4.79,
      1.64,
      0.34,
      "#9c542c",
      side > 0,
    );
  }
  sign("+ CLINIC", -47.22, 2.91, 41, 3.5, 0.74, "#316555").rotation.y =
    -Math.PI / 2;
  const lamp = new T.PointLight(0xffe0aa, 9, 6);
  lamp.position.set(-42, 2.72, 40);
  scene.add(lamp);
  frames(nav);
  seed = 3666831380;
  function barrier(x, z) {
    box(concrete, 0xc5bba7, x, 0.51, z, 3.6, 1.02, 0.56, true);
    box(concrete, 0x928f85, x, 0.14, z, 3.75, 0.28, 0.84);
    for (let i = -2; i <= 2; i++) {
      box(
        solid,
        0xe7a23d,
        x + i * 0.65,
        0.68,
        z,
        0.32,
        0.44,
        0.57,
        false,
        0.42,
      );
    }
  }
  for (let x of [-56, 0, 56]) {
    for (let z of [-72, -43, -14, 12, 42, 69]) {
      const s = rand() > 0.5 ? 1 : -1;
      barrier(x + s * 3, z);
      crate(x - s * 6, z + 2);
      caches.push([x - s * 4.5, z + 2, id++ % 9]);
    }
    for (let z = -80; z <= 80; z += 16) {
      const a = x + 6.7;
      post(0x322c22, a, 4.6, z, 0.144, 9.2);
      nav.add(a, z, 0.36, 0.36, 9.2);
      for (let y of [7.2, 8.7]) {
        box(solid, 0x2b2920, a, y, z, 2.8, 0.14, 0.18);
        for (let i of [-1, 1]) {
          post(0x363a3d, a + i, y + 0.17, z, 0.09, 0.34);
          if (z < 80) {
            const curve = new T.QuadraticBezierCurve3(
              new V(a + i, y + 0.31, z),
              new V(a + i, y - 1.24, z + 8),
              new V(a + i, y + 0.31, z + 16),
            );
            batch(
              new T.TubeGeometry(curve, 12, 0.024, 4),
              solid,
              0x1c1916,
              0,
              0,
              0,
            );
          }
        }
      }
      box(solid, 0x2c3028, a - 1.37, 5.6, z, 2.76, 0.085, 0.1);
      box(solid, 0x171d1c, a - 2.8, 5.56, z, 0.95, 0.22, 0.44);
      box(glow, 0xffc26c, a - 2.8, 5.43, z, 0.88, 0.06, 0.39);
    }
  }
  function car(x, z, c) {
    box(rust, c, x, 0.76, z, 2.08, 0.73, 4.55, true);
    if (x === -59.5 && z === 21) {
      // Stripped windows. The roof, pillars and seats stop shots.
      for (const side of [-1, 1]) {
        for (const dz of [-1.37, 0.1, 0.93])
          box(
            rust,
            c,
            x + side * 0.915,
            1.41,
            z + dz,
            0.086,
            0.67,
            0.079,
            true,
          );
        for (const dz of [-0.76, 0.48]) {
          box(
            solid,
            0x262a29,
            x + side * 0.51,
            1.26,
            z + dz,
            0.63,
            0.41,
            0.18,
            true,
          );
          box(
            solid,
            0x3a3a34,
            x + side * 0.51,
            1.53,
            z + dz,
            0.36,
            0.21,
            0.15,
            true,
          );
          box(solid, 0x262723, x + side * 1.05, 0.81, z + dz, 0.03, 0.58, 1.07);
          box(rust, c, x + side * 1.075, 0.81, z + dz, 0.04, 0.56, 1.046);
          box(
            solid,
            0xbab393,
            x + side * 1.11,
            1,
            z + dz + 0.32,
            0.05,
            0.045,
            0.23,
          );
        }
        box(rust, c, x + side * 1.16, 1.13, z - 0.98, 0.22, 0.112, 0.16);
      }
      box(solid, 0x303532, x, 1.19, z - 1.21, 1.82, 0.13, 0.38, true);
      box(rust, c, x, 1.76, z - 0.22, 1.96, 0.12, 2.59, true);
    } else {
      box(glass, 0x364042, x, 1.39, z - 0.22, 1.87, 0.69, 2.42, true);
      box(rust, c, x, 1.76, z - 0.22, 1.96, 0.12, 2.59);
    }

    for (let s of [-1, 1]) {
      for (let t of [-1, 1]) {
        post(
          0x181815,
          x + s * 0.95,
          0.412,
          z + t * 1.44,
          0.413,
          0.33,
          solid,
          0,
          Math.PI / 2,
        );
        post(
          0x554d43,
          x + s * 1.124,
          0.412,
          z + t * 1.44,
          0.237,
          0.04,
          glass,
          0,
          Math.PI / 2,
        );
        box(
          rust,
          c,
          x + s * 0.91,
          1.37,
          z - 0.22 + t * 1.19,
          0.092,
          0.69,
          0.099,
        );
        box(
          glass,
          t > 0 ? 0xffc281 : 0xd23216,
          x + s * 0.72,
          0.83,
          z + t * 2.28,
          0.54,
          0.23,
          0.08,
        );
      }
      box(solid, 0x1d2422, x, 0.86, z + s * 2.29, 0.91, 0.32, 0.035);
      for (let j = 0; j < 6; j++)
        box(
          solid,
          0x66584c,
          x,
          0.72 + j * 0.047,
          z + s * 2.315,
          0.86,
          0.019,
          0.028,
        );
      box(solid, 0x23271f, x, 0.46, z + s * 2.29, 2.16, 0.17, 0.15);
      box(rust, c, x + s * 0.94, 1.4, z - 0.26, 0.048, 0.68, 0.11);
    }
  }
  for (const x of [0, -56, 56])
    for (const z of [-61, -29, 21, 51]) {
      car(x + (z === 21 ? -3.5 : 3.5), z, rand() > 0.5 ? 0xa64929 : 0x657675);
    }
  for (let x of [-28, 28])
    for (let z of [-28, 28]) {
      for (let i = 0; i < 4; i++) {
        post(0x6e5340, x + i * 3.6, 8 + i * 2, z, 1.68, 16 + i * 4, rust);
        for (let j = 0; j < 4; j++)
          post(0xb7a68b, x + i * 3.6, 15 + i * 4 - j * 2.1, z, 1.7, 0.88);
        nav.add(x + i * 3.6, z, 3.4, 3.4, 16 + i * 4);
      }
      caches.push([x, z + 4, 8], [x + 4, z - 4, 7]);
    }
  // Central landing zone and roadside supply point.
  for (let i = 0; i < 28; i++)
    batch(
      new T.BoxGeometry(0.78, 0.012, 0.18),
      solid,
      0xffae33,
      4 * Math.sin((i * TAU) / 28),
      0.018,
      4 * Math.cos((i * TAU) / 28),
      0,
      (i * TAU) / 28,
    );
  for (let x of [-1, 1]) box(solid, 0xffcf68, x, 0.02, 0, 0.34, 0.012, 3);
  box(solid, 0xffcf68, 0, 0.02, 0, 2, 0.012, 0.36);
  for (let x of [-6, 6]) {
    post(0x343525, x, 3.75, -5.8, 0.19, 7.5);
    nav.add(x, -5.8, 0.4, 0.4, 7.5);
    box(rust, 0x39362f, x, 3.75, -5.8, 0.8, 7.5, 0.55, true);
  }
  box(rust, 0x423a32, 0, 6.5, -5.8, 13, 1.9, 0.6, true);
  // Preserve the restored PRNG state formerly consumed by the two evac signs.
  seed = 2866667914;
  sign("SECTOR   07", 0, 6.51, -5.47, 8.4, 1.57);
  sign("EVAC   ↓", 0, 6.51, -6.13, 8.4, 1.57, "#304437", true);
  for (const x of [-56, 0, 56])
    caches.push(
      [x + 1.25, 35.1, 7],
      [x - 1.75, 32, 2],
      [x + 2.4, 29, 8],
      [x - 3, 25, 0],
    );
  // Preserve vegetation placement regardless of sign wear or extra street labels.
  // Distant ridges, tree line, scattered scrub and road debris.
  for (let i = 0; i < 68; i++) {
    const a = (TAU * i) / 68,
      h = 12 + rand() * 40;
    const g = new T.SphereGeometry(1, 12, 9);
    g.scale(32, h, 32);
    batch(g, solid, 0x41473d, 144 * Math.sin(a), -4, 144 * Math.cos(a));
    const x = 86 * (rand() > 0.5 ? 1 : -1),
      z = rand() * 166 - 83;
    box(concrete, 0x737267, x, 5, z, 10, 13 + rand() * 24, 10);
  }
  // Alpha-tested branch cards retain the fine silhouette at distance.
  const evergreen = canvasMap(512, 1024, (c) => {
    c.lineCap = "round";
    function branch(x, y, dx, dy, w, tint) {
      c.strokeStyle = tint;
      c.lineWidth = w;
      c.beginPath();
      c.moveTo(x, y);
      c.lineTo(x + dx, y + dy);
      c.stroke();
    }
    for (let j = 0; j < 125; j++) {
      const t = (j + 1) / 135,
        y = 18 + t * 924;
      const s = j % 2 ? -1 : 1,
        len = s * (0.48 + 0.52 * rand()) * (16 + 228 * t ** 0.72);
      const h = (rand() * 0.6 + 0.18) * Math.abs(len);
      const color = ["#24291d", "#343c27", "#485332", "#232f22"][j % 4];
      branch(256, y, len, h, 2 + t * 5, color);
      for (let k = 0; k < 38; k++) {
        const f = rand();
        const x = 256 + len * f,
          yy = y + h * f;
        const l = (8 + rand() * 40) * (1.2 - 0.6 * f);
        const dx = s * l * 0.58,
          dy = l * (rand() * 2 - 0.67);
        branch(x, yy, dx, dy, 1 + rand() * 3, color);
        for (let i = 0; i < 15; i++) {
          const q = rand();
          branch(
            x + dx * q,
            yy + dy * q,
            rand() * 16 - 8,
            rand() * 20 - 8,
            1 + rand() * 2,
            rand() < 0.25 ? "#616443" : color,
          );
        }
      }
    }
  });
  const leaf = new T.MeshLambertMaterial({
    map: evergreen,
    alphaTest: 0.46,
    side: T.DoubleSide,
    vertexColors: true,
  });
  const lawn = new T.BufferGeometry(),
    verts = [],
    colors = [];
  function blade(x, y, z, a, len, drop, w, c) {
    const xx = Math.cos(a),
      zz = Math.sin(a);
    verts.push(
      x - w * zz,
      y,
      z + w * xx,
      x + w * zz,
      y,
      z - w * xx,
      x + xx * len,
      y - drop,
      z + zz * len,
    );
    const col = new T.Color(c).multiplyScalar(0.65 + rand() * 0.7);
    for (let j = 0; j < 3; j++) colors.push(col.r, col.g, col.b);
  }
  for (let i = 0; i < 540; i++) {
    const x = rand() * 204 - 102,
      z = rand() * 204 - 102;
    if (
      Math.abs(x) < 8 ||
      Math.abs(z) < 8 ||
      Math.abs(Math.abs(x) - 56) < 7 ||
      Math.abs(Math.abs(z) - 56) < 7 ||
      buildings.some(([a, b]) => Math.abs(a - x) < 7 && Math.abs(b - z) < 6) ||
      (!nav.free(x, z, 1.6) && Math.max(Math.abs(x), Math.abs(z)) < 82)
    )
      continue;
    const h = 7 + rand() * 13;
    if (x > -51 && x < -36 && z > 26 && z < 51) continue;
    post(0x382d1f, x, h * 0.46, z, 0.145, h * 0.92);
    nav.add(x, z, 0.42, 0.42, h);
    for (let j = 0; j < 3; j++) {
      const g = new T.PlaneGeometry(h * 0.52, h * 0.92);
      batch(g, leaf, 0xffffff, x, h * 0.54, z, 0, (j * Math.PI) / 3);
    }
  }
  for (let i = 0; i < 4700; i++) {
    const x = rand() * 160 - 80,
      z = rand() * 160 - 80;
    if (
      buildings.some(
        ([a, b]) => Math.abs(a - x) < 6.1 && Math.abs(b - z) < 5.1,
      ) ||
      Math.abs(x) < 5.4 ||
      Math.abs(z) < 5.4 ||
      Math.abs(Math.abs(x) - 56) < 5.4 ||
      Math.abs(Math.abs(z) - 56) < 5.4
    )
      continue;
    for (let j = 0; j < 9; j++)
      blade(
        x + rand() * 0.38,
        0,
        z + rand() * 0.38,
        rand() * TAU,
        rand() * 0.18,
        -0.08 - rand() * 0.41,
        0.035,
        rand() > 0.5 ? 0x736335 : 0x8a823f,
      );
  }
  lawn.setAttribute("position", new T.Float32BufferAttribute(verts, 3));
  lawn.setAttribute("color", new T.Float32BufferAttribute(colors, 3));
  lawn.computeVertexNormals();
  const trees = new T.Mesh(
    lawn,
    new T.MeshLambertMaterial({ side: T.DoubleSide, vertexColors: true }),
  );
  trees.receiveShadow = true;
  scene.add(trees);
  for (let i = 0; i < 950; i++) {
    const x = ((i % 3) - 1) * 56 + (rand() - 0.5) * 10,
      z = rand() * 160 - 80;
    const g = new T.DodecahedronGeometry(0.024 + rand() ** 4 * 0.17);
    g.scale(1, 0.48, 1.53);
    g.setIndex([...Array(g.attributes.position.count).keys()]);
    batch(
      g,
      solid,
      rand() > 0.5 ? 0x625849 : 0x32312d,
      x,
      0.01,
      z,
      0,
      rand() * 6,
    );
  }
  for (const [m, gs] of batches.values()) {
    const mesh = new T.Mesh(mergeGeometries(gs), m);
    mesh.receiveShadow = true;
    mesh.castShadow = m !== glow && m !== road && m !== ground;
    mesh.geometry.computeBoundingSphere();
    sectors.push(mesh);
    scene.add(mesh);
  }
  nav.bake();
  return {
    nav,
    foliage: trees,
    sectors,
    caches: caches.filter(([x, z]) => nav.free(x, z)),
  };
}
