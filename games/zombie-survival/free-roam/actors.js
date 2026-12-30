import * as T from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { clone } from "three/addons/utils/SkeletonUtils.js";

/**
 * Streaming actor, building, vehicle, prop, and wildlife manager with:
 * - COL_/UCX_ helper mesh hiding (fixes 9 buildings including I1 clinic!)
 * - Exact A4 elevated-post foundation under A4_Main_Post (preserving downhill cabin)
 * - Automatic foundation plinth skirts on sloped buildings & homes (zero floating corners)
 * - Slope-aligned vehicles matching terrain normal
 * - Proper L2 Ferry Market (0.35m), L-district boats (0.05m), and INF05 wader heights
 * - Ground contact shadow discs, hit flash, death collapse, NPC proximity cues, & D3 spillway streaming
 */
export function actors(scene, world, ground, notice, renderer) {
  const loader = new GLTFLoader();
  const cache = new Map();
  const active = new Set();
  const maxAniso = Math.min(renderer?.capabilities?.getMaxAnisotropy?.() || 8, 16);

  const allObjects = [
    ...world.objects,
    ...(world.extra_assets || []),
  ];
  const enemies = allObjects.filter((o) => ["boss", "infected"].includes(o.role));
  for (const o of enemies) {
    o.spawn = [o.x, o.z];
    o.max = o.role === "boss" ? 18 : 3;
    o.hp = o.max;
  }

  const distance = (o, p) => Math.hypot(o.x - p.x, o.z - p.z);
  const animated = (o) => o.role === "npc" || o.role === "wildlife" || !!o.max;

  const plinthMat = new T.MeshStandardMaterial({
    map: ground.groundTextures?.concrete?.color || null,
    normalMap: ground.groundTextures?.concrete?.normal || null,
    color: 0x767268,
    roughness: 0.94,
  });

  // Soft radial contact shadow disc under animated characters for crisp grounding
  const discCanvas = document.createElement("canvas");
  discCanvas.width = discCanvas.height = 64;
  const dctx = discCanvas.getContext("2d");
  const grad = dctx.createRadialGradient(32, 32, 4, 32, 32, 30);
  grad.addColorStop(0, "rgba(0,0,0,0.46)");
  grad.addColorStop(1, "rgba(0,0,0,0)");
  dctx.fillStyle = grad;
  dctx.fillRect(0, 0, 64, 64);
  const discTex = new T.CanvasTexture(discCanvas);
  const discGeo = new T.PlaneGeometry(1.35, 1.35).rotateX(-Math.PI / 2);
  const discMat = new T.MeshBasicMaterial({
    map: discTex,
    transparent: true,
    depthWrite: false,
  });

  // Subtle amber ring cue around NPCs when player approaches
  const npcRingGeo = new T.RingGeometry(0.62, 0.72, 24).rotateX(-Math.PI / 2);
  const npcRingMat = new T.MeshBasicMaterial({
    color: 0xe6be73,
    transparent: true,
    opacity: 0.72,
    depthWrite: false,
  });

  function animate(o, name, immediate = false) {
    if (!o.mixer || o.motion === name) return;
    const clip = o.clips.find((c) => c.name.toLowerCase().endsWith(name));
    if (!clip) return;
    const action = o.mixer.clipAction(clip);
    if (immediate || !o.action) {
      o.action?.stop();
      action.reset().setEffectiveWeight(1).play();
    } else {
      o.action.fadeOut(0.18);
      action.reset().fadeIn(0.18).play();
    }
    o.action = action;
    o.motion = name;
  }

  function objectElevation(o) {
    if (o.name === "L2") return 0.35;
    if (o.name === "RiverTrout") return (ground.field?.lake?.z ?? 152.0) - 0.6;
    if (o.name === "RiverEel_L4") return -0.35;
    if (o.file?.includes("pontoon_mooring") || o.file?.includes("rowable_skiff")) return 0.05;
    const h = ground.height(o.x, o.z);
    if (o.role === "infected" && o.name === "INF05") {
      if (o.z > 4400 && ground.field?.lakeDist?.(o.x, o.z) < 1.05) {
        return Math.max(h, (ground.field?.lake?.z ?? 152.0) - 0.35);
      }
      if (o.x > 6020 && o.z < 2050) return Math.max(h, -0.35);
    }
    if (o.name?.startsWith("BOSS_B02")) return 0.35;
    return h;
  }

  function applyAnisotropyAndHideHelpers(model) {
    let hidden = 0;
    model.traverse((n) => {
      if (!n.isMesh) return;
      if (n.name.startsWith("COL_") || n.name.startsWith("UCX_")) {
        n.visible = false;
        n.castShadow = false;
        n.receiveShadow = false;
        hidden++;
        return;
      }
      const mats = [].concat(n.material);
      const isGlassOnly = mats.length > 0 && mats.every((m) => m.name?.includes("Glass"));
      n.castShadow = !isGlassOnly;
      n.receiveShadow = true;
      for (const m of mats) {
        for (const k of ["map", "normalMap", "roughnessMap", "metalnessMap", "emissiveMap"]) {
          if (m[k]) m[k].anisotropy = Math.min(8, maxAniso);
        }
        // Prevent double-sided blended car glass from depth-sorting/occluding interior or appearing hollow
        if (m.name?.includes("Glass") && m.transparent) {
          m.depthWrite = false;
          m.side = T.FrontSide;
          if ("roughness" in m) m.roughness = 0.12;
          if ("metalness" in m) m.metalness = 0.15;
          if ("envMapIntensity" in m) m.envMapIntensity = 1.65;
          if (m.opacity < 0.42) m.opacity = 0.42;
        }
      }
    });
    return hidden;
  }

  const _tmpBox = new T.Box3();
  const _tmpVec = new T.Vector3();
  function computeVisibleBox(obj) {
    const box = new T.Box3();
    obj.updateMatrixWorld(true);
    obj.traverse((n) => {
      if (!n.isMesh || !n.visible || !n.geometry) return;
      if (n.isSkinnedMesh && n.skeleton && n.geometry.attributes.position) {
        // Compute true bone-deformed world bounds (avoids double-counting glTF armature node offsets!)
        n.skeleton.update();
        const posAttr = n.geometry.attributes.position;
        const count = posAttr.count;
        const stride = count > 12000 ? 4 : count > 4000 ? 2 : 1;
        for (let i = 0; i < count; i += stride) {
          n.getVertexPosition(i, _tmpVec);
          _tmpVec.applyMatrix4(n.matrixWorld);
          box.expandByPoint(_tmpVec);
        }
      } else {
        n.geometry.computeBoundingBox();
        if (n.geometry.boundingBox) {
          _tmpBox.copy(n.geometry.boundingBox).applyMatrix4(n.matrixWorld);
          box.union(_tmpBox);
        }
      }
    });
    if (box.isEmpty()) box.setFromObject(obj);
    return box;
  }

  const dying = [];
  let currentWetness = 0;
  let currentStreamRadius = 215;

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
      applyAnisotropyAndHideHelpers(model);

      // Start idle animation immediately (full weight, zero A-pose fade-in) BEFORE measuring skinned bounds
      if (animated(o)) {
        o.mixer = new T.AnimationMixer(model);
        o.clips = gltf.animations;
        animate(o, "idle", true);
        o.mixer.update(0.016);
      }
      model.updateMatrixWorld(true);

      const box = computeVisibleBox(model);
      const center = box.getCenter(new T.Vector3());
      model.position.sub(new T.Vector3(center.x, box.min.y, center.z));
      model.updateMatrixWorld(true);

      const root = new T.Group();
      root.name = o.name;
      root.add(model);
      root.rotation.y = o.angle || 0;

      const baseY = objectElevation(o);
      root.position.set(o.x, baseY, -o.z);

      // Special case: A4 elevated listening post above its downhill service cabin
      if (o.name === "A4") {
        // prim[0] of A4_Main_Post is the concrete slab at GLB local [-4.3..4.3, -0.7..0, -3.4..3.4];
        // full A4_Main_Post bounds include downhill stairs (-3.24), which previously left a gap under the cabin!
        const shift = model.position;
        const slabBotY = -0.7 + shift.y;
        const pierH = Math.max(2.0, slabBotY + 0.8);
        const pier = new T.Mesh(
          new T.BoxGeometry(8.3, pierH, 6.5),
          plinthMat,
        );
        pier.position.set(shift.x, slabBotY - pierH * 0.5 + 0.08, shift.z);
        pier.castShadow = true;
        pier.receiveShadow = true;
        root.add(pier);
      } else if (o.role === "anchors" || o.role === "homes" || o.role === "extra_structures") {
        // Automatic concrete/stone foundation plinth skirt on sloped terrain (prevents floating corners!)
        const localSize = box.getSize(new T.Vector3());
        const rx = Math.max(1.5, localSize.x * 0.45);
        const rz = Math.max(1.5, localSize.z * 0.45);
        const c = Math.cos(o.angle || 0);
        const s = Math.sin(o.angle || 0);
        let minCornerY = baseY;
        for (const [lx, lz] of [[-rx, -rz], [rx, -rz], [-rx, rz], [rx, rz]]) {
          const wx = o.x + lx * c + lz * s;
          const wz = o.z - lx * s + lz * c;
          const gy = ground.height(wx, wz);
          if (gy < minCornerY) minCornerY = gy;
        }
        const drop = baseY - minCornerY;
        if (drop > 0.16 && o.name !== "L2" && o.name !== "L3") {
          const skirtH = Math.min(5.0, drop + 0.45);
          const skirt = new T.Mesh(
            new T.BoxGeometry(localSize.x * 0.92, skirtH, localSize.z * 0.92),
            plinthMat,
          );
          skirt.position.set(0, -skirtH * 0.5 + 0.08, 0);
          skirt.castShadow = true;
          skirt.receiveShadow = true;
          root.add(skirt);
        }
      } else if (
        o.role === "vehicles" &&
        !o.file?.includes("pontoon") &&
        !o.file?.includes("skiff") &&
        !o.file?.includes("crossing_signals")
      ) {
        // Gently align vehicles to local terrain slope so all 4 wheels ground cleanly
        const n = ground.normalAt(o.x, o.z, 1.5);
        const up = new T.Vector3(0, 1, 0);
        const normal = new T.Vector3(n[0], n[1], n[2]).normalize();
        const tiltQ = new T.Quaternion().setFromUnitVectors(up, normal);
        const yawQ = new T.Quaternion().setFromAxisAngle(up, o.angle || 0);
        root.quaternion.multiplyQuaternions(tiltQ, yawQ);
        root.position.y = baseY - 0.04;
      }

      if (animated(o)) {
        const disc = new T.Mesh(discGeo, discMat);
        disc.position.set(0, 0.03, 0);
        root.add(disc);
        if (o.role === "npc") {
          const ring = new T.Mesh(npcRingGeo, npcRingMat);
          ring.position.set(0, 0.05, 0);
          ring.visible = false;
          root.add(ring);
          o.ring = ring;
        }
      } else {
        o.box = computeVisibleBox(root);
      }

      // Store visible meshes for hit flash / collision
      o.meshes = [];
      model.traverse((n) => {
        if (n.isMesh && n.visible) o.meshes.push(n);
      });

      o.root = root;
      o.flash = 0;
      scene.add(root);
      root.updateMatrixWorld(true);
    } catch (err) {
      console.error(o.file, err);
      notice("Failed to load " + o.file);
    }
  }

  function hide(o) {
    active.delete(o);
    o.token = null;
    if (o.root) scene.remove(o.root);
    o.root = o.box = o.action = o.mixer = o.motion = o.ring = o.meshes = null;
    const asset = cache.get(o.file);
    if (asset && --asset.refs === 0) {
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
    for (const o of active) {
      if (
        o.box &&
        o.meshes &&
        ray.ray.intersectBox(o.box, point) &&
        (o.box.containsPoint(origin) || origin.distanceTo(point) < limit)
      ) {
        if (ray.intersectObjects(o.meshes, false).length) return true;
      }
    }
    return false;
  }

  function blocked(x, z, dx, dz) {
    if (ground.blocked(x + dx, z + dz)) return true;
    const dir = new T.Vector3(dx, 0, -dz);
    return wall(
      new T.Vector3(x, ground.height(x, z) + 1.0, -z),
      dir.clone().normalize(),
      dir.length() + 0.4,
    );
  }

  return {
    enemies,
    blocked,
    objectElevation,
    setStreamRadius(r) {
      currentStreamRadius = r;
    },
    setWetness(w) {
      currentWetness = w;
    },
    reset() {
      for (const o of enemies) {
        if (active.has(o)) hide(o);
        [o.x, o.z] = o.spawn;
        o.hp = o.max;
        o.wait = 0;
      }
      while (dying.length) {
        const d = dying.pop();
        scene.remove(d.mesh);
      }
    },
    supply(p, rg) {
      for (const o of active) {
        if (o.role === "npc" && o.root && distance(o, p) < 4.5) {
          const name = o.name.split("_").slice(1, -1).join(" ");
          const ammo = rg.take(0);
          const kit = rg.take(1);
          notice(name + (ammo || kit ? " · Supplies received" : " · Supplies full"));
          return;
        }
      }
      notice("Move within 4.5 m of a survivor");
    },
    ready: () => Promise.allSettled([...active].map((o) => o.loading)),
    update(p) {
      for (const o of allObjects) {
        const d = distance(o, p);
        const radius = o.role === "civil" ? 650 : animated(o) ? 95 : currentStreamRadius;
        if (active.has(o)) {
          if (d > radius + 20 || o.hp === 0) hide(o);
        } else if (d < radius && o.hp !== 0) {
          o.loading = show(o);
        }
      }
    },
    frame(dt, p) {
      for (const o of active) {
        o.mixer?.update(dt);
        if (o.ring && p) {
          const d = distance(o, p);
          o.ring.visible = d < 9;
          if (o.ring.visible) {
            o.ring.material.opacity = 0.35 + 0.35 * Math.sin(performance.now() * 0.005);
          }
        }
        if (o.flash > 0) {
          o.flash = Math.max(0, o.flash - dt * 5.0);
          for (const m of o.meshes || []) {
            for (const mat of [].concat(m.material)) {
              if (mat.emissive) {
                mat.emissive.setRGB(o.flash * 0.9, o.flash * 0.12, o.flash * 0.08);
              }
            }
          }
        }
      }
      // Simple collapse/death fall animation for eliminated infected
      for (let i = dying.length - 1; i >= 0; i--) {
        const d = dying[i];
        d.t += dt;
        if (d.t < 0.7) {
          d.mesh.rotation.x = Math.min(Math.PI * 0.48, d.t * 2.4);
          d.mesh.position.y -= dt * 0.45;
        } else if (d.t > 2.8) {
          scene.remove(d.mesh);
          dying.splice(i, 1);
        }
      }
    },
    shoot(camera, rg) {
      ray.setFromCamera(new T.Vector2(), camera);
      ray.far = 110;
      let target = null;
      let hitPoint = null;
      let nearest = Infinity;
      for (const o of active) {
        if (o.root && o.meshes && o.hp !== 0) {
          const hit = ray.intersectObjects(o.meshes, false)[0];
          if (hit && hit.distance < nearest) {
            nearest = hit.distance;
            target = o;
            hitPoint = hit.point.clone();
          }
        }
      }
      if (target?.hp) {
        target.hp -= 1;
        target.flash = 1.0;
        if (!target.hp) {
          if (target.root) {
            const corpse = target.root.clone();
            scene.add(corpse);
            dying.push({ mesh: corpse, t: 0 });
          }
          rg.kill();
          hide(target);
          rg.take(0);
          notice("Eliminated · " + target.name);
        } else {
          notice(target.name + "　" + target.hp + " / " + target.max);
        }
        return { hitPoint, isEnemy: true };
      }
      return { hitPoint, isEnemy: false };
    },
    tick(p, rg, peace, sound) {
      for (const o of active) {
        if (!o.root || !animated(o)) continue;
        const d = distance(o, p);
        if (!o.hp || peace || d > 36) {
          animate(o, "idle");
          continue;
        }
        const dx = (p.x - o.x) / (d || 1);
        const dz = (p.z - o.z) / (d || 1);
        o.root.rotation.y = Math.atan2(-dx, dz);
        if (d > 1.95) {
          const step = (o.name === "INF02" ? 3.8 : 1.65) / 60;
          if (!blocked(o.x, o.z, dx * step, dz * step)) {
            o.x += dx * step;
            o.z += dz * step;
            o.root.position.set(o.x, objectElevation(o), -o.z);
            animate(o, "walk");
          } else {
            animate(o, "idle");
          }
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
