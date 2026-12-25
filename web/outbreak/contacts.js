import * as T from "three";
import { room } from "./route.mjs";
const axis = new T.Vector3(0, 0, 1);
export class Contacts {
  constructor(game) {
    this.game = game;
    const disk = new T.CircleGeometry(0.053, 9);
    this.slots = Array.from({ length: 32 }, () => {
      const mark = new T.Mesh(
        disk,
        new T.MeshBasicMaterial({ transparent: true, depthWrite: false }),
      );
      const puff = new T.Sprite(
        new T.SpriteMaterial({
          map: game.puff,
          transparent: true,
          depthWrite: false,
        }),
      );
      game.scene.add(mark, puff);
      return { mark, puff };
    });
    this.reset();
  }
  reset() {
    this.index = 0;
    for (const s of this.slots) {
      s.mark.visible = s.puff.visible = false;
      s.event = null;
    }
  }
  emit(hit, action, intensity) {
    const { point, normal, surface } = hit;
    const g = this.game,
      metal = surface === "metal",
      wet = surface === "wet";
    const event = {
      action,
      actor: "player",
      position: point,
      normal,
      surface,
      intensity,
      tick: g.run.ticks(),
      room: room(point),
    };
    g.mix.play(
      metal ? "ring" : wet ? "asphalt" : "grit",
      intensity,
      action === "bounce" ? 0.68 : 1,
      point,
      "world",
      "impact",
      0,
      wet ? 0.25 : 1,
    );
    if (action === "bounce") return;
    const s = this.slots[this.index++ % this.slots.length];
    s.event = event;
    s.mark.visible = s.puff.visible = true;
    s.mark.position.copy(point).addScaledVector(normal, 0.008);
    s.mark.quaternion.setFromUnitVectors(axis, normal);
    s.mark.material.color.set(metal ? 0xa9ada3 : 0x312e29);
    s.mark.material.opacity = 0.88;
    s.puff.position.copy(s.mark.position);
    s.puff.material.color.set(
      metal
        ? 0xf4c270
        : wet
          ? 0xabc6cc
          : surface === "concrete"
            ? 0xbfb9a7
            : 0x6a5a48,
    );
  }
  update(tick) {
    for (const s of this.slots) {
      if (!s.event) continue;
      const age = tick - s.event.tick;
      s.mark.material.opacity = Math.min(0.88, (420 - age) / 60);
      s.puff.visible = age < 13;
      if (s.puff.visible) {
        s.puff.position
          .copy(s.mark.position)
          .addScaledVector(s.event.normal, age * 0.014);
        s.puff.material.opacity = 0.54 * (1 - age / 13);
        s.puff.scale.setScalar(0.1 + 0.031 * age);
      }
      if (age >= 420) {
        s.mark.visible = false;
        s.event = null;
      }
    }
  }
}
