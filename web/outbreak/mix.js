import { room, floor } from "./route.mjs";
import { asset } from "./resources.js";
const names = [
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
export class Mix {
  constructor(game) {
    this.game = game;
    this.ctx = game.audio;
    this.voices = new Set();
    this.takes = {};
    this.buses = {};
    this.loops = [];
    if (!this.ctx) return;
    const c = this.ctx;
    this.limit = c.createDynamicsCompressor();
    this.limit.connect(c.destination);
    for (const name of ["weapons", "threats", "world", "interface"]) {
      const gain = c.createGain();
      gain.connect(this.limit);
      this.buses[name] = gain;
    }
    this.echo = c.createDelay();
    this.echo.delayTime.value = 0.075;
    this.tail = c.createGain();
    this.echo.connect(this.tail).connect(this.buses.weapons);
  }
  async load() {
    if (!this.ctx) return;
    await Promise.all(
      names.map(async (n) => {
        const r = await fetch(asset("assets/" + n + ".ogg"));
        if (!r.ok) throw Error("Missing effect " + n);
        this.game.sounds[n] = await this.ctx.decodeAudioData(
          await r.arrayBuffer(),
        );
      }),
    );
  }
  stop(tag) {
    for (const v of this.voices)
      if (!tag || tag === v.tag) {
        v.source.stop();
        this.voices.delete(v);
      }
    if (!tag) this.loops = [];
  }
  update() {
    const { player: p, eye, options: o, yaw, run } = this.game,
      c = this.ctx;
    if (!c) return;
    const now = c.currentTime;
    for (const [k, b] of Object.entries(this.buses))
      b.gain.setTargetAtTime(o.audio ? o[k] / 100 : 0, now, 0.025);
    this.limit.threshold.value = o.compress ? -30 : -10;
    c.listener.setPosition(p.x, eye.position.y, p.z);
    c.listener.setOrientation(-Math.sin(yaw), 0, -Math.cos(yaw), 0, 1, 0);
    const inside = Math.min(
      1,
      Math.max(0, 6 - Math.abs(p.z - 41)),
      Math.max(0, 7 - Math.abs(p.x + 41)),
    );
    this.tail.gain.setTargetAtTime(0.06 + 0.27 * inside, now, 0.08);
    if (o.audio && !this.loops.length) {
      this.loops = ["wind", "room"].map((n) =>
        this.play(n, 0, 1, null, "world", "loop"),
      );
    }
    this.loops.forEach((g, i) =>
      g?.gain.setTargetAtTime(
        (i ? inside : 1 - inside) * (run.ticks() < this.duck ? 0.045 : 0.14),
        now,
        0.18,
      ),
    );
  }
  step(p, enemy = false) {
    let name = floor(p);
    if (name === "wet") name = "asphalt";
    this.takes[name] =
      ((this.takes[name] ?? 0) + 1 + Math.floor(Math.random() * 3)) % 4;
    this.play(
      name,
      enemy ? 0.34 : 0.25,
      enemy ? 0.89 : 1,
      enemy ? p : null,
      enemy ? "threats" : "world",
      "step",
      this.takes[name] / 4,
      0.25,
    );
  }
  play(
    name,
    volume = 1,
    rate = 1,
    p = null,
    bus = "weapons",
    tag = "",
    offset = 0,
    length = 1,
  ) {
    const g = this.game,
      c = this.ctx,
      b = g.sounds[name];
    if (bus === "threats" && tag !== "step") {
      this.duck = g.run.ticks() + 32;
      if (g.options.captions) {
        const x =
          (p.x - g.player.x) * Math.cos(g.yaw) -
          (p.z - g.player.z) * Math.sin(g.yaw);
        g.notify(
          "Infected · " +
            (Math.abs(x) < 0.7 ? "nearby" : x < 0 ? "left" : "right"),
          52,
        );
      }
    }
    if (!b || !g.options.audio) return;
    if (this.voices.size >= 24 && ["step", "impact"].includes(tag)) return;
    if (this.voices.size >= 32) {
      const old = [...this.voices].find(
        (v) => !["loop", "warning", "smoke"].includes(v.tag),
      );
      if (!old) return;
      old.source.stop();
      this.voices.delete(old);
    }
    const source = c.createBufferSource(),
      gain = c.createGain();
    source.buffer = b;
    source.playbackRate.value = rate;
    gain.gain.value = volume;
    source.connect(gain);
    let out = gain;
    if (p) {
      const pan = c.createPanner();
      pan.panningModel = "HRTF";
      pan.refDistance = 3;
      pan.rolloffFactor = 0.86;
      pan.setPosition(p.x, p.y || 1, p.z);
      out.connect(pan);
      out = pan;
      if (!g.nav.clear(g.player, p)) {
        const low = c.createBiquadFilter();
        low.frequency.value = 840;
        out.connect(low);
        out = low;
        gain.gain.value *= 0.45;
      }
    }
    out.connect(this.buses[bus]);
    if (name === "shot") out.connect(this.echo);
    const voice = { source, tag };
    this.voices.add(voice);
    source.onended = () => {
      this.voices.delete(voice);
      out.disconnect();
      source.disconnect();
    };
    if (tag === "loop") {
      source.loop = true;
      source.start();
    } else
      source.start(
        0,
        b.duration * offset,
        Math.min(length, 1 - offset) * b.duration,
      );
    return gain;
  }
}
