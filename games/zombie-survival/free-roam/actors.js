import * as T from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { clone } from "three/addons/utils/SkeletonUtils.js";

export function actors(scene, world, ground, notice) {
  const loader = new GLTFLoader(),
    cache = new Map(),
    active = new Set();
  const enemies = world.objects.filter((o) =>
    ["boss", "infected"].includes(o.role),
  );
  for (const o of enemies) {
    o.spawn = [o.x, o.z];
    o.max = o.role === "boss" ? 18 : 3;
    o.hp = o.max;
  }
  const distance = (o, p) => Math.hypot(o.x - p.x, o.z - p.z);
  const animated = (o) => o.role === "npc" || o.role === "wildlife" || o.max;
  function animate(o, name) {
    if (!o.mixer || o.motion === name) return;
    const clip = o.clips.find((c) => c.name.toLowerCase().endsWith(name));
    if (!clip) return;
    const action = o.mixer.clipAction(clip);
    o.action?.fadeOut(0.18);
    action.reset().fadeIn(0.18).play();
    o.action = action;
    o.motion = name;
  }
  // A4's main slab is three metres above its downhill service cabin.
  // Extend the slab into the coarse terrain without burying the cabin.
  const foundation = new T.BoxGeometry(8.45, 4, 6.65);
  const concrete = new T.MeshStandardMaterial({ color: 0x736d62, roughness: 1 });
  async function show(o) {
    active.add(o);
    let asset = cache.get(o.file);
    if (!asset) {
      asset = { refs: 0, promise: loader.loadAsync(o.file) };
      cache.set(o.file, asset);
    }
    asset.refs++;
    const token = (o.token = {});
    try {
      const gltf = await asset.promise;
      if (o.token !== token) return;
      const model = clone(gltf.scene);
      const box = new T.Box3().setFromObject(model),
        c = box.getCenter(new T.Vector3());
      model.position.sub(new T.Vector3(c.x, box.min.y, c.z));
      if (o.name === "A4" && model.getObjectByName("A4_Main_Post")) {
        const base = new T.Mesh(foundation, concrete);
        base.position.set(0, -2.65, 0);
        model.add(base);
      }
      model.traverse((n) => {
        if (n.isMesh) {
          n.castShadow = true;
          n.receiveShadow = true;
        }
      });
      o.root = new T.Group();
      o.root.add(model);
      o.root.rotation.y = o.angle;
      o.root.position.set(
        o.x,
        o.name === "RiverTrout"
          ? 151.4
          : o.name === "RiverEel_L4"
            ? -0.4
            : ground.height(o.x, o.z),
        -o.z,
      );
      scene.add(o.root);
      o.root.updateMatrixWorld(true);
      if (animated(o)) {
        o.mixer = new T.AnimationMixer(model);
        o.clips = gltf.animations;
        animate(o, "idle");
      } else o.box = new T.Box3().setFromObject(o.root);
    } catch (err) {
      console.error(o.file, err);
      notice("Failed to load " + o.file);
    }
  }
  function hide(o) {
    active.delete(o);
    o.token = null;
    if (o.root) scene.remove(o.root);
    o.root = o.box = o.action = o.mixer = o.motion = null;
    const asset = cache.get(o.file);
    if (--asset.refs === 0) {
      cache.delete(o.file);
      asset.promise
        .then((g) =>
          g.scene.traverse((n) => {
            if (!n.isMesh) return;
            n.geometry.dispose();
            for (const m of [].concat(n.material)) {
              for (const v of Object.values(m)) if (v?.isTexture) v.dispose();
              m.dispose();
            }
          }),
        )
        .catch(() => {});
    }
  }
  const ray = new T.Raycaster();
  function wall(origin, direction, limit) {
    ray.set(origin, direction);
    ray.far = limit;
    const point = new T.Vector3();
    for (const o of active)
      if (
        o.box &&
        ray.ray.intersectBox(o.box, point) &&
        (o.box.containsPoint(origin) || origin.distanceTo(point) < limit) &&
        ray.intersectObject(o.root).length
      )
        return true;
    return false;
  }
  function blocked(x, z, dx, dz) {
    if (ground.blocked(x + dx, z + dz)) return true;
    const dir = new T.Vector3(dx, 0, -dz);
    return wall(
      new T.Vector3(x, ground.height(x, z) + 1, -z),
      dir.clone().normalize(),
      dir.length() + 0.4,
    );
  }
  return {
    enemies,
    blocked,
    reset() {
      for (const o of enemies) {
        if (active.has(o)) hide(o);
        [o.x, o.z] = o.spawn;
        o.hp = o.max;
        o.wait = 0;
      }
    },
    supply(p, rg) {
      for (const o of active)
        if (o.role === "npc" && o.root && distance(o, p) < 4) {
          const name = o.name.split("_").slice(1, -1).join(" ");
          const ammo = rg.take(0),
            kit = rg.take(1);
          notice(
            name + (ammo || kit ? " · Supplies received" : " · Supplies full"),
          );
          return;
        }
      notice("Move within 4 m of a survivor");
    },
    ready: () => Promise.allSettled([...active].map((o) => o.loading)),
    update(p) {
      for (const o of world.objects) {
        const d = distance(o, p),
          radius = animated(o) ? 85 : 175;
        if (active.has(o)) {
          if (d > radius + 15 || o.hp === 0) hide(o);
        } else if (d < radius && o.hp !== 0) o.loading = show(o);
      }
    },
    frame(dt) {
      for (const o of active) o.mixer?.update(dt);
    },
    shoot(camera, rg) {
      ray.setFromCamera(new T.Vector2(), camera);
      ray.far = 100;
      let target,
        nearest = Infinity;
      for (const o of active)
        if (o.root && o.hp !== 0) {
          const hit = ray.intersectObject(o.root)[0];
          if (hit && hit.distance < nearest) {
            nearest = hit.distance;
            target = o;
          }
        }
      if (target?.hp) {
        target.hp -= 1;
        if (!target.hp) {
          rg.kill();
          hide(target);
          rg.take(0);
          notice("Eliminated · " + target.name);
        } else notice(target.name + "　" + target.hp + " / " + target.max);
      }
    },
    tick(p, rg, peace, sound) {
      for (const o of active) {
        if (!o.root || !animated(o)) continue;
        const d = distance(o, p);
        if (!o.hp || peace || d > 32) {
          animate(o, "idle");
          continue;
        }
        const dx = (p.x - o.x) / (d || 1),
          dz = (p.z - o.z) / (d || 1);
        o.root.rotation.y = Math.atan2(-dx, dz);
        if (d > 1.9) {
          const step = (o.name === "INF02" ? 3.8 : 1.65) / 60;
          if (!blocked(o.x, o.z, dx * step, dz * step)) {
            o.x += dx * step;
            o.z += dz * step;
            o.root.position.set(o.x, ground.height(o.x, o.z), -o.z);
            animate(o, "walk");
          } else animate(o, "idle");
        } else if (
          !wall(
            o.root.position.clone().add(new T.Vector3(0, 1, 0)),
            new T.Vector3(dx, 0, -dz),
            d,
          )
        ) {
          animate(o, "attack");
          if (!(o.wait > 0)) {
            rg.hit(o.role === "boss" ? 24 : 9);
            sound("growl");
            o.wait = 65;
          }
          o.wait--;
        }
      }
    },
  };
}
