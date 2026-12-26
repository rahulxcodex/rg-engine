// Metres, +X east, +Z north. Sample the same diagonal as the rendered mesh.
const clamp = (x, max) => Math.max(0, Math.min(max, x));
export function landscape({ cols, rows, step, heights, sites }) {
  const width = (cols - 1) * step,
    depth = (rows - 1) * step;
  function ground(x, z) {
    const u = clamp(x, width) / step,
      v = clamp(z, depth) / step;
    const i = Math.min(Math.floor(u), cols - 2),
      j = Math.min(Math.floor(v), rows - 2);
    const k = j * cols + i,
      a = u - i,
      b = v - j;
    const sw = heights[k],
      se = heights[k + 1],
      nw = heights[k + cols],
      ne = heights[k + cols + 1];
    return a + b <= 1
      ? sw + (se - sw) * a + (nw - sw) * b
      : ne + (nw - ne) * (1 - a) + (se - ne) * (1 - b);
  }
  // Shared wall footprints for the renderer and the player's 30 cm radius.
  const walls = [];
  for (const site of sites) {
    const { x, z, kind } = site;
    site.y = ground(x, z);
    if (kind !== 'home') continue;
    const wall = (dx, dz, w, d) => walls.push({ x: x + dx, z: z + dz, w, d, y: site.y });
    wall(-5, 0, 0.3, 8);
    wall(5, 0, 0.3, 8);
    wall(0, 4, 10.3, 0.3);
    wall(-3, -4, 4.3, 0.3);
    wall(3, -4, 4.3, 0.3);
  }
  const blocked = (x, z) =>
    walls.some((w) => Math.abs(x - w.x) < w.w / 2 + 0.3 && Math.abs(z - w.z) < w.d / 2 + 0.3);
  function move(p, dx, dz) {
    const x = clamp(p.x + dx, width),
      z = clamp(p.z + dz, depth);
    if (!blocked(x, p.z)) p.x = x;
    if (!blocked(p.x, z)) p.z = z;
  }
  return { ground, walls, move, sites };
}

