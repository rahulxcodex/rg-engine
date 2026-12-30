import * as T from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { landscape } from "./terrain.js";
import { actors } from "./actors.js";
import { createSkyWeather } from "./sky_weather.js";
import { createWater } from "./water.js";
import { buildStructures } from "./structures.js";
import { createFX } from "./fx.js";
import { buildSettlements } from "./settlement.js";

const $ = (id) => document.getElementById(id);
const menu = $("menu");
const play = $("play");
const slots = $("slots");
const sites = $("sites");
const key = "karst.roam.v1.";

const QUALITY_PRESETS = {
  low: {
    scale: 80,
    shadowSize: 1024,
    shadowSpan: 34,
    foliageDensity: 0.55,
    grassDist: 125,
    treeDist: 280,
    tileRadius: 2,
    nearStep: 4,
    anisotropy: 2,
    effects: 0,
    streamRadius: 135,
    colorMax: 256,
    dataMax: 128,
    farClip: 15000,
  },
  medium: {
    scale: 100,
    shadowSize: 1536,
    shadowSpan: 44,
    foliageDensity: 0.65,
    grassDist: 140,
    treeDist: 360,
    tileRadius: 3,
    nearStep: 2,
    anisotropy: 4,
    effects: 1,
    streamRadius: 165,
    colorMax: 384,
    dataMax: 256,
    farClip: 15000,
  },
  high: {
    scale: 100,
    shadowSize: 2048,
    shadowSpan: 54,
    foliageDensity: 0.9,
    grassDist: 175,
    treeDist: 440,
    tileRadius: 3,
    nearStep: 2,
    anisotropy: 4,
    effects: 2,
    streamRadius: 195,
    colorMax: 512,
    dataMax: 256,
    farClip: 15000,
  },
  ultra: {
    scale: 100,
    shadowSize: 2048,
    shadowSpan: 68,
    foliageDensity: 1.0,
    grassDist: 210,
    treeDist: 560,
    tileRadius: 4,
    nearStep: 2,
    anisotropy: 8,
    effects: 3,
    streamRadius: 240,
    colorMax: 768,
    dataMax: 384,
    farClip: 15000,
  },
};

let timer;
function notice(text) {
  $("status").textContent = $("notice").textContent = text;
  clearTimeout(timer);
  timer = setTimeout(() => ($("notice").textContent = ""), 2500);
}

