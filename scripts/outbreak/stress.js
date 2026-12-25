async () => {
  const g = review,
    r = g.run;
  const check = (ok, msg) => {
    if (!ok) throw Error(msg);
  };
  const logs = {};
  const originalRandom = Math.random;
  let seed = 516;
  const random = () =>
    (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  Math.random = random;
  g.reset();
  g.tick();
  check(g.nearest?.id === 7, "West Road pack");
  g.action("KeyE");
  check(r.bag(7) === 1, "pack transfer");
  g.shoot();
  g.action("KeyR");
  const count = r.ammo(),
    reserve = r.bag(0);
  for (let i = 0; i < 43; i++) g.tick();
  check(r.reloading() === 44, "reload clock");
  g.action("Digit3");
  check(
    ![...g.mix.voices].some((v) => v.tag === "reload"),
    "stale reload sound",
  );
  for (let i = 0; i < 100; i++) g.tick();
  g.action("Digit1");
  check(
    !r.reloading() && r.ammo() === count && r.bag(0) === reserve,
    "cancelled transfer",
  );
  logs.cancel = true;
  const sizes = [];
  for (let i = 0; i < 3; i++) {
    seed = 516;
    g.reset();
    g.tick();
    g.draw();
    sizes.push([
      g.dynamic.children.length,
      g.renderer.info.memory.geometries,
      g.renderer.info.memory.textures,
      g.mix.voices.size,
    ]);
    g.action("KeyQ");
    for (let j = 0; j < 81; j++) g.tick();
    check(
      g.effects.some((f) => f.smoke),
      "smoke launch",
    );
  }
  check(
    sizes[2].every((n, i) => n <= sizes[1][i]),
    "resource growth " + JSON.stringify(sizes),
  );
  logs.restarts = sizes;
  g.reset();
  g.tick();
  const e = g.enemies[0],
    a = e.obj.position;
  g.player.set(-41, 0, 38);
  a.set(-41, 0, 34);
  check(g.nav.clear(g.player, a, 0.35), "door path");
  for (const z of [36, 46]) check(g.nav.free(-41, z, 0.43), "blocked clinic");
  check(
    g.nav.clear({ x: -41, z: 34 }, { x: -41, z: 48 }, 0.35),
    "blocked triage aisle",
  );
  check(!g.nav.clear({ x: -45, z: 34 }, { x: -45, z: 38 }), "missing wall");
  const center = a.clone().set(-41, 0, 36);
  g.burst(center, 0x999999, 8, 510, true);
  for (let i = 0; i < 60; i++) g.grenades();
  g.chase();
  check(a.z === 34, "walker saw through smoke");
  for (let i = 0; i < 451; i++) g.grenades();
  g.chase();
  check(a.z > 34, "walker did not reacquire");
  logs.smoke = true;
  // Reach wave five with the same adapter as normal play. Accelerate breaks in the fixture.
  g.reset();
  while (r.wave() < 5) {
    if (r.spawn()) r.kill();
    r.step(false, false);
    check(r.ticks() < 18000, "wave timeout");
  }
  for (let t = 0; t < 3500 && r.live() < 18; t++) {
    r.step(false, false);
    g.spawn();
  }
  check(r.live() === 18 && g.enemies.length === 18, "crowd size");
  g.action("KeyQ");
  for (let i = 0; i < 85; i++) g.tick();
  const times = [];
  let now = performance.now();
  g.firing = true;
  for (let i = 0; i < 32; i++) {
    for (let j = 0; j < 3; j++) g.tick();
    g.draw();
    await new Promise(requestAnimationFrame);
    const next = performance.now();
    times.push(next - now);
    now = next;
  }
  g.firing = false;
  logs.crowd = {
    start: 18,
    end: g.enemies.length,
    frames: times.slice(2),
    draws: g.renderer.info.render.calls,
    triangles: g.renderer.info.render.triangles,
    voices: g.mix.voices.size,
  };
  g.reset();
  g.mix.stop();
  check(g.mix.voices.size === 0, "audio after stop");
  Math.random = originalRandom;
  return logs;
};