function geometry(data, world) {
  const vertices = [];
  function tri(a, b, c, color, light = 1) {
    const rgb = color.map((v) => (v * light) / 255);
    for (const p of [a, b, c]) vertices.push(...p, ...rgb);
  }
  function quad(a, b, c, d, color, light) {
    tri(a, b, c, color, light);
    tri(a, c, d, color, light);
  }
  function box(x, y, z, w, h, d, color) {
    const corners = [
      [-1, -1],
      [1, -1],
      [1, 1],
      [-1, 1],
    ].map(([i, j]) => [x + (i * w) / 2, y, z + (j * d) / 2]);
    const top = corners.map(([x, y, z]) => [x, y + h, z]);
    quad(...top, color, 1.12);
    for (let i = 0; i < 4; i++) {
      const j = (i + 1) % 4;
      quad(corners[i], corners[j], top[j], top[i], color, [1, 0.72, 0.63, 0.9][i]);
    }
  }
  const { cols, rows, step, heights } = data;
  const { ground, walls, sites } = world;
  const grid = heights.map((h, k) => [(k % cols) * step, h, Math.floor(k / cols) * step]);
  for (let j = 0; j < rows - 1; j++)
    for (let i = 0; i < cols - 1; i++) {
      const k = j * cols + i;
      const a = grid[k],
        b = grid[k + 1],
        c = grid[k + cols],
        d = grid[k + cols + 1];
      const color = a[1] > 150 ? [130, 139, 111] : [125, 146, 91];
      tri(a, b, c, color, 1 + (b[1] - c[1]) / step);
      tri(d, b, c, color, 1 + (b[1] - c[1]) / step);
    }
  const timber = [87, 62, 44],
    plaster = [224, 203, 156],
    slate = [54, 73, 78],
    amber = [255, 174, 57];
  for (const { x, y, z, w, d } of walls) box(x, y - 0.6, z, w, 4, d, plaster);
  for (const { x, y, z, kind, id } of sites) {
    if (kind !== 'home') {
      // Survey masts distinguish anchors from satellite outposts.
      box(x, y - 1, z, 0.45, 17, 0.45, slate);
      box(x, y + 13, z, 4, 2, 4, kind === 'anchor' ? amber : [96, 211, 199]);
      continue;
    }
    // Follow the terrain down the approach, with a broad step at the door.
    const path = (side, i) => [
      x + side * (0.9 + i * 0.022),
      ground(x + side * (0.9 + i * 0.022), z - 4 - i) + 0.025,
      z - 4 - i,
    ];
    for (let i = 0; i < 20; i++) {
      quad(path(-1, i), path(1, i), path(1, i + 1), path(-1, i + 1), [178, 152, 110]);
    }
    box(x, y - 0.8, z, 10, 0.99, 8, timber);
    box(x, y - 0.45, z - 4.4, 2.5, 0.56, 0.9, timber);
    const roof = Number(id.slice(-1)) % 2 ? [157, 70, 46] : slate;
    for (const sign of [-1, 1]) {
      const edge = x + sign * 5.6;
      quad(
        [edge, y + 3.2, z - 4.6],
        [edge, y + 3.2, z + 4.6],
        [x, y + 5.7, z + 4.6],
        [x, y + 5.7, z - 4.6],
        roof,
        sign === 1 ? 0.7 : 1,
      );
      const end = z + sign * 4;
      tri([x - 5, y + 3.4, end], [x + 5, y + 3.4, end], [x, y + 5.7, end], plaster, 0.93);
      box(x + sign * 3, y + 1.2, z - 4.17, 1.6, 1.35, 0.1, slate);
      box(x + sign * 3, y + 1.2, z - 4.24, 0.09, 1.35, 0.06, plaster);
      box(x + sign * 3, y + 1.8, z - 4.24, 1.6, 0.09, 0.06, plaster);
      box(x + sign * 0.93, y, z - 4.16, 0.16, 2.65, 0.25, timber);
    }
    box(x, y + 2.6, z - 4, 2.1, 0.81, 0.4, timber);
    box(x + 3, y + 3, z + 2, 0.85, 2.8, 0.85, timber);
    box(x, y + 0.2, z + 2, 2, 0.85, 0.9, timber);
    box(x, y + 1.05, z + 2, 0.45, 0.32, 0.35, amber);
  }
  // Stable groves, leaving the immediate approaches clear.
  let seed = 71;
  const random = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  for (const site of sites)
    for (let i = 0; i < 30; i++) {
      const angle = random() * Math.PI * 2,
        r = 12 + random() * 85;
      const x = site.x + r * Math.cos(angle),
        z = site.z + r * Math.sin(angle);
      if (
        x < 0 ||
        z < 0 ||
        x > (cols - 1) * step ||
        z > (rows - 1) * step ||
        sites.some((s) => Math.hypot(s.x - x, s.z - z) < 11)
      )
        continue;
      const y = ground(x, z),
        h = 5 + random() * 10;
      const shade = (dx, dz) => [x + dx, ground(x + dx, z + dz) + 0.035, z + dz];
      quad(
        shade(-0.4, -0.2),
        shade(0.6, 0.5),
        shade(h * 0.45, h * 0.36),
        shade(h * 0.27, h * 0.4),
        [87, 108, 71],
      );
      box(x, y - 0.4, z, 0.48, h * 0.48, 0.48, timber);
      const ring = Array.from({ length: 6 }, (_, j) => [
        x + h * 0.21 * Math.cos((j * Math.PI) / 3),
        y + h * 0.27,
        z + h * 0.21 * Math.sin((j * Math.PI) / 3),
      ]);
      for (let j = 0; j < 6; j++)
        tri(ring[j], ring[(j + 1) % 6], [x, y + h, z], [47, 92, 71], 0.74 + j * 0.08);
    }
  return new Float32Array(vertices);
}

function renderer(gl, vertices) {
  const program = gl.createProgram();
  function shader(type, source) {
    const s = gl.createShader(type);
    gl.shaderSource(s, source);
    gl.compileShader(s);
    if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(s));
    gl.attachShader(program, s);
  }
  shader(
    gl.VERTEX_SHADER,
    `#version 300 es
    layout(location=0) in vec3 point;
    layout(location=1) in vec3 color;
    uniform vec3 eye;
    uniform vec2 turn;
    uniform vec2 tilt;
    uniform float aspect;
    out vec3 tint;
    out vec3 pos;
    void main(){
      vec3 p = point-eye;
      float forward = dot(p.xz,turn);
      float right = dot(p.xz,vec2(turn.y,-turn.x));
      float depth = dot(vec2(p.y,forward),tilt);
      float up = dot(vec2(p.y,forward),vec2(tilt.y,-tilt.x));
      gl_Position=vec4(1.65*right/aspect,1.65*up,1.00008*depth-.2,depth);
      tint=color;
      pos=point;
    }`,
  );
  shader(
    gl.FRAGMENT_SHADER,
    `#version 300 es
    precision highp float;
    in vec3 tint;
    in vec3 pos;
    uniform vec3 eye;
    out vec4 pixel;
    void main(){
      float dist=distance(pos,eye);
      float grain=fract(sin(dot(floor(pos.xz*6.),vec2(12.9898,78.233)))*43758.5453);
      vec3 surface=tint*(1.+(grain-.5)*.11*(1.-smoothstep(8.,60.,dist)));
      pixel=vec4(mix(surface,vec3(.78,.86,.87),smoothstep(15.,1600.,dist)),1.);
    }`,
  );
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(program));
  gl.useProgram(program);
  gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
  gl.bufferData(gl.ARRAY_BUFFER, vertices, gl.STATIC_DRAW);
  for (let i = 0; i < 2; i++) {
    gl.enableVertexAttribArray(i);
    gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 24, i * 12);
  }
  const loc = (name) => gl.getUniformLocation(program, name);
  const eye = loc('eye'),
    turn = loc('turn'),
    tilt = loc('tilt');
  gl.uniform1f(loc('aspect'), gl.canvas.width / gl.canvas.height);
  gl.enable(gl.DEPTH_TEST);
  gl.clearColor(0.78, 0.86, 0.87, 1);
  return (p, height) => {
    gl.uniform3f(eye, p.x, height, p.z);
    gl.uniform2f(turn, Math.sin(p.yaw), Math.cos(p.yaw));
    gl.uniform2f(tilt, Math.sin(p.pitch), Math.cos(p.pitch));
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.drawArrays(gl.TRIANGLES, 0, vertices.length / 6);
  };
}

