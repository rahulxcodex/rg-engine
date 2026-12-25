import { models as modelFiles } from "./inventory.mjs";
import { mergeGeometries } from "three/addons/utils/BufferGeometryUtils.js";
import { Contacts } from "./contacts.js";
import { shelter } from "./route.mjs";
import { clone as cloneRig } from "three/addons/utils/SkeletonUtils.js";
import { Mix } from "./mix.js";
import { pose, animate, cueAt } from "./motion.mjs";
import { clinic, puddle, room } from "./route.mjs";
import { asset } from "./resources.js";
import * as T from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { HDRLoader } from "three/addons/loaders/HDRLoader.js";
import { MobileResolution } from "../resolution.mjs";
import { world, V, canvasMap } from "./world.js";
const $ = (id) => document.getElementById(id);
const items = [
  "Ammo",
  "Medkit",
  "Plate",
  "Boost",
  "Frag",
  "Smoke",
  "Stun",
  "Pack",
  "Weapon",
];
const keys = ["", "H", "P", "B", "G", "Q", "F"];
const guns = ["AR-30  /  AUTO", "S8  /  PUMP", "P15  /  SIDEARM"];
const colors = [
  0xffc555, 0xff4540, 0x499fff, 0x61e192, 0xba863c, 0xe4e4d0, 0xff8844,
  0xc472ff, 0xff843e,
];
const range = (a, b) => Math.hypot(a.x - b.x, a.z - b.z);
const clamp = T.MathUtils.clamp;
const pad = (n) => String(n).padStart(2, "0");
// Test smoke between the player and each pursuer, including the endpoints.
function cover(a, b, center, radius) {
  const x = b.x - a.x,
    z = b.z - a.z;
  const t = clamp(
    ((center.x - a.x) * x + (center.z - a.z) * z) / (x * x + z * z || 1),
    0,
    1,
  );
  return Math.hypot(a.x + t * x - center.x, a.z + t * z - center.z) < radius;
}
const up = new V(0, 1, 0);
const touch = matchMedia("(pointer:coarse)").matches;
const step = 1 / 60;
const origin = new V();
// Bake static local transforms once. Repeated kit instances share geometry and materials.
function batchModel(model) {
  const groups = new Map();
  model.updateMatrixWorld(true);
  model.traverse((m) => {
    if (!m.isMesh) return;
    const list = groups.get(m.material) ?? [];
    list.push(m.geometry.clone().applyMatrix4(m.matrixWorld));
    groups.set(m.material, list);
  });
  const root = new T.Group();
  for (const [material, list] of groups) {
    const mesh = new T.Mesh(mergeGeometries(list), material);
    mesh.receiveShadow = true;
    root.add(mesh);
  }
  return root;
}

