import * as T from "three";
import { landscape } from "./terrain.js";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { actors } from "./actors.js";
const $ = (id) => document.getElementById(id);
const menu = $("menu"),
  play = $("play"),
  slots = $("slots"),
  sites = $("sites");
const key = "karst.roam.v1.";
let timer;
function notice(text) {
  $("status").textContent = $("notice").textContent = text;
  clearTimeout(timer);
  timer = setTimeout(() => ($("notice").textContent = ""), 2500);
}
async function start() {
  menu.close();
  menu.showModal();
  const scene = new T.Scene(),
    camera = new T.PerspectiveCamera(75, 1, 0.06, 450);
  const renderer = new T.WebGLRenderer({ antialias: true });
  const canvas = renderer.domElement;
  document.body.append(canvas);
  scene.background = new T.Color(0xb6cbd2);
  scene.fog = new T.FogExp2(scene.background, 0.009);
  const sun = new T.DirectionalLight(0xffedcd, 2.15);
  sun.castShadow = true;
  sun.shadow.mapSize.set(1536, 1536);
  Object.assign(sun.shadow.camera, {
    left: -42,
    right: 42,
    top: 42,
    bottom: -42,
    near: 1,
    far: 165,
  });
  sun.shadow.normalBias = 0.045;
  scene.add(new T.HemisphereLight(0xe1efff, 0x887861, 1.6), sun, sun.target);
  const settings = [...menu.querySelectorAll("input")];
  function resize() {
    renderer.setPixelRatio(+$("scale").value / 100);
    renderer.setSize(innerWidth, innerHeight);
    renderer.shadowMap.enabled = $("shadows").checked;
    renderer.shadowMap.type = T.PCFSoftShadowMap;
    camera.aspect = innerWidth / innerHeight;
    camera.fov = +$("fov").value;
    camera.updateProjectionMatrix();
  }
  addEventListener("resize", resize);
  for (const input of settings) {
    const field = input.type === "checkbox" ? "checked" : "value";
    try {
      const saved = JSON.parse(localStorage.getItem(key + input.id));
      if (saved != null) input[field] = saved;
    } catch {}
    input.onchange = () => {
      resize();
      try {
        localStorage.setItem(key + input.id, JSON.stringify(input[field]));
      } catch {
        notice("Settings storage unavailable");
      }
    };
  }
  resize();
  $("full").onclick = async () => {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await document.documentElement.requestFullscreen();
    } catch {
      notice("Fullscreen unavailable");
    }
  };
  const [world, wasm] = await Promise.all([
    fetch("world.json").then((r) => r.json()),
    fetch("rg.wasm")
      .then((r) => r.arrayBuffer())
      .then((b) => WebAssembly.instantiate(b)),
  ]);
  const rg = wasm.instance.exports,
    ground = await landscape(scene, world);
  const weaponCamera = new T.PerspectiveCamera(58, camera.aspect, 0.025, 3);
  const hands = new T.Scene(),
    keyLight = new T.DirectionalLight(0xffedcf, 2);
  keyLight.position.set(-1, 2, 1);
  hands.add(keyLight, new T.HemisphereLight(0xffffff, 0x808080, 1.35));
  const weapons = await Promise.all(
    ["rifle", "pistol"].map(async (name) => {
      const { scene: model } = await new GLTFLoader().loadAsync(name + ".glb");
      hands.add(model);
      return model;
    }),
  );
  function drawWeapon() {
    if ($("peace").checked || menu.open) return;
    weaponCamera.aspect = camera.aspect;
    weaponCamera.updateProjectionMatrix();
    const reload = Math.sin((Math.PI * rg.reloading()) / (rg.gun() ? 65 : 87));
    const recoil = Math.max(0, rg.cooldown() - 1) * 0.006;
    weapons.forEach((gun, i) => {
      gun.visible = i === Number(!!rg.gun());
      gun.position.set(
        0.204,
        -0.21 - reload * 0.12 + Math.sin(rg.ticks() * 0.04) * 0.003,
        -0.33 + recoil,
      );
      gun.rotation.set(0.095 + recoil, 0.18, -reload * 0.7);
    });
    renderer.autoClear = false;
    renderer.clearDepth();
    renderer.render(hands, weaponCamera);
    renderer.autoClear = true;
  }
  const population = actors(scene, world, ground, notice),
    enemies = population.enemies;
  const p = { x: 0, z: 0, yaw: 0, pitch: 0 },
    keys = new Set();
  const sounds = Object.fromEntries(
    ["shot", "reload", "growl"].map((n) => [n, new Audio(n + ".wav")]),
  );
  function sound(name) {
    const a = sounds[name];
    a.volume = +$("volume").value / 100;
    a.currentTime = 0;
    a.play().catch(() => {});
  }
  let jump = 0,
    vy = 0,
    firing = false,
    elapsed = 0,
    last = performance.now(),
    moving = false;
  function pause() {
    keys.clear();
    firing = false;
    document.exitPointerLock();
    if (!menu.open) menu.showModal();
  }
  menu.oncancel = (e) => {
    e.preventDefault();
    play.click();
  };
  function refresh() {
    keys.clear();
    firing = false;
    jump = vy = 0;
    ground.update(p);
    population.update(p);
  }
  function travel() {
    const a = world.sites.find((a) => a.id === sites.value);
    Object.assign(p, { x: a.east_m, z: a.north_m - 32, yaw: 0, pitch: 0 });
    refresh();
    notice(a.name);
  }
  function reset() {
    rg.restore_roam(100, 25, 360, 30, 15, 90, 2, 0, 0, 0, enemies.length);
    population.reset();
    travel();
  }
  for (const a of world.sites)
    sites.add(new Option(a.id + "　" + a.name, a.id));
  sites.value = "I1";
  reset();
  $("travel").onclick = () => {
    if (!rg.health()) reset();
    else travel();
    play.click();
  };
  function labels() {
    for (const opt of slots.options) {
      let date = "";
      try {
        date = JSON.parse(localStorage.getItem(key + opt.value))?.date;
      } catch {}
      opt.textContent = opt.value + " · " + (date || "Empty");
    }
    $("save").disabled = slots.value === "Auto";
  }
  for (const name of ["Manual 1", "Manual 2", "Manual 3", "Quick", "Auto"])
    slots.add(new Option(name, name));
  slots.onchange = labels;
  labels();
  function save(slot) {
    if (!rg.health()) return notice("Respawn or load a save");
    const stats = [
      rg.health(),
      rg.shield(),
      rg.stamina(),
      rg.magazine(0),
      rg.magazine(2),
      rg.bag(0),
      rg.bag(1),
      rg.gun(),
      rg.reloading(),
      rg.cooldown(),
    ];
    const data = {
      date: new Date().toLocaleString(),
      p,
      stats,
      site: sites.value,
      actors: enemies.map((o) => [o.x, o.z, o.hp]),
    };
    try {
      localStorage.setItem(key + slot, JSON.stringify(data));
      labels();
      notice("Saved · " + slot);
    } catch {
      notice("Save failed · check available storage");
    }
  }
  function load(slot) {
    try {
      const data = JSON.parse(localStorage.getItem(key + slot));
      if (!data) return notice("Empty slot");
      const { stats, actors, site, p: q } = data;
      const valid = (x, z) =>
        Number.isFinite(x) &&
        Number.isFinite(z) &&
        x >= 0 &&
        x <= 8000 &&
        z >= 0 &&
        z <= 6000;
      if (
        !valid(q.x, q.z) ||
        !Number.isFinite(q.yaw) ||
        !Number.isFinite(q.pitch) ||
        !world.sites.some((a) => a.id === site) ||
        actors.length !== enemies.length ||
        !actors.every(
          ([x, z, h], i) =>
            valid(x, z) && Number.isInteger(h) && h >= 0 && h <= enemies[i].max,
        ) ||
        stats.length !== 10 ||
        !stats.every((n) => Number.isInteger(n) && n >= 0 && n <= 360) ||
        !rg.restore_roam(...stats, actors.filter((a) => a[2]).length)
      )
        throw Error();
      Object.assign(p, { x: q.x, z: q.z, pitch: q.pitch, yaw: q.yaw });
      sites.value = site;
      enemies.forEach((o, i) => {
        [o.x, o.z, o.hp] = actors[i];
        o.wait = 0;
        o.root?.position.set(o.x, ground.height(o.x, o.z), -o.z);
      });
      refresh();
      notice("Loaded · " + slot);
    } catch {
      notice("Invalid save · choose another slot");
    }
  }
  $("save").onclick = () => save(slots.value);
  $("load").onclick = () => load(slots.value);
  await population.ready();
  play.disabled = false;
  play.textContent = "Explore valley";
  play.onclick = () => {
    if (!rg.health()) reset();
    menu.close();
    canvas
      .requestPointerLock()
      ?.catch(() => notice("Click the scene to capture mouse"));
    play.textContent = "Resume";
  };
  document.addEventListener("pointerlockchange", () => {
    if (!document.pointerLockElement) pause();
  });
  addEventListener("blur", pause);
  addEventListener("pagehide", () => {
    if (moving && $("auto").checked && rg.health()) save("Auto");
  });
  addEventListener("mousemove", (e) => {
    if (menu.open || !document.pointerLockElement) return;
    const sensitivity = +$("sense").value * 0.00025;
    p.yaw -= e.movementX * sensitivity;
    p.pitch = T.MathUtils.clamp(p.pitch - e.movementY * sensitivity, -1.5, 1.5);
  });
  canvas.onmousedown = (e) => {
    if (!document.pointerLockElement) canvas.requestPointerLock();
    else if (e.button === 0) firing = true;
  };
  addEventListener("mouseup", () => (firing = false));
  addEventListener("keyup", (e) => keys.delete(e.code));
  addEventListener("keydown", (e) => {
    if (["F5", "F9", "F11"].includes(e.code)) e.preventDefault();
    if (e.repeat) return;
    if (e.code === "F11") return $("full").click();
    if (menu.open) return;
    keys.add(e.code);
    switch (e.code) {
      case "Escape":
        pause();
        break;
      case "F5":
        save("Quick");
        break;
      case "F9":
        load("Quick");
        break;
      case "KeyE":
        population.supply(p, rg);
        break;
      case "KeyH":
        rg.consume(1);
        break;
      case "Digit1":
        rg.select(0);
        break;
      case "Digit2":
        rg.select(2);
        break;
      case "KeyR":
        if (rg.reload()) sound("reload");
        break;
      case "Space":
        if (!jump) vy = 5;
        break;
    }
  });
  const down = (k) => Number(keys.has(k));
  function tick() {
    const f = down("KeyW") - down("KeyS"),
      r = down("KeyD") - down("KeyA");
    const sprint = rg.step(!!(f || r) && keys.has("ShiftLeft"), false);
    if (f || r) {
      const speed = (sprint ? 8 : 4) / 60 / Math.hypot(f, r),
        s = Math.sin(p.yaw),
        c = Math.cos(p.yaw);
      const dx = (r * c - f * s) * speed,
        dz = (f * c + r * s) * speed;
      if (!population.blocked(p.x, p.z, dx, 0))
        p.x = T.MathUtils.clamp(p.x + dx, 1, 7999);
      if (!population.blocked(p.x, p.z, 0, dz))
        p.z = T.MathUtils.clamp(p.z + dz, 1, 5999);
    }
    jump = Math.max(0, jump + vy / 60);
    vy = jump ? vy - 12 / 60 : 0;
    if (firing && !$("peace").checked && rg.fire()) {
      sound("shot");
      population.shoot(camera, rg);
    }
    population.tick(p, rg, $("peace").checked, sound);
    if (!rg.health()) {
      pause();
      play.textContent = "Respawn";
      notice("You fell · load or respawn");
    }
    if (rg.ticks() % 30 === 0) {
      ground.update(p);
      population.update(p);
    }
    if (rg.ticks() % 3600 === 0 && $("auto").checked && rg.health())
      save("Auto");
  }
  function frame(now) {
    const dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    if (!menu.open) {
      moving = true;
      elapsed += dt;
      while (elapsed >= 1 / 60 && !menu.open) {
        tick();
        elapsed -= 1 / 60;
      }
      population.frame(dt);
    }
    const h = ground.height(p.x, p.z);
    camera.position.set(p.x, h + 1.72 + jump, -p.z);
    camera.rotation.set(p.pitch, p.yaw, 0, "YXZ");
    sun.target.position.copy(camera.position);
    sun.position.copy(camera.position).add(new T.Vector3(-40, 62, 28));
    const district = world.districts.find(
      ({ bounds_m: [a, b, c, d] }) =>
        p.x >= a && p.z >= b && p.x < c && p.z < d,
    );
    $("where").textContent =
      district.name +
      "　 /　" +
      Math.round(p.x) +
      " E　" +
      Math.round(p.z) +
      " N";
    $("hud").textContent =
      "HP " +
      rg.health() +
      "　 Armor " +
      rg.shield() +
      "　 Stamina " +
      Math.round(rg.stamina() / 3.6) +
      "%　 + " +
      rg.bag(1) +
      "　 |　" +
      (rg.gun() ? "Pistol" : "Rifle") +
      "　" +
      (rg.reloading()
        ? "Reloading"
        : rg.ammo() + " / " + (rg.gun() ? "∞" : rg.bag(0)));
    renderer.render(scene, camera);
    drawWeapon();
    requestAnimationFrame(frame);
  }
  frame(performance.now());
}
start().catch((e) => {
  console.error(e);
  notice("Startup failed · " + e.message);
});