async function start() {
  menu.close();
  menu.showModal();

  const scene = new T.Scene();
  const camera = new T.PerspectiveCamera(75, 1, 0.25, 15000);
  // WebGL multisampling is fixed at context creation.
  let initialPreset = $("preset").value;
  try { initialPreset = JSON.parse(localStorage.getItem(key + "preset")) || initialPreset; } catch {}
  const renderer = new T.WebGLRenderer({ antialias: initialPreset !== "low", powerPreference: "high-performance" });
  renderer.toneMapping = T.ACESFilmicToneMapping;
  renderer.toneMappingExposure = 1.0;
  renderer.outputColorSpace = T.SRGBColorSpace;
  renderer.shadowMap.enabled = true;
  renderer.shadowMap.type = T.PCFSoftShadowMap;
  document.body.append(renderer.domElement);

  const sun = new T.DirectionalLight(0xfff3dc, 2.85);
  sun.castShadow = true;
  sun.shadow.mapSize.set(2048, 2048);
  Object.assign(sun.shadow.camera, {
    left: -56,
    right: 56,
    top: 56,
    bottom: -56,
    near: 1,
    far: 240,
  });
  sun.shadow.normalBias = 0.04;
  sun.shadow.bias = -0.00025;
  const hemi = new T.HemisphereLight(0xd9ecff, 0x6f6350, 1.15);
  scene.add(hemi, sun, sun.target);

  // Tactical LED flashlight (toggle with F)
  const flashlight = new T.SpotLight(0xfff1d6, 0, 56, Math.PI / 5.2, 0.45, 1.5);
  flashlight.castShadow = false;
  scene.add(flashlight, flashlight.target);
  let flashOn = false;

  const sky = createSkyWeather(scene, renderer);
  const fx = createFX(scene);

  const settingsEls = [...menu.querySelectorAll("input, select")].filter(
    (el) => el.id !== "sites" && el.id !== "slots",
  );
  let activePreset = QUALITY_PRESETS.high;
  let baseSunIntensity = 2.85;

  function applyShadowSize(size, span) {
    if (sun.shadow.mapSize.x !== size) {
      sun.shadow.mapSize.set(size, size);
      sun.shadow.map?.dispose();
      sun.shadow.map = null;
    }
    sun.shadow.camera.left = -span;
    sun.shadow.camera.right = span;
    sun.shadow.camera.top = span;
    sun.shadow.camera.bottom = -span;
    sun.shadow.camera.updateProjectionMatrix();
  }

  let ground = null;
  let population = null;

  function applyAllSettings() {
    const presetName = $("preset").value || "high";
    activePreset = QUALITY_PRESETS[presetName] || QUALITY_PRESETS.high;
    const scale = Math.max(0.5, Math.min(1.5, +$("scale").value / 100));
    renderer.setPixelRatio(Math.min(devicePixelRatio || 1, presetName === "low" ? 1 : 2) * scale);
    renderer.setSize(innerWidth, innerHeight);
    renderer.shadowMap.enabled = $("shadows").checked;
    if (!renderer.shadowMap.enabled && sun.shadow.map) {
      sun.shadow.map.dispose();
      sun.shadow.map = null;
    }
    applyShadowSize(activePreset.shadowSize, activePreset.shadowSpan);

    camera.aspect = innerWidth / innerHeight;
    camera.fov = +$("fov").value;
    camera.far = activePreset.farClip;
    camera.updateProjectionMatrix();

    sky.state.effectsLevel = +$("effects").value;
    sky.state.reducedFlash = $("reducedFlash").checked;
    fx.setReducedFlash($("reducedFlash").checked);
    fx.setEnabled(+$("effects").value > 0);

    const wp = sky.apply($("weather").value, sun, hemi, +$("brightness").value / 100, true);
    baseSunIntensity = wp.sunIntensity;

    if (ground) ground.applyPreset(activePreset);
    if (population) {
      population.setStreamRadius(activePreset.streamRadius);
      population.setTextureBudget(activePreset.colorMax || 512, activePreset.dataMax || 256);
    }
    if (!$("showPerf").checked) $("perf").textContent = "";
  }

  addEventListener("resize", applyAllSettings);

  for (const el of settingsEls) {
    const field = el.type === "checkbox" ? "checked" : "value";
    try {
      const saved = JSON.parse(localStorage.getItem(key + el.id));
      if (saved != null) el[field] = saved;
    } catch {}
    el.onchange = () => {
      if (el.id === "preset") {
        const p = QUALITY_PRESETS[el.value];
        if (p) {
          $("scale").value = p.scale;
          $("effects").value = p.effects;
          $("shadows").checked = el.value !== "low";
          try {
            localStorage.setItem(key + "shadows", JSON.stringify($("shadows").checked));
            localStorage.setItem(key + "scale", JSON.stringify(String(p.scale)));
            localStorage.setItem(key + "effects", JSON.stringify(String(p.effects)));
          } catch {}
        }
      }
      applyAllSettings();
      try {
        localStorage.setItem(key + el.id, JSON.stringify(el[field]));
      } catch {
        notice("Settings storage unavailable");
      }
    };
  }

  $("resetSettings").onclick = () => {
    const defaults = {
      preset: "low",
      weather: "midday",
      scale: "80",
      fov: "75",
      brightness: "100",
      effects: "0",
      fpscap: "0",
      sense: "8",
      volume: "50",
      shadows: false,
      reducedFlash: false,
      showPerf: false,
      peace: false,
      auto: true,
    };
    for (const [id, val] of Object.entries(defaults)) {
      const el = $(id);
      if (!el) continue;
      if (el.type === "checkbox") el.checked = val;
      else el.value = val;
      try { localStorage.removeItem(key + id); } catch {}
    }
    applyAllSettings();
    notice("Display & gameplay settings reset");
  };

  $("full").onclick = async () => {
    try {
      if (document.fullscreenElement) await document.exitFullscreen();
      else await document.documentElement.requestFullscreen();
    } catch {
      notice("Fullscreen unavailable");
    }
  };

  applyAllSettings();

  const [world, wasm] = await Promise.all([
    fetch("world.json").then((r) => r.json()),
    fetch("rg.wasm")
      .then((r) => r.arrayBuffer())
      .then((b) => WebAssembly.instantiate(b)),
  ]);
  const rg = wasm.instance.exports;

  ground = await landscape(scene, world, renderer);
  ground.applyPreset(activePreset);
  const water = createWater(scene, ground.field);
  const structures = buildStructures(scene, world, ground.field, ground.groundTextures, ground.tileOccTex);
  const settlements = buildSettlements(scene, world, ground.field, ground.groundTextures);

  ground.setFootprints(settlements.footprints);

  const weaponCamera = new T.PerspectiveCamera(58, camera.aspect, 0.025, 3);
  const hands = new T.Scene();
  const keyLight = new T.DirectionalLight(0xffedcf, 2.8);
  keyLight.position.set(-1, 2, 1);
  const rim = new T.DirectionalLight(0xc1ddff, 3);
  rim.position.set(1, 1, -2);
  hands.add(rim, keyLight, new T.HemisphereLight(0xe6f0ff, 0x7c786e, 1.65));
  const weapons = await Promise.all(
    ["rifle", "pistol"].map(async (name) => {
      const { scene: model } = await new GLTFLoader().loadAsync(name + ".glb");
      hands.add(model);
      return model;
    }),
  );
  function drawWeapon() {
    if ($("peace").checked || menu.open || population?.isDriving?.()) return;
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

  population = actors(scene, world, ground, notice, renderer, settlements, structures);
  population.setStreamRadius(activePreset.streamRadius);
  population.setTextureBudget(activePreset.colorMax || 512, activePreset.dataMax || 256);
  const enemies = population.enemies;

  const p = { x: 0, y: null, z: 0, yaw: 0, pitch: 0 };
  const keys = new Set();
  let driveState = null;
  const sounds = Object.fromEntries(
    ["shot", "reload", "growl"].map((n) => [n, new Audio(n + ".wav")]),
  );
  function sound(name) {
    const a = sounds[name];
    a.volume = +$("volume").value / 100;
    a.currentTime = 0;
    a.play().catch(() => {});
  }

  let jump = 0;
  let vy = 0;
  let firing = false;
  let pendingShot = false;
  let elapsed = 0;
  let last = performance.now();
  let lastRender = 0;
  let moving = false;
  let qaPose = null;
  let fpsSmoothed = 60;

  function pause() {
    keys.clear();
    pendingShot = firing = false;
    document.exitPointerLock();
    if (!menu.open) menu.showModal();
  }
  menu.oncancel = (e) => {
    e.preventDefault();
    play.click();
  };
  function refresh() {
    population.leaveVehicle();
    driveState = null;
    keys.clear();
    pendingShot = firing = false;
    jump = vy = 0;
    qaPose = null;
    p.y = ground.height(p.x, p.z);
    ground.update(p, 99);
    population.update(p);
  }
  function travel() {
    const a = world.sites.find((a) => a.id === sites.value);
    Object.assign(p, { x: a.east_m, y: ground.height(a.east_m, a.north_m - 32), z: a.north_m - 32, yaw: 0, pitch: 0 });
    refresh();
    notice(a.name);
  }
  function reset() {
    rg.restore_roam(100, 25, 360, 30, 15, 90, 2, 0, 0, 0, enemies.length);
    population.reset();
    travel();
  }
  for (const a of world.sites) sites.add(new Option(a.id + "　" + a.name, a.id));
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
    const spawn = population.exitPosition(p);
    if (!spawn) return notice("Save skipped · move the vehicle clear of obstacles");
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
      p: { x: spawn.x, z: spawn.z, yaw: p.yaw, pitch: p.pitch },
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
      const { stats, actors: savedActors, site, p: q } = data;
      const valid = (x, z) =>
        Number.isFinite(x) && Number.isFinite(z) && x >= 0 && x <= 8000 && z >= 0 && z <= 6000;
      if (
        !valid(q.x, q.z) ||
        !Number.isFinite(q.yaw) ||
        !Number.isFinite(q.pitch) ||
        !world.sites.some((a) => a.id === site) ||
        savedActors.length !== enemies.length ||
        !savedActors.every(
          ([x, z, h], i) => valid(x, z) && Number.isInteger(h) && h >= 0 && h <= enemies[i].max,
        ) ||
        stats.length !== 10 ||
        !stats.every((n) => Number.isInteger(n) && n >= 0 && n <= 360) ||
        !rg.restore_roam(...stats, savedActors.filter((a) => a[2]).length)
      )
        throw Error();
      Object.assign(p, { x: q.x, y: ground.height(q.x, q.z), z: q.z, pitch: q.pitch, yaw: q.yaw });
      sites.value = site;
      enemies.forEach((o, i) => {
        [o.x, o.z, o.hp] = savedActors[i];
        o.wait = 0;
        o.root?.position.set(o.x, population.objectElevation(o), -o.z);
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
    renderer.domElement
      .requestPointerLock?.()
      ?.catch?.(() => notice("Click the scene to capture mouse"));
    play.textContent = "Resume";
  };

  document.addEventListener("pointerlockchange", () => {
    if (!document.pointerLockElement && !qaPose) pause();
  });
  addEventListener("blur", () => {
    if (!qaPose) pause();
  });
  addEventListener("pagehide", () => {
    if (moving && $("auto").checked && rg.health()) save("Auto");
  });
  addEventListener("mousemove", (e) => {
    if (menu.open || !document.pointerLockElement) return;
    if (population.isDriving()) return;
    const sensitivity = +$("sense").value * 0.00025;
    p.yaw -= e.movementX * sensitivity;
    p.pitch = T.MathUtils.clamp(p.pitch - e.movementY * sensitivity, -1.5, 1.5);
  });
  renderer.domElement.onmousedown = (e) => {
    if (!document.pointerLockElement) renderer.domElement.requestPointerLock();
    else if (e.button === 0) {
      if (population.isDriving()) return;
      if ($("peace").checked) notice("Peaceful mode on — press P to draw weapon");
      else pendingShot = firing = true;
    }
  };
  addEventListener("mouseup", (e) => { if (e.button === 0) firing = false; });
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
      case "KeyF":
        flashOn = !flashOn;
        notice(flashOn ? (population.isDriving() ? "Headlights on" : "Flashlight on") : (population.isDriving() ? "Headlights off" : "Flashlight off"));
        break;
      case "KeyP":
        $("peace").checked = !$("peace").checked;
        try { localStorage.setItem(key + "peace", JSON.stringify($("peace").checked)); } catch {}
        notice($("peace").checked ? "Peaceful mode on (weapon holstered)" : "Combat enabled (weapon drawn)");
        break;
      case "KeyV":
        population.toggleVehicleCam();
        break;
      case "F5":
        save("Quick");
        break;
      case "F9":
        load("Quick");
        break;
      case "KeyE":
        population.interact(p, rg);
        if (population.isDriving()) {
          pendingShot = firing = false;
          jump = vy = 0;
        } else driveState = null;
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
        if (!population.isDriving() && !jump) vy = 5;
        break;
    }
  });

  const down = (k) => Number(keys.has(k));
  const forwardVec = new T.Vector3();

  function tick() {
    if (population.isDriving()) {
      rg.step(false, false);
      driveState = population.updateDriving(1 / 60, keys, p);
      if (rg.ticks() % 18 === 0) {
        ground.update(p, 2);
        population.update(p);
      }
      if (rg.ticks() % 3600 === 0 && $("auto").checked && rg.health()) save("Auto");
      return;
    }
    driveState = null;

    const f = down("KeyW") - down("KeyS");
    const r = down("KeyD") - down("KeyA");
    const sprint = rg.step(!!(f || r) && keys.has("ShiftLeft"), false);
    if (p.y == null) p.y = ground.height(p.x, p.z);
    if (f || r) {
      const speed = (sprint ? 8.2 : 4.2) / 60 / Math.hypot(f, r);
      const s = Math.sin(p.yaw);
      const c = Math.cos(p.yaw);
      const dx = (r * c - f * s) * speed;
      const dz = (f * c + r * s) * speed;
      if (!population.blocked(p.x, p.z, dx, 0, p.y))
        p.x = T.MathUtils.clamp(p.x + dx, 1, 7999);
      if (!population.blocked(p.x, p.z, 0, dz, p.y))
        p.z = T.MathUtils.clamp(p.z + dz, 1, 5999);
    }
    // Smoothly step up stairs, porches, thresholds, decks & bridges!
    const targetY = population.walkHeight(p.x, p.z, p.y);
    p.y += (targetY - p.y) * Math.min(1, 0.35);

    jump = Math.max(0, jump + vy / 60);
    vy = jump ? vy - 12 / 60 : 0;
    const trigger = pendingShot || firing;
    pendingShot = false;
    if (trigger && !$("peace").checked && rg.fire()) {
      camera.position.set(p.x, p.y + 1.72 + jump, -p.z);
      camera.rotation.set(p.pitch, p.yaw, 0, "YXZ");
      camera.updateMatrixWorld();
      sound("shot");
      const hit = population.shoot(camera, rg);
      camera.getWorldDirection(forwardVec);
      fx.fireShot(camera.position.clone().addScaledVector(forwardVec, 0.4), forwardVec, hit?.hitPoint, hit?.isEnemy);
      p.pitch = Math.min(1.5, p.pitch + 0.004);
    }
    population.tick(p, rg, $("peace").checked, sound);
    if (!rg.health()) {
      pause();
      play.textContent = "Respawn";
      notice("You fell · load or respawn");
    }
    if (rg.ticks() % 20 === 0) {
      ground.update(p, 2);
      population.update(p);
    }
    if (rg.ticks() % 3600 === 0 && $("auto").checked && rg.health()) save("Auto");
  }

  function updatePresentation(dt) {
    if (qaPose) {
      camera.position.set(qaPose.x, ground.height(qaPose.x, qaPose.z) + (qaPose.dy ?? 1.72), -qaPose.z);
      camera.rotation.set(qaPose.pitch ?? 0, qaPose.yaw ?? 0, 0, "YXZ");
    } else if (driveState) {
      camera.position.lerp(driveState.camPos, Math.min(1, dt * 8.5 + 0.15));
      camera.lookAt(driveState.lookAt);
    } else {
      const h = p.y == null ? ground.height(p.x, p.z) : p.y;
      camera.position.set(p.x, h + 1.72 + jump, -p.z);
      camera.rotation.set(p.pitch, p.yaw, 0, "YXZ");
    }

    // Texel-snapped directional sun shadow camera eliminates shimmer while moving
    const span = activePreset.shadowSpan;
    const texel = (span * 2) / activePreset.shadowSize;
    const sx = Math.round(camera.position.x / texel) * texel;
    const sz = Math.round(camera.position.z / texel) * texel;
    sun.target.position.set(sx, camera.position.y, sz);
    sun.position.copy(sun.target.position).addScaledVector(sky.state.sunDir, 95);

    // Flashlight / vehicle headlights
    camera.getWorldDirection(forwardVec);
    if (driveState) {
      flashlight.intensity = flashOn ? 85 : 0;
      flashlight.distance = 85;
      flashlight.position.set(p.x + driveState.forward.x * 1.9, (p.y ?? ground.height(p.x, p.z)) + 0.9, -p.z + driveState.forward.z * 1.9);
      flashlight.target.position.copy(flashlight.position).addScaledVector(driveState.forward, 26);
    } else {
      flashlight.intensity = flashOn ? 42 : 0;
      flashlight.distance = 56;
      flashlight.position.copy(camera.position);
      flashlight.target.position.copy(camera.position).addScaledVector(forwardVec, 12);
    }

    sky.update(dt, camera.position, sun, baseSunIntensity);
    ground.setEnvironment(dt, qaPose || p, sky.state.sunDir, sky.state.wetness);
    population.setWetness(sky.state.wetness);
    water.update(dt, sky.state);
    structures.update(camera.position, sky.state.practicalBoost);
    fx.update(dt, camera.position, sky.state.fogDensity * 80);

    const refPos = qaPose || p;
    const district = world.districts.find(
      ({ bounds_m: [a, b, c, d] }) => refPos.x >= a && refPos.z >= b && refPos.x < c && refPos.z < d,
    );
    $("where").textContent =
      (district?.name || "Karst Valley") +
      "　 /　" +
      Math.round(refPos.x) +
      " E　" +
      Math.round(refPos.z) +
      " N";

    const promptEl = $("prompt");
    if (menu.open || qaPose) {
      promptEl.textContent = "";
    } else {
      const it = population.findNearestInteractable(p);
      promptEl.textContent = it ? it.label : "";
    }

    if (driveState) {
      $("hud").textContent =
        `Driving · ${driveState.name}　|　${driveState.speedKmh} km/h　|　[W/S] Drive　[A/D] Steer　[Space] Brake　[V] Cam　[F] Lights　[E] Exit`;
    } else {
      $("hud").textContent =
        "HP " +
        rg.health() +
        "　 Armor " +
        rg.shield() +
        "　 Stamina " +
        Math.round(rg.stamina() / 3.6) +
        "%　 + " +
        rg.bag(1) +
        (flashOn ? "　 [F] Light" : "") +
        ($("peace").checked ? "　 |　Peaceful [P]" :
        "　 |　" +
        (rg.gun() ? "Pistol" : "Rifle") +
        "　" +
        (rg.reloading() ? "Reloading" : rg.ammo() + " / " + (rg.gun() ? "∞" : rg.bag(0))));
    }
  }

  let lastSceneStats = { calls: 0, triangles: 0 };

  let perfUpdateAt = 0;
  function frame(now) {
    requestAnimationFrame(frame);
    const cap = menu.open ? 15 : +$("fpscap").value;
    if (cap > 0 && now - lastRender < 1000 / cap - 1) return;
    const dt = Math.min(0.1, (now - last) / 1000);
    last = now;
    lastRender = now;
    if (dt > 0) fpsSmoothed = fpsSmoothed * 0.9 + (1 / dt) * 0.1;

    if (!menu.open) {
      moving = true;
      elapsed += dt;
      while (elapsed >= 1 / 60 && !menu.open) {
        tick();
        elapsed -= 1 / 60;
      }
      population.frame(dt, p);
    }

    updatePresentation(dt);
    renderer.render(scene, camera);
    lastSceneStats = { calls: renderer.info.render.calls, triangles: renderer.info.render.triangles };
    if ($("showPerf").checked && now >= perfUpdateAt) {
      perfUpdateAt = now + 500;
      $("perf").textContent =
        `${Math.round(fpsSmoothed)} FPS · ${lastSceneStats.calls} draws · ${Math.round(lastSceneStats.triangles / 1000)}k tris · Material textures ~${population.estimatedTextureMB()} MB · ${sky.state.preset}`;
    }
    drawWeapon();
  }

  // Deterministic QA hook used by qa/capture.mjs for matched before/after captures & metrics
  window.__karstQA = {
    setState({ preset, env, flash, peace, pose }) {
      if (preset && preset in QUALITY_PRESETS) {
        $("preset").value = preset;
        const cfg = QUALITY_PRESETS[preset];
        $("scale").value = cfg.scale;
        $("effects").value = cfg.effects;
        $("shadows").checked = preset !== "low";
      }
      if (env) $("weather").value = env;
      if (typeof peace === "boolean") $("peace").checked = peace;
      if (typeof flash === "boolean") flashOn = flash;
      applyAllSettings();
      if (pose) {
        qaPose = { ...pose };
        p.x = pose.x;
        p.z = pose.z;
        p.y = ground.height(pose.x, pose.z);
        p.yaw = pose.yaw ?? 0;
        p.pitch = pose.pitch ?? 0;
        ground.update(p, 99);
        population.update(p);
      } else {
        qaPose = null;
      }
    },
    waitReady: () => population.ready(),
    interact: () => population.interact(p, rg),
    renderOnce: () => {
      population.frame(0.016, p);
      updatePresentation(0.016);
      renderer.render(scene, camera);
      lastSceneStats = { calls: renderer.info.render.calls, triangles: renderer.info.render.triangles };
      if ($("showPerf").checked) {
        $("perf").textContent =
          `${Math.round(fpsSmoothed)} FPS · ${lastSceneStats.calls} draws · ${Math.round(lastSceneStats.triangles / 1000)}k tris · Material textures ~${population.estimatedTextureMB()} MB · ${sky.state.preset}`;
      }
      drawWeapon();
    },
    triBreakdown: () => {
      let instTris = 0, meshTris = 0;
      const top = [];
      scene.traverse((o) => {
        if (!o.visible || !o.geometry) return;
        const idx = o.geometry.index;
        const per = idx ? idx.count / 3 : (o.geometry.attributes.position?.count || 0) / 3;
        if (o.isInstancedMesh) {
          const t = per * o.count;
          instTris += t;
          if (t > 20000) top.push({ kind: "inst", name: o.name || o.parent?.name || "", count: o.count, per: Math.round(per), tris: Math.round(t) });
        } else if (o.isMesh) {
          meshTris += per;
          if (per > 20000) top.push({ kind: "mesh", name: o.name || o.parent?.name || "", tris: Math.round(per) });
        }
      });
      top.sort((a, b) => b.tris - a.tris);
      return { instTris: Math.round(instTris), meshTris: Math.round(meshTris), top: top.slice(0, 12) };
    },
    stats: () => ({
      draw_calls: lastSceneStats.calls,
      triangles: lastSceneStats.triangles,
      est_vram_mb: population.estimatedTextureMB(),
      house_infill: settlements.houseCount,
      geometries: renderer.info.memory.geometries,
      textures: renderer.info.memory.textures,
      preset: $("preset").value,
      weather: $("weather").value,
      ...ground.stats(),
    }),
  };

  requestAnimationFrame(frame);
}

start().catch((e) => {
  console.error(e);
  notice("Startup failed · " + e.message);
});
