// Isolate the planned single walker for camera review. Never included in the client.
async (record) => {
  const g = window.review;
  g.reset();
  const original = {
    spawn: g.spawn,
    chase: g.chase,
    play: g.mix.play,
    update: g.mix.update,
  };
  const ctx = record ? new OfflineAudioContext(2, 22050 * 90, 22050) : null;
  const master = ctx?.createDynamicsCompressor();
  master?.connect(ctx.destination);
  // Schedule the same samples against simulation time during non-realtime rendering.
  const loops = {};
  g.mix.update = () => {
    if (!record) return;
    const time = g.run.ticks() / 60;
    const inside = Math.max(
      0,
      Math.min(1, 6 - Math.abs(g.player.z - 41), 7 - Math.abs(g.player.x + 41)),
    );
    for (const n of ["wind", "room"]) {
      if (!loops[n]) {
        const src = ctx.createBufferSource();
        src.buffer = g.sounds[n];
        src.loop = true;
        loops[n] = ctx.createGain();
        src.connect(loops[n]).connect(master);
        src.start();
      }
      if (g.run.ticks() % 6 === 1)
        loops[n].gain.setValueAtTime(
          0.09 * (n === "wind" ? 1 - inside : inside),
          time,
        );
    }
  };
  g.mix.play = (
    name,
    volume = 1,
    rate = 1,
    p,
    bus,
    tag,
    offset = 0,
    length = 1,
  ) => {
    if (!record) return;
    const src = ctx.createBufferSource(),
      gain = ctx.createGain(),
      pan = ctx.createStereoPanner();
    src.buffer = g.sounds[name];
    src.playbackRate.value = rate;
    if (p) {
      const dx = p.x - g.player.x,
        dz = p.z - g.player.z,
        d = Math.hypot(dx, dz);
      pan.pan.value =
        (dx * Math.cos(g.yaw) - dz * Math.sin(g.yaw)) / Math.max(1, d);
      volume *= Math.min(1, 3 / d) * (g.nav.clear(p, g.player) ? 1 : 0.45);
    }
    gain.gain.value = volume;
    src.connect(gain).connect(pan).connect(master);
    src.start(
      g.run.ticks() / 60,
      src.buffer.duration * offset,
      src.buffer.duration * length,
    );
  };
  g.spawn = () => {
    if (g.run.ticks() === 1) original.spawn.call(g);
  };
  g.chase = () => {
    if (g.run.ticks() >= 900) original.chase.call(g);
  };
  // seconds, x, z, yaw, pitch
  const keys = [
    [0, -56, 36, 0, -0.15],
    [3, -56, 36, -0.91, -0.75],
    [5, -56, 36, -0.91, -0.75],
    [8, -56, 35, 0, -0.1],
    [15, -56, 30, 0, -0.04],
    [18, -56, 30, 0, -0.065],
    [20, -56, 30, 0, -0.1],
    [24, -56, 26, 0.64, -0.2],
    [27, -56, 23, 1.09, -0.25],
    [30, -56, 23, 1.09, -0.25],
    [33, -56, 24, -0.3, -0.69],
    [35, -56, 26, -2.05, -0.1],
    [41, -48, 30, -2.25, 0],
    [46, -41, 32, -Math.PI, 0],
    [51, -41, 37, -Math.PI, -0.12],
    [55, -41, 39.3, -Math.PI, -0.67],
    [58, -41, 39.3, -Math.PI, -0.67],
    [61, -41, 40.3, -Math.PI / 2, -0.14],
    [65, -41, 40.3, 0, -0.12],
    [69, -41, 40.3, 1.01, -0.15],
    [73, -41, 39, 0, -0.1],
    [76, -41, 38, 0, -0.32],
    [79, -41, 38, 0, -0.32],
    [82, -41, 33, 0.82, 0],
    [87, -51, 30, 1.52, -0.12],
    [90, -56, 30, 0, -0.12],
  ];
  const action = {
    235: "KeyE",
    1080: "shoot",
    1086: "shoot",
    1092: "shoot",
    1644: "shoot",
    1950: "shoot",
    3360: "KeyE",
    3690: "KeyR",
    4620: "KeyQ",
  };
  const log = [];
  function advance() {
    const t = g.run.ticks(),
      time = (t + 1) / 60;
    const i = keys.findIndex((k) => k[0] >= time),
      a = keys[i - 1],
      b = keys[i];
    const f = (time - a[0]) / (b[0] - a[0]);
    const [_, x, z, yaw, pitch] = a.map((v, j) => v + (b[j] - v) * f);
    g.yaw = yaw;
    g.pitch = pitch;
    const dx = ((x - g.player.x) * 60) / 4.7,
      dz = ((z - g.player.z) * 60) / 4.7;
    g.stickX = dx * Math.cos(yaw) - dz * Math.sin(yaw);
    g.stickZ = dx * Math.sin(yaw) + dz * Math.cos(yaw);
    if (action[t] === "shoot") g.shoot();
    else if (action[t]) g.action(action[t]);
    g.tick();
    if (t % 300 === 299 || action[t])
      log.push([
        t,
        g.player.x,
        g.player.z,
        g.run.health(),
        g.run.kills(),
        g.run.ammo(),
        g.run.bag(7),
        g.run.bag(1),
        g.effects.length,
      ]);
  }
  window.captureFrame = () => {
    for (let i = 0; i < 6; i++) advance();
    g.draw();
    return g.canvas.toDataURL("image/jpeg", 0.9).split(",")[1];
  };
  window.finishCapture = async () => {
    const sound = await ctx.startRendering();
    const interleaved = new Int16Array(sound.length * 2);
    for (let c = 0; c < 2; c++) {
      const ch = sound.getChannelData(c);
      for (let i = 0; i < ch.length; i++)
        interleaved[2 * i + c] = Math.round(
          32767 * Math.max(-1, Math.min(1, ch[i])),
        );
    }
    window.stereo = new Uint8Array(interleaved.buffer);
    return log;
  };
  if (!record) {
    for (let i = 0; i < 5400; i++) advance();
    Object.assign(g, { spawn: original.spawn, chase: original.chase });
    Object.assign(g.mix, { update: original.update, play: original.play });
    return log;
  }
};