export class Game {
  constructor(options, pause, finish) {
    Object.assign(this, { options, pause, finish });
    this.canvas = $("view");
    this.scene = new T.Scene();
    this.hands = new T.Scene();
    this.eye = new T.PerspectiveCamera(72, 1, 0.04, 230);
    this.fp = new T.PerspectiveCamera(62, 1, 0.013, 4);
    this.resolution = new MobileResolution();
    this.controls = new Set();
    this.sounds = {};
    this.player = new V();
    this.dynamic = new T.Group();
    this.scene.add(this.dynamic);
  }
  unlockAudio() {
    if (!window.AudioContext) return;
    this.audio ??= new AudioContext();
    this.audio.resume();
  }
  async init() {
    const gl = this.canvas.getContext("webgl2", {
      antialias: false,
      powerPreference: "high-performance",
    });
    if (!gl) throw Error("WebGL 2 required");
    const vendor = gl.getExtension("WEBGL_debug_renderer_info");
    this.software =
      vendor &&
      /swiftshader|llvmpipe|software/i.test(
        gl.getParameter(vendor.UNMASKED_RENDERER_WEBGL),
      );
    this.renderer = new T.WebGLRenderer({ canvas: this.canvas, context: gl });
    this.requestMouse();
    this.renderer.toneMapping = T.ACESFilmicToneMapping;
    this.renderer.toneMappingExposure = 1.12;
    this.renderer.autoClear = false;
    this.renderer.info.autoReset = false;
    this.renderer.shadowMap.type = T.PCFShadowMap;
    const loader = new GLTFLoader();
    const textures = new T.LoadingManager();
    const ready = new Promise((resolve, reject) => {
      textures.onLoad = resolve;
      textures.onError = (url) => reject(new Error(url));
    });
    const files = modelFiles.map((n) =>
      loader.loadAsync(asset("assets/" + n + ".glb")),
    );
    const hdr = new HDRLoader().loadAsync(
      asset("assets/the_sky_is_on_fire.hdr"),
    );
    const wasm = fetch(asset("outbreak.wasm"))
      .then((r) => r.arrayBuffer())
      .then((b) => WebAssembly.instantiate(b));
    this.mix = new Mix(this);
    Object.assign(this, world(this.scene, new T.TextureLoader(textures)));
    const [module, sky, models] = await Promise.all([
      wasm,
      hdr,
      Promise.all(files),
      ready,
      this.mix.load(),
    ]);
    this.run = module.instance.exports;
    sky.mapping = T.EquirectangularReflectionMapping;
    // A distant skydome keeps the horizon blended into the valley haze.
    this.dome = new T.Mesh(
      new T.SphereGeometry(48, 48, 24),
      new T.ShaderMaterial({
        side: T.BackSide,
        depthWrite: false,
        uniforms: {
          sky: { value: sky },
          day: { value: 1 },
          mist: { value: new T.Color() },
        },
        vertexShader: `varying vec3 v; void main(){
    v=position; gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.0);
    gl_Position.z=gl_Position.w;
   }`,
        fragmentShader: `uniform sampler2D sky;uniform float day;uniform vec3 mist;
   varying vec3 v;
   void main(){
    vec3 d=normalize(v);
    float u=fract(atan(d.z,d.x)/6.283185+.966);
    float t=asin(d.y)/3.14159;
    vec3 light=texture2D(sky,vec2(u,.5+max(.0,t-.024))).rgb*vec3(.92,.84,.78)*day;
    light=mix(light,vec3(dot(light,vec3(.3,.59,.11))),.64);
    gl_FragColor=vec4(mix(mist,light,smoothstep(.008,.10,t)),1.);
    #include <tonemapping_fragment>
    #include <colorspace_fragment>
   }`,
      }),
    );
    this.scene.add(this.dome);
    this.env = sky;
    this.scene.environmentIntensity = 0.58;
    this.scene.environmentRotation.y = 2.96;
    this.scene.fog = new T.FogExp2(0xceb299, 0.0155);
    this.sun = new T.DirectionalLight(0xffdeb7, 3.4);
    this.sun.castShadow = true;
    Object.assign(this.sun.shadow.camera, {
      left: -32,
      right: 32,
      top: 32,
      bottom: -32,
      near: 0.5,
      far: 145,
    });
    this.sun.shadow.mapSize.setScalar(1536);
    this.sun.shadow.bias = -0.00035;
    this.sun.shadow.normalBias = 0.032;
    this.skyLight = new T.HemisphereLight(0xcee6ff, 0x8d8a85, 1.05);
    this.scene.add(this.skyLight, this.sun, this.sun.target);
    this.hands.add(
      this.sun.clone(),
      new T.HemisphereLight(0xfff6e3, 0xcebdac, 1.55),
    );
    this.hands.children[0].position.set(-2, 4, -1);
    this.flash = new T.PointLight(0xff962e, 0, 1.3);
    this.hands.add(this.flash);
    this.zombie = models[0].scene;
    this.zombie.traverse((m) => {
      if (!m.isMesh) return;
      m.castShadow = true;
      m.receiveShadow = true;
      if (m.material.name === "eyes")
        m.material.emissive.set(0xff8e00).multiplyScalar(4);
    });
    this.guns = models.slice(1, 4).map((m) => m.scene);
    this.hands.add(...this.guns);
    this.arPose = pose(this.guns[0]);
    this.muzzle = this.guns[0].getObjectByName("Muzzle");
    this.walker = models[7].scene;
    this.walker.traverse((m) => {
      if (m.isMesh) m.castShadow = true;
    });
    const frame = batchModel(models[4].scene);
    for (const z of clinic.doors) {
      const doorway = frame.clone();
      doorway.position.set(clinic.x, 0, z);
      this.scene.add(doorway);
    }
    this.kit = {
      1: batchModel(models[5].scene),
      7: batchModel(models[8].scene),
      0: batchModel(models[9].scene),
      5: batchModel(models[10].scene),
    };
    const rain = models[6].scene;
    rain.position.set(puddle.x, 0.004, puddle.z);
    this.scene.add(rain);
    this.makeProps();
    this.bind();
    this.resize();
  }
  makeProps() {
    this.lootModels = items.map((name, id) => {
      const group = new T.Group();
      const add = (geo, c, x, y, z, lit = false) => {
        const mesh = new T.Mesh(
          geo,
          lit
            ? new T.MeshBasicMaterial({ color: c })
            : new T.MeshStandardMaterial({ color: c, roughness: 0.58 }),
        );
        mesh.position.set(x, y, z);
        group.add(mesh);
      };
      const c = colors[id];
      if (this.kit[id]) {
        group.add(this.kit[id]);
      } else if (id >= 4 && id < 7) {
        add(new T.CylinderGeometry(0.105, 0.105, 0.24, 16), c, 0, 0, 0);
        add(
          new T.CylinderGeometry(0.063, 0.06, 0.085, 12),
          0x363735,
          0,
          0.16,
          0,
        );
        add(new T.TorusGeometry(0.046, 0.009, 6, 16), 0xccccc0, 0.06, 0.19, 0);
      } else {
        const w = id === 8 ? 0.84 : 0.44,
          h = 0.26;
        add(new T.BoxGeometry(w, h, 0.3), c, 0, 0, 0);
        for (const s of [-1, 1])
          add(
            new T.BoxGeometry(0.04, h + 0.02, 0.32),
            0x282821,
            s * w * 0.34,
            0,
            0,
          );
      }
      add(new T.CylinderGeometry(0.012, 0.012, 0.68, 6), c, 0, 0.55, 0, true);
      const ring = new T.Mesh(
        new T.RingGeometry(0.35, 0.37, 32),
        new T.MeshBasicMaterial({ color: c, side: T.DoubleSide }),
      );
      ring.rotation.x = -Math.PI / 2;
      group.userData.base =
        id === 5 ? 0.096 : this.kit[id] ? 0 : id >= 4 && id < 7 ? 0.12 : 0.14;
      ring.position.y = 0.012 - group.userData.base;
      group.add(ring);
      return group;
    });
    const puff = canvasMap(128, 128, (c) => {
      const g = c.createRadialGradient(64, 64, 0, 64, 64, 64);
      g.addColorStop(0, "white");
      g.addColorStop(0.42, "#ffffffb0");
      g.addColorStop(1, "#ffffff00");
      c.fillStyle = g;
      c.fillRect(0, 0, 128, 128);
    });
    this.puff = puff;
    this.contactShadow = new T.Mesh(
      new T.PlaneGeometry(1, 1),
      new T.MeshBasicMaterial({
        map: puff,
        color: 0x101512,
        transparent: true,
        opacity: 0.76,
        depthWrite: false,
      }),
    );
    this.contactShadow.rotation.x = -Math.PI / 2;
    for (const [x, z, w, d] of [
      [-59.5, 21, 3.2, 6],
      [-44.5, 38, 4, 2.3],
      [-44.45, 39.64, 1.1, 1.1],
    ]) {
      const shadow = this.contactShadow.clone();
      shadow.scale.set(w, d, 1);
      shadow.position.set(x, room({ x, z }) ? 0.04 : 0.015, z);
      this.scene.add(shadow);
    }
    this.flare = new T.Sprite(
      new T.SpriteMaterial({
        map: puff,
        color: 0xffa435,
        blending: T.AdditiveBlending,
        transparent: true,
      }),
    );
    this.hands.add(this.flare);
    this.contacts = new Contacts(this);
    this.spritePool = [];
    this.beacon = new T.Mesh(
      new T.CylinderGeometry(0.86, 2.7, 36, 32),
      new T.MeshBasicMaterial({
        color: 0x77ffbd,
        transparent: true,
        opacity: 0.28,
        depthWrite: false,
      }),
    );
    this.beacon.position.y = 18;
    this.scene.add(this.beacon);
  }
  resize() {
    const w = innerWidth,
      h = innerHeight;
    const high = this.options.quality === "High",
      low = this.options.quality === "Low" || (this.software && !high);
    this.lite = low;
    this.scene.environment = this.hands.environment = low ? null : this.env;
    this.scene.fog.density = low ? 0.031 : 0.0155;
    this.eye.far = low ? 62 : 230;
    this.sectors.forEach((obj) => {
      if (
        !obj.isMesh ||
        (!obj.material.isMeshStandardMaterial && !obj.userData.original)
      )
        return;
      if (!obj.userData.original) {
        const m = obj.material;
        obj.userData.original = m;
        obj.userData.simple = new T.MeshLambertMaterial({
          map: m.map,
          vertexColors: m.vertexColors,
          color: m.color,
          emissive: m.emissive,
        });
      }
      obj.material = low ? obj.userData.simple : obj.userData.original;
    });
    const ratio = high
      ? Math.min(1.5, devicePixelRatio)
      : low
        ? Math.min(1, Math.sqrt((this.software ? 170000 : 340000) / (w * h)))
        : this.resolution.scale(w, h, devicePixelRatio);
    this.renderer.setSize(Math.round(w * ratio), Math.round(h * ratio), false);
    this.renderer.shadowMap.enabled =
      !low && (high || this.resolution.level < 2);
    for (const cam of [this.eye, this.fp]) {
      cam.aspect = w / h;
      cam.updateProjectionMatrix();
    }
  }
  reset() {
    this.mix.stop();
    this.throwTime = 0;
    this.swapTime = 0;
    this.run.reset(this.options.primary);
    for (const gun of this.guns)
      gun.traverse((m) => {
        if (m.material?.name === "finish")
          m.material.color.set(
            [0x887258, 0xad3a22, 0x477594][this.options.finish],
          );
      });
    for (const e of this.effects || []) this.spritePool.push(e.obj);
    for (const e of [...(this.enemies ?? []), ...(this.falls ?? [])])
      this.releaseRig(e.obj);
    this.falls = [];
    this.dynamic.clear();
    Object.assign(this, {
      yaw: 0,
      pitch: 0,
      bob: 0,
      jump: 0,
      vy: 0,
      kick: 0,
      recoil: 0,
      damage: 0,
      marker: 0,
      ads: 0,
      sprinting: false,
      elapsed: 0,
      nearest: null,
      noticeUntil: 0,
      lastWave: 1,
      enemies: [],
      drops: [],
      projectiles: [],
      effects: [],
    });
    this.player.set([0, -56, 56][this.options.spawn] ?? 0, 0, 36);
    this.eye.position.set(this.player.x, 1.62, 36);
    this.contacts.reset();
    this.nav.update(this.player);
    this.stickX = this.stickZ = 0;
    this.caches.forEach((a) => this.drop(...a));
    this.notify("Survive 5 waves  ·  E to collect", 240);
  }
  requestMouse() {
    if (!touch && !document.pointerLockElement)
      this.canvas.requestPointerLock?.()?.catch(() => {});
  }
  start(reset) {
    this.unlockAudio();
    if (reset) this.reset();
    this.active = true;
    this.last = performance.now();
    this.requestMouse();
    if (reset) this.tick();
    this.frame(this.last);
  }
  stop() {
    this.mix.stop();
    this.active = false;
    cancelAnimationFrame(this.request);
    this.controls.clear();
    this.firing = this.aiming = false;
    this.stickX = this.stickZ = 0;
    this.drag = null;
    $("stick").firstChild.style.transform = "";
    if (document.pointerLockElement) document.exitPointerLock();
  }
  notify(msg, ticks = 120) {
    $("notice").textContent = msg;
    this.noticeUntil = this.run.ticks() + ticks;
  }
  bind() {
    const on = (name, f) => window.addEventListener(name, f);
    on("resize", () => this.resize());
    on("blur", () => {
      if (this.active) this.pause();
    });
    document.addEventListener("visibilitychange", () => {
      if (document.hidden && this.active) this.pause();
    });
    document.addEventListener("pointerlockchange", () => {
      if (!document.pointerLockElement && this.active && !touch) this.pause();
    });
    on("keydown", (e) => {
      if (!this.active || e.repeat) return;
      if (e.code === "Escape") {
        this.pause();
        return;
      }
      if (e.code === "Space") e.preventDefault();
      this.controls.add(e.code);
      this.action(e.code);
    });
    on("keyup", (e) => this.controls.delete(e.code));
    this.canvas.oncontextmenu = (e) => e.preventDefault();
    this.canvas.onpointerdown = (e) => {
      if (!this.active) return;
      if (!document.pointerLockElement) {
        this.canvas.setPointerCapture(e.pointerId);
        this.drag = { x: e.clientX, y: e.clientY, id: e.pointerId };
        if (!touch) this.canvas.requestPointerLock?.()?.catch(() => {});
      }
      if (e.pointerType === "touch") return;
      if (e.button === 0) {
        this.firing = true;
        this.shoot();
      }
      if (e.button === 2) this.aiming = true;
    };
    on("pointermove", (e) => {
      if (!this.active) return;
      const locked = document.pointerLockElement === this.canvas;
      if (!locked && this.drag?.id !== e.pointerId) return;
      const dx = locked ? e.movementX : e.clientX - this.drag.x,
        dy = locked ? e.movementY : e.clientY - this.drag.y;
      if (!locked) Object.assign(this.drag, { x: e.clientX, y: e.clientY });
      const s =
        (((touch ? 0.0052 : 0.0024) * this.options.sensitivity) / 100) *
        (1 - this.ads * 0.45);
      this.yaw -= dx * s;
      this.pitch = clamp(this.pitch - dy * s, -1.38, 1.38);
    });
    const release = (e) => {
      if (e.pointerId === this.drag?.id) this.drag = null;
      if (e.pointerType !== "touch") {
        if (!e.button) this.firing = false;
        if (e.button === 2) this.aiming = false;
      }
    };
    on("pointerup", release);
    on("pointercancel", release);
    $("belt").innerHTML = keys
      .slice(1)
      .map(
        (k, i) =>
          '<button id="supply' +
          (i + 1) +
          '"><kbd>' +
          k +
          "</kbd><b></b><span>" +
          items[i + 1] +
          "</span></button>",
      )
      .join("");
    for (let i = 1; i < 7; i++)
      $("supply" + i).onclick = () => this.action("Key" + keys[i]);
    $("pickup").onclick = () => this.action("KeyE");
    $("reload").onclick = () => this.action("KeyR");
    $("jump").onclick = () => this.action("Space");
    $("swap").onclick = () => {
      for (let n = 1; n <= 3; n++)
        if (this.run.select((this.run.gun() + n) % 3)) break;
    };
    $("shoot").onpointerdown = (e) => {
      e.target.setPointerCapture(e.pointerId);
      this.firing = true;
      this.shoot();
    };
    $("shoot").onlostpointercapture = () => (this.firing = false);
    $("aim").onclick = () => (this.aiming = !this.aiming);
    const stick = $("stick");
    stick.onpointerdown = (e) => {
      stick.setPointerCapture(e.pointerId);
      stick.onpointermove(e);
    };
    stick.onpointermove = (e) => {
      if (!stick.hasPointerCapture(e.pointerId)) return;
      const b = stick.getBoundingClientRect();
      this.stickX = clamp((e.clientX - b.x - 53) / 40, -1, 1);
      this.stickZ = clamp((e.clientY - b.y - 53) / 40, -1, 1);
      stick.firstChild.style.transform =
        "translate(" + 35 * this.stickX + "px," + 35 * this.stickZ + "px)";
    };
    stick.onlostpointercapture = () => {
      this.stickX = this.stickZ = 0;
      stick.firstChild.style.transform = "";
    };
  }
  action(code) {
    const r = this.run;
    if (!this.active) return;
    if (code === "Space" && this.jump === 0) this.vy = 4.5;
    if (code === "KeyR" && r.reload()) this.reloadCue();
    if (code.startsWith("Digit")) {
      const id = Number(code.at(-1)) - 1;
      if (r.gun() !== id && id >= 0 && id < 3 && r.select(id)) {
        this.mix.stop("reload");
        this.swapTime = 15;
        this.kick = 0;
      } else if (id >= 0 && id < 3 && r.gun() !== id)
        this.notify("Find a weapon case");
    }
    if (code === "KeyE" && this.nearest) {
      const d = this.nearest;
      if (r.take(d.id)) {
        this.mix.play("pack", 0.5, 1, null, "interface");
        this.notify(
          [
            "+30 ammo",
            "Medkit collected",
            "Plate collected",
            "Boost collected",
            "Frag collected",
            "Smoke collected",
            "Stun collected",
            "Pack equipped · Double capacity",
            "Both primaries + ammo",
          ][d.id],
        );
        this.dynamic.remove(d.obj);
        this.drops.splice(this.drops.indexOf(d), 1);
        this.nearest = null;
      } else this.notify("Already full");
    }
    const id = keys.indexOf(code.replace("Key", ""));
    if (id > 0) {
      if (!r.consume(id)) {
        this.notify(r.bag(id) ? "Already full or active" : "No " + items[id]);
        return;
      }
      this.mix.play("pack", 0.39, 1.3, null, "interface");
      if (id < 4) {
        this.notify(items[id] + " used");
        return;
      }
      this.throwTime = 24;
      const obj = this.lootModels[id].clone();
      obj.remove(...obj.children.slice(-2));
      obj.scale.setScalar(0.58);
      obj.position.copy(this.eye.position);
      this.dynamic.add(obj);
      this.projectiles.push({
        obj,
        id,
        v: this.forward().multiplyScalar(14).addScaledVector(up, 3.4),
        life: 78,
      });
    }
  }
  reloadCue() {
    const r = this.run;
    if (r.gun() !== 0) {
      this.mix.play("reload", 0.65, 1, null, "weapons", "reload");
      return;
    }
    const i = cueAt(r.reloading());
    if (i >= 0 && i < 4)
      this.mix.play(
        "reload",
        0.65,
        1,
        null,
        "weapons",
        "reload",
        [0, 0.21, 0.45, 0.73][i],
        [0.21, 0.24, 0.28, 0.27][i],
      );
  }
  forward() {
    return new V(
      -Math.sin(this.yaw) * Math.cos(this.pitch),
      Math.sin(this.pitch),
      -Math.cos(this.yaw) * Math.cos(this.pitch),
    );
  }
  drop(x, z, id) {
    const obj = this.lootModels[id].clone();
    obj.position.set(
      x,
      obj.userData.base + (room({ x, z }) ? 0.031 : 0.003),
      z,
    );
    const shadow = this.contactShadow.clone();
    shadow.position.y = 0.003 - obj.userData.base;
    shadow.scale.setScalar(id === 5 ? 0.32 : id === 7 ? 0.94 : 0.77);
    obj.add(shadow);
    const high = obj.children.slice(0, -3);
    const markers = obj.children.slice(-3, -1);
    this.dynamic.add(obj);
    this.drops.push({ obj, id, shadow, high, markers });
    if (this.drops.length > 155) this.dynamic.remove(this.drops.shift().obj);
  }
  releaseRig(obj) {
    const skeletons = new Set();
    obj.traverse((m) => {
      if (m.isSkinnedMesh) skeletons.add(m.skeleton);
    });
    for (const skeleton of skeletons) skeleton.dispose();
  }
  spawn() {
    const r = this.run,
      p = this.player;
    if (r.delay() || !r.pending() || r.live() >= 18) return;
    let x, z;
    for (let i = 0; i < 50; i++) {
      const a =
        r.ticks() === 1
          ? 0
          : this.yaw +
            (Math.random() - 0.5) *
              (r.wave() === 1 && i < 12 ? 2.7 : Math.PI * 2);
      const d = r.ticks() === 1 ? 14 : 12 + Math.random() * 14;
      x = p.x - Math.sin(a) * d;
      z = p.z - Math.cos(a) * d;
      if (
        this.nav.reachable(x, z) &&
        !this.enemies.some((e) => range(e.obj.position, { x, z }) < 1)
      ) {
        const inView =
          Math.cos(a - this.yaw) > 0.2 && this.nav.clear(p, { x, z });
        if (r.ticks() === 1 || !inView) break;
      }
      if (i === 49) return;
    }
    if (!r.spawn()) return;
    const type =
      r.wave() >= 3 && r.pending() % 5 === 0
        ? 2
        : r.wave() >= 2 && r.pending() % 3 === 1
          ? 1
          : 0;
    const obj = new T.Group();
    const part = (name, x = 0, y = 0, z = 0) => {
      const m = this.zombie.getObjectByName(name).clone();
      m.position.set(x, y, z);
      obj.add(m);
      return m;
    };
    const bones = {};
    if (!type) {
      const rig = cloneRig(this.walker);
      obj.add(rig);
      rig.traverse((b) => {
        if (b.isBone) bones[b.name] = b;
      });
    }
    const torso = type ? part("torso") : bones.Chest;
    if (type === 2) part("armor");
    if (type === 1)
      torso.traverse((m) => {
        if (m.material?.name === "coat") {
          this.runnerCoat ??= m.material.clone();
          this.runnerCoat.color.set(0xad4225);
          m.material = this.runnerCoat;
        }
      });
    const arms = [],
      legs = [];
    if (type)
      for (const s of [-1, 1]) {
        arms.push(part("arm", s * 0.25, 1.4, 0.11));
        legs.push(part("leg", s * 0.105, 0.94));
      }
    const size = [1, 0.94, 1.25][type];
    obj.position.set(x, 0, z);
    obj.scale.setScalar(size);
    const shadow = this.contactShadow.clone();
    shadow.scale.setScalar(1.24);
    obj.add(shadow);
    this.dynamic.add(obj);
    this.enemies.push({
      shadow,
      obj,
      torso,
      arms,
      legs,
      size,
      type,
      bones: type ? null : bones,
      hit: 0,
      pace: 0,
      stunPose: 0,
      phase: Math.random() * 6,
      stun: 0,
      attack: 0,
      hp: [82, 65, 220][type] + Math.min(150, (r.wave() - 1) * 9),
      speed: [1.34, 3.32, 0.99][type] + Math.min(1.65, (r.wave() - 1) * 0.14),
    });
    if (type || r.ticks() === 1)
      this.mix.play(
        "growl",
        0.36,
        type === 2 ? 0.7 : 1,
        obj.position,
        "threats",
      );
  }
  wound(e, dmg, head) {
    e.hp -= dmg;
    e.hit = 13;
    this.marker = 9;
    $("hit").style.color = head ? "#ff5f29" : "white";
    if (e.hp > 0) return;
    this.run.kill();
    const p = e.obj.position;
    this.drop(
      p.x,
      p.z,
      e.type === 2
        ? 2
        : Math.random() < 0.35
          ? 0
          : 1 + Math.floor(Math.random() * 6),
    );
    e.shadow.visible = false;
    this.falls.push({ obj: e.obj, life: 29 });
    this.enemies.splice(this.enemies.indexOf(e), 1);
    this.burst(p, 0x9c6945, 1, 15);
    if (head) this.notify("Headshot", 44);
  }
  shoot() {
    const r = this.run;
    if (!r.ammo()) {
      this.action("KeyR");
      return;
    }
    if (!r.fire()) return;
    const gun = r.gun(),
      p = this.eye.position,
      dir = this.forward();
    this.mix.play("shot", 0.69, [1, 0.63, 1.27][gun]);
    this.recoil = gun === 1 ? 1.6 : 1;
    this.kick = 4;
    for (let i = 0; i < (gun === 1 ? 9 : 1); i++) {
      const v = dir.clone();
      if (i)
        v.add(
          new V().randomDirection().multiplyScalar(0.065 * Math.random()),
        ).normalize();
      const hit = this.nav.contact(p, v, 98);
      let best = hit?.t ?? 98,
        target,
        head;
      for (const e of this.enemies) {
        const a = e.obj.position;
        // Vertical capsule approximated by overlapping spheres with a smaller head.
        for (const [y, rad] of [
          [1.68, 0.205],
          [1.31, 0.327],
          [0.93, 0.28],
          [0.56, 0.234],
          [0.24, 0.22],
        ]) {
          const center = new V(a.x, y * e.size + a.y, a.z);
          if (e.bones && y > 1.5)
            e.bones.Head.localToWorld(center.set(0, 0.13, 0.046));
          const diff = center.sub(p);
          const t = diff.dot(v),
            disc = (rad * e.size) ** 2 - diff.lengthSq() + t * t;
          if (disc < 0 || t < 0) continue;
          const near = t - Math.sqrt(disc);
          if (near < best) {
            best = near;
            target = e;
            head = y > 1.5;
          }
        }
      }
      if (target) this.wound(target, [35, 20, 28][gun] * (head ? 3 : 1), head);
      else if (hit) this.contacts.emit(hit, "shot", gun === 1 ? 0.13 : 0.44);
    }
    this.pitch = Math.min(1.35, this.pitch + (gun === 1 ? 0.027 : 0.003));
  }
  burst(p, color, size, life, smoke = false) {
    if (this.effects.length >= 40) {
      const old = this.effects.findIndex((f) => !f.smoke);
      if (old < 0) return;
      this.spritePool.push(this.effects.splice(old, 1)[0].obj);
    }
    const obj =
      this.spritePool.pop() ??
      new T.Sprite(
        new T.SpriteMaterial({
          map: this.puff,
          transparent: true,
          depthWrite: false,
        }),
      );
    obj.material.color.set(color);
    obj.material.blending = smoke ? T.NormalBlending : T.AdditiveBlending;
    obj.position.copy(p);
    obj.position.y += 0.8;
    this.effects.push({ obj, size, life, total: life, smoke });
    this.dynamic.add(obj);
  }
  grenades() {
    for (const g of [...this.projectiles]) {
      const p = g.obj.position;
      g.v.y -= 10 * step;
      const len = g.v.length() * step;
      const dir = g.v.clone().normalize();
      const hit = this.nav.contact(p, dir, len, 0.118);
      if (hit) {
        const n = new V().copy(hit.normal);
        p.copy(hit.point).addScaledVector(n, 0.002);
        const inward = g.v.dot(n);
        if (inward < -1.5) this.contacts.emit(hit, "bounce", 0.22);
        g.v
          .addScaledVector(n, -inward)
          .multiplyScalar(0.78)
          .addScaledVector(n, -inward * 0.32);
      } else p.addScaledVector(g.v, step);
      g.obj.rotation.x += 0.13;
      if (--g.life > 0) continue;
      this.dynamic.remove(g.obj);
      this.projectiles.splice(this.projectiles.indexOf(g), 1);
      this.mix.play(
        g.id === 5 ? "hiss" : "blast",
        g.id === 5 ? 0.48 : 0.8,
        g.id === 6 ? 1.6 : 1,
        p,
        "world",
        g.id === 5 ? "smoke" : "blast",
      );
      if (g.id === 5) {
        for (let i = 0; i < 11; i++)
          this.burst(
            p
              .clone()
              .add(
                new V(
                  Math.random() * 4 - 2,
                  Math.random(),
                  Math.random() * 4 - 2,
                ),
              ),
            0xafbbb5,
            8,
            510,
            true,
          );
      } else {
        this.burst(
          p,
          g.id === 4 ? 0x926645 : 0xb6bbbc,
          this.options.reducedFlash ? 2 : 5,
          19,
        );
        for (const e of [...this.enemies]) {
          const d = range(p, e.obj.position);
          if (d > 8 || !this.nav.clear(p, e.obj.position)) continue;
          if (g.id === 4) this.wound(e, Math.max(65, 320 - d * 34), false);
          else e.stun = 300;
        }
      }
    }
    for (const f of [...this.effects]) {
      f.life--;
      const age = f.total - f.life;
      f.obj.scale.setScalar(
        f.size *
          Math.min(
            1,
            0.12 + age / (f.smoke ? 50 : 10),
            f.life / (f.smoke ? 95 : 6),
          ),
      );
      if (f.smoke) f.obj.position.x += 0.001;
      f.obj.material.opacity = Math.min(0.84, f.life / (f.smoke ? 110 : 20));
      if (f.life <= 0) {
        this.dynamic.remove(f.obj);
        this.spritePool.push(f.obj);
        this.effects.splice(this.effects.indexOf(f), 1);
      }
    }
  }
  chase() {
    const r = this.run,
      p = this.player;
    for (const e of this.enemies) {
      const a = e.obj.position,
        d = range(p, a);
      e.hit = Math.max(0, e.hit - 1);
      e.stunPose = e.stun ? 1 : 0;
      if (e.stun > 0) {
        e.stun--;
        e.torso.rotation.x = 0.35;
        continue;
      }
      e.torso.rotation.x = 0;
      const blind = this.effects.some(
        (f) =>
          f.smoke &&
          f.life > 0 &&
          cover(a, p, f.obj.position, f.obj.scale.x * 0.5),
      );
      if (blind) continue;
      const visible = this.nav.clear(a, p, 0.35);
      const target = visible ? p : this.nav.steer(a, p);
      const v = new V(target.x - a.x, 0, target.z - a.z).normalize();
      a.y = 0;
      e.obj.rotation.y = Math.atan2(v.x, v.z);
      e.attack--;
      let travel = 0;
      if (d > 1.31 * e.size || !visible) {
        for (const other of this.enemies) {
          if (e === other) continue;
          const b = other.obj.position,
            dist = range(a, b);
          if (dist < 0.84 && dist > 0.001)
            v.addScaledVector(
              new V(a.x - b.x, 0, a.z - b.z),
              ((1 - dist / 0.84) * 1.65) / dist,
            );
        }
        v.clampLength(0, 1).multiplyScalar(e.speed * step);
        const x = a.x,
          z = a.z;
        this.nav.move(a, v.x, v.z);
        if (Math.hypot(a.x - x, a.z - z) < 0.002) {
          const alt = this.nav.steer(a, p);
          const n = new V(alt.x - a.x, 0, alt.z - a.z)
            .normalize()
            .multiplyScalar(step * e.speed);
          this.nav.move(a, n.x, n.z);
        }
        travel = Math.hypot(a.x - x, a.z - z);
        const before = Math.floor(e.phase / Math.PI);
        e.phase += travel * 4.8;
        if (d < 19 && Math.floor(e.phase / Math.PI) !== before)
          this.mix.step(a, true);
      } else if (e.attack <= 0) {
        r.hit([12, 9, 26][e.type]);
        this.damage = 1;
        e.attack = 69;
        this.mix.play(
          "growl",
          0.56,
          0.84 + Math.random() * 0.38,
          a,
          "threats",
          "warning",
        );
      }
      e.pace += ((travel > 0.002 ? 1 : 0) - e.pace) * 0.24;
      const walk = Math.sin(e.phase) * e.pace;
      animate(e, walk, Math.max(0, e.attack - 49) / 20);
      a.y = 0.045 * Math.abs(walk);
      e.shadow.position.y = ((room(a) ? 0.037 : 0.012) - a.y) / e.size;
      if (e.type)
        for (let i = 0; i < 2; i++) {
          const s = i ? 1 : -1;
          e.legs[i].rotation.x = s * walk * 0.56;
          e.arms[i].rotation.x =
            -0.95 + s * walk * 0.33 - Math.max(0, e.attack - 49) * 0.035;
          e.arms[i].rotation.z = s * 0.11;
        }
    }
  }
  tick() {
    const r = this.run,
      p = this.player,
      k = this.controls;
    const dx =
      Number(k.has("KeyD")) - Number(k.has("KeyA")) + (this.stickX || 0);
    const dz =
      Number(k.has("KeyS")) - Number(k.has("KeyW")) + (this.stickZ || 0);
    const move = new V(dx, 0, dz)
      .clampLength(0, 1)
      .applyAxisAngle(up, this.yaw);
    this.sprinting = r.step(
      (k.has("ShiftLeft") || k.has("ShiftRight") || this.stickZ < -0.93) &&
        !!move.lengthSq() &&
        !this.aiming,
      range(p, origin) < 4,
    );
    if (r.gun() === 0 && r.reloading()) this.reloadCue();
    this.swapTime = Math.max(0, this.swapTime - 1);
    this.throwTime = Math.max(0, this.throwTime - 1);
    for (const f of this.falls) {
      f.obj.rotation.x = -1.48 * (1 - f.life / 29) ** 2;
      if (!--f.life) {
        this.releaseRig(f.obj);
        this.dynamic.remove(f.obj);
      }
    }
    this.falls = this.falls.filter((f) => f.life);
    const oldX = p.x,
      oldZ = p.z;
    const speed = this.aiming ? 2.75 : this.sprinting ? 7.8 : 4.7;
    this.nav.move(p, move.x * speed * step, move.z * speed * step);
    this.vy -= 12 * step;
    this.jump = Math.max(0, this.jump + this.vy * step);
    if (!this.jump) this.vy = 0;
    const before = Math.floor(this.bob / Math.PI);
    this.bob += Math.hypot(p.x - oldX, p.z - oldZ) * 4.1;
    this.mix.update();
    if (!this.jump && Math.floor(this.bob / Math.PI) !== before)
      this.mix.step(p);
    this.eye.position.set(
      p.x,
      1.62 +
        this.jump +
        (this.options.reducedMotion ? 0 : 0.028) * Math.sin(this.bob),
      p.z,
    );
    this.ads += ((this.aiming ? 1 : 0) - this.ads) * 0.26;
    this.recoil *= 0.79;
    this.kick = Math.max(0, this.kick - 1);
    this.damage *= 0.957;
    this.marker = Math.max(0, this.marker - 1);
    if (this.firing) this.shoot();
    if (r.ticks() % 15 === 1) this.nav.update(p);
    this.spawn();
    this.grenades();
    this.chase();
    this.nearest = null;
    let best = 2.4;
    for (const d of this.drops) {
      const a = d.obj.position,
        dist = range(a, p);
      d.obj.visible = dist < 38;

      if (d.obj.visible) {
        d.shadow.visible = dist < 14;
        for (const m of d.markers) m.visible = this.options.markers;
        for (const m of d.high) m.visible = dist < 24 || !this.options.markers;
      }
      if (dist < best && this.nav.clear(p, a)) {
        this.nearest = d;
        best = dist;
      }
    }
    if (this.lastWave !== r.wave()) {
      this.lastWave = r.wave();
      this.notify(
        ["", "", "Wave 02  ·  Runners inbound", "Wave 03  ·  Armored brutes"][
          r.wave()
        ] || "Wave " + pad(r.wave()),
        155,
      );
    }
    if (r.ticks() >= this.noticeUntil) $("notice").textContent = "";
  }
  hud() {
    const r = this.run,
      d = this.nearest;
    $("waveText").textContent = "WAVE " + pad(r.wave());
    $("goal").textContent = r.evac()
      ? r.hold()
        ? "Extracting " + Math.ceil((300 - r.hold()) / 60) + "s"
        : "Evac · " + Math.round(range(this.player, origin)) + " m"
      : r.live() + r.pending()
        ? r.live() + r.pending() + " infected  /  Clear 5 waves"
        : "Next wave in " + Math.ceil(r.delay() / 60) + "s";
    $("kills").textContent = r.kills();
    $("timer").textContent =
      pad(Math.floor(r.ticks() / 3600)) +
      ":" +
      pad(Math.floor(r.ticks() / 60) % 60);
    $("health").textContent = $("hp").value = r.health();
    $("shield").textContent = $("armor").value = r.shield();
    $("stamina").value = r.stamina();
    $("ammo").textContent = pad(r.ammo());
    $("reserve").textContent = "/ " + (r.gun() === 2 ? "∞" : r.bag(0));
    $("gun").textContent = r.reloading()
      ? "Reloading…"
      : !r.ammo()
        ? r.gun() !== 2 && !r.bag(0)
          ? "3 · Sidearm"
          : "R · Reload"
        : guns[r.gun()];
    $("pickup").hidden = !d;
    if (d) {
      const prompt = $("pickup");
      prompt.textContent = (touch ? "Take " : "[E]  ") + items[d.id];
      const screen = d.obj.position.clone();
      screen.y += 0.44;
      screen.project(this.eye);
      const near =
        screen.z < 1 &&
        screen.z > 0 &&
        Math.abs(screen.x) < 0.86 &&
        Math.abs(screen.y) < 0.92;
      prompt.style.left = (near ? clamp(50 + screen.x * 50, 18, 82) : 50) + "%";
      prompt.style.top = (near ? clamp(50 - screen.y * 50, 30, 68) : 65) + "%";
    }
    $("blood").style.opacity = this.damage;
    $("hit").style.opacity = this.marker / 9;
    for (let i = 1; i <= 6; i++) {
      const b = $("supply" + i);
      b.querySelector("b").textContent =
        i === 3 && r.boost() ? Math.ceil(r.boost() / 60) + "s" : r.bag(i);
      b.style.opacity = r.bag(i) || (i === 3 && r.boost()) ? 1 : 0.5;
    }
    const c = $("radar").getContext("2d"),
      p = this.player;
    c.fillStyle = "#0b1617";
    c.fillRect(0, 0, 240, 240);
    c.fillStyle = "#344242";
    for (const b of this.nav.obstacles) {
      if (b.bottom > 1.8) continue;
      c.fillRect(
        120 + (b.x0 - p.x) * 4,
        120 + (b.z0 - p.z) * 4,
        Math.max(2, (b.x1 - b.x0) * 4),
        Math.max(2, (b.z1 - b.z0) * 4),
      );
    }
    c.strokeStyle = "#ffffff33";
    c.beginPath();
    c.arc(120, 120, 64, 0, Math.PI * 2);
    c.stroke();
    c.font = "bold 19px sans-serif";
    c.fillStyle = "#e6e9dd";
    c.fillText("N", 114, 22);
    const dot = (a, color, size) => {
      c.fillStyle = color;
      c.beginPath();
      c.arc(120 + (a.x - p.x) * 4, 120 + (a.z - p.z) * 4, size, 0, Math.PI * 2);
      c.fill();
    };
    for (const d of this.drops)
      if (d.obj.visible) dot(d.obj.position, "#fff7dd", 3);
    for (const e of this.enemies) {
      const a = e.obj.position;
      const k = Math.min(1, 27 / Math.max(0.01, range(a, p)));
      dot(
        { x: p.x + (a.x - p.x) * k, z: p.z + (a.z - p.z) * k },
        e.stun ? "#76ccff" : "#ff6236",
        k < 1 ? 4 : 6,
      );
    }
    if (r.evac())
      dot(
        p
          .clone()
          .multiplyScalar(Math.max(0, 1 - 25 / Math.max(0.01, p.length()))),
        "#6cffca",
        10,
      );
    c.save();
    c.translate(120, 120);
    c.rotate(-this.yaw);
    c.fillStyle = "#ffb34c";
    c.beginPath();
    c.moveTo(0, -15);
    c.lineTo(10, 10);
    c.lineTo(0, 6);
    c.lineTo(-10, 10);
    c.fill();
    c.restore();
  }
  draw() {
    const p = this.player,
      r = this.run,
      gun = r.gun();
    for (const m of this.sectors)
      m.visible =
        !this.lite ||
        m.geometry.boundingSphere.center.distanceTo(p) -
          m.geometry.boundingSphere.radius <
          50;
    this.foliage.visible = !this.lite;
    this.eye.rotation.set(
      this.pitch + this.recoil * (this.options.reducedMotion ? 0 : 0.018),
      this.yaw,
      0,
      "YXZ",
    );
    this.eye.fov = 74 - this.ads * 26 + this.sprinting * 4;
    this.eye.updateProjectionMatrix();
    const night = this.options.cycle
      ? (1 - Math.cos(r.ticks() * 0.00055)) * 0.5
      : 0;
    const shade = shelter(p);
    this.sun.position.set(p.x - 34, 38 - night * 18, p.z - 52);
    this.sun.target.position.copy(p);
    this.sun.intensity = 1.75 - 1.37 * night;
    this.skyLight.intensity = (this.lite ? 2.25 : 1.62) - 1.06 * night;
    const [key, fill] = this.hands.children;
    key.intensity = this.sun.intensity * (1 - 0.88 * shade);
    key.position.copy(this.sun.position).sub(p).applyAxisAngle(up, -this.yaw);
    fill.intensity = this.skyLight.intensity * (1 - 0.4 * shade);
    fill.color.copy(this.skyLight.color);
    this.hands.environmentIntensity = 1 - 0.72 * shade - 0.23 * night;
    this.dome.position.copy(this.eye.position);
    this.dome.material.uniforms.day.value = 0.69 - 0.55 * night;
    this.dome.material.uniforms.mist.value.copy(this.scene.fog.color);
    this.scene.fog.color.set(0xb1bab9).lerp(new T.Color(0x5b6574), night);
    this.beacon.visible = !!r.evac();
    this.guns.forEach((g, i) => (g.visible = i === gun));
    const g = this.guns[gun];
    const loading = r.reloading()
      ? Math.sin((Math.PI * r.reloading()) / [87, 114, 65][gun])
      : 0;
    const sway = 1 - this.ads;
    this.arPose(gun === 0 ? r.reloading() : 0, gun === 0 ? this.recoil : 0);
    const lower = Math.max(
      Math.sin((this.throwTime * Math.PI) / 24),
      Math.sin((this.swapTime * Math.PI) / 15),
      this.sprinting ? 0.48 : 0,
      1 - this.nav.trace(this.eye.position, this.forward(), 0.8) / 0.8,
    );
    const aim = gun === 2 ? 0.064 : 0.084;
    g.position.set(
      (Math.min(0.166, this.eye.aspect * 0.112) +
        0.009 * Math.sin(this.bob * 0.5)) *
        sway,
      -aim - (0.129 + 0.009 * Math.cos(this.bob)) * sway - loading * 0.13,
      -(gun === 2 ? 0.34 : 0.225) + this.recoil * 0.038,
    );
    g.rotation.set(
      0.049 * sway + this.recoil * 0.06 + loading * 0.36,
      0.105 * sway,
      -loading * 0.97,
    );
    this.flash.position
      .copy(g.position)
      .add(new V(-0.067 * sway, 0.04, -[0.57, 0.65, 0.28][gun]));
    g.rotation.x -= lower * 0.49;
    g.position.y -= lower * 0.106;
    if (!gun) this.muzzle.getWorldPosition(this.flash.position);
    this.flash.intensity =
      this.kick * (this.options.reducedFlash ? 0.04 : 0.36);
    this.flare.position.copy(this.flash.position);
    this.flare.visible = !this.options.reducedFlash && this.kick > 0;
    this.flare.scale.setScalar(0.09 * this.kick);
    this.contacts.update(r.ticks());
    const gl = this.renderer;
    gl.info.reset();
    gl.clear();
    gl.render(this.scene, this.eye);
    gl.clearDepth();
    gl.render(this.hands, this.fp);
    this.canvas.dataset.ticks = r.ticks();
    this.hud();
  }
  frame(now) {
    if (!this.active) return;
    const dt = Math.max(0, now - this.last);
    this.last = now;
    if (this.options.quality === "Auto" && !this.software) {
      const old = this.resolution.level;
      this.resolution.observe(Math.min(dt, 250), true);
      if (old !== this.resolution.level) this.resize();
    }
    this.elapsed += Math.min(0.2, dt / 1000);
    while (this.elapsed >= step) {
      this.elapsed -= step;
      this.tick();
      if (!this.run.health() || this.run.hold() >= 300) {
        this.hud();
        this.finish(!!this.run.health());
        return;
      }
    }
    this.draw();
    this.request = requestAnimationFrame((t) => this.frame(t));
  }
}