export function openWalk(canvas, data, report) {
  const gl = canvas.getContext('webgl2');
  if (!gl) throw Error('WebGL 2 unavailable');
  const world = landscape(data);
  const draw = renderer(gl, geometry(data, world));
  const status = document.getElementById('walk-status');
  const select = document.getElementById('walk-site');
  const p = { x: 0, z: 0, yaw: 0, pitch: 0 };
  const keys = new Set();
  let relocated = true,
    dirty = true,
    last = 0,
    credit = 0;
  function visit() {
    const site = data.sites[select.selectedIndex];
    Object.assign(p, { x: site.x, z: site.z - 16, yaw: 0, pitch: 0.045 });
    relocated = dirty = true;
    canvas.focus({ preventScroll: true });
  }
  for (const s of data.sites) select.add(new Option(s.id + ' · ' + s.name, s.id));
  select.value = 'I01';
  select.onchange = visit;
  document.getElementById('walk-reset').onclick = visit;
  canvas.onkeydown = (e) => {
    if (
      e.ctrlKey ||
      e.metaKey ||
      e.altKey ||
      ![
        'KeyW',
        'KeyS',
        'KeyA',
        'KeyD',
        'ArrowLeft',
        'ArrowRight',
        'ArrowUp',
        'ArrowDown',
        'ShiftLeft',
        'ShiftRight',
      ].includes(e.code)
    )
      return;
    e.preventDefault();
    e.stopPropagation();
    keys.add(e.code);
  };
  canvas.onkeyup = (e) => keys.delete(e.code);
  canvas.onblur = () => keys.clear();
  canvas.onpointerdown = (e) => {
    canvas.focus();
    canvas.setPointerCapture(e.pointerId);
  };
  canvas.onpointermove = (e) => {
    if (!canvas.hasPointerCapture(e.pointerId)) return;
    p.yaw += e.movementX * 0.005;
    p.pitch = Math.max(-1.3, Math.min(1.3, p.pitch - e.movementY * 0.005));
    dirty = true;
  };
  const held = (code) => Number(keys.has(code));
  function frame(now) {
    credit += Math.min(100, now - last) * 0.06;
    last = now;
    const x = p.x,
      z = p.z;
    while (credit >= 1) {
      credit--;
      if (!keys.size) continue;
      p.yaw += (held('ArrowRight') - held('ArrowLeft')) * 0.035;
      const forward = held('KeyW') + held('ArrowUp') - held('KeyS') - held('ArrowDown');
      const side = held('KeyD') - held('KeyA');
      const stride =
        (held('ShiftLeft') || held('ShiftRight') ? 10 : 3) / 60 / Math.max(1, Math.hypot(forward, side));
      const sin = Math.sin(p.yaw),
        cos = Math.cos(p.yaw);
      world.move(p, (forward * sin + side * cos) * stride, (forward * cos - side * sin) * stride);
      dirty = true;
    }
    if (dirty) {
      const distance = (s) => Math.hypot(p.x - s.x, p.z - s.z);
      const near = data.sites.reduce((a, b) => (distance(a) < distance(b) ? a : b));
      const inside = near.kind === 'home' && Math.abs(p.x - near.x) < 5 && Math.abs(p.z - near.z) < 4;
      const y = inside ? near.y + 0.19 : world.ground(p.x, p.z);
      draw(p, y + 1.65);
      status.textContent =
        near.id +
        ' · ' +
        near.name +
        ' · ' +
        Math.round(distance(near)) +
        ' m · ' +
        Math.round(y) +
        ' m ASL · ' +
        Math.round(((((p.yaw * 180) / Math.PI) % 360) + 360) % 360) +
        '°' +
        (inside ? ' — ' + near.detail : '');
      if (x !== p.x || z !== p.z || relocated) report(p.x, p.z, p.x - x, p.z - z);
      relocated = false;
      dirty = false;
    }
    requestAnimationFrame(frame);
  }
  visit();
  requestAnimationFrame(frame);
  return (x, z) => {
    p.x = x;
    p.z = z;
    relocated = dirty = true;
  };
}
