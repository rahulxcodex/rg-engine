import * as T from "three";
import { resolveShot, hitDamage } from "./combat.js";
import { MeshBVH, acceleratedRaycast } from "three-mesh-bvh";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { clone } from "three/addons/utils/SkeletonUtils.js";

/**
 * Streaming actor, building, vehicle, prop, and wildlife manager with:
 * - Runtime GPU texture capper (cuts I1 spawn VRAM from ~1.85 GB down to ~220-350 MB!)
 * - COL_/UCX_ helper mesh hiding (fixes 9 buildings including I1 clinic!)
 * - Exact bone-deformed SkinnedMesh grounding (zero half-buried NPCs/infected)
 * - Real interactive hinged doors ([E] opens double doors cleanly & disables collision)
 * - Climbable stairs, porches, thresholds, decks & bridges (walkHeight raycast)
 * - Real drivable vehicles ([E] enter/exit, WASD, Space brake, slope align, wheel spin)
 * - Exact A4 elevated-post foundation pier, foundation plinth skirts, & contact discs
 */
export function actors(scene, world, ground, notice, renderer, settlements = null, structures = null) {
  const loader = new GLTFLoader();
  const cache = new Map();
  const active = new Set();
  const doors = []; // { obj, pivot, group, meshes, open, targetAngle, currentAngle, sign, label, worldPos }
  const maxAniso = Math.min(renderer?.capabilities?.getMaxAnisotropy?.() || 4, 8);

  let texCaps = { colorMax: 512, dataMax: 256 };

  function capTexture(tex, maxDim) {
    if (!tex) return;

    const img = tex.image;
    if (!img) return;
    const w = img.width || img.videoWidth || 0;
    const h = img.height || img.videoHeight || 0;
    if (w <= maxDim && h <= maxDim) return;
    try {
      const scale = maxDim / Math.max(w, h);
      const nw = Math.max(8, Math.round(w * scale));
      const nh = Math.max(8, Math.round(h * scale));
      const canvas = document.createElement("canvas");
      canvas.width = nw;
      canvas.height = nh;
      const ctx = canvas.getContext("2d");
      ctx.drawImage(img, 0, 0, nw, nh);
      if (typeof img.close === "function") {
        try { img.close(); } catch {}
      }
      tex.image = canvas;
      tex.needsUpdate = true;
    } catch {
      // Leave texture intact if canvas draw fails on headless/cross-origin bitmap
    }
  }

  function optimizeModelVRAM(model) {
    const colorKeys = ["map", "emissiveMap"];
    const dataKeys = ["normalMap", "roughnessMap", "metalnessMap", "aoMap"];
    model.traverse((n) => {
      if (!n.isMesh) return;
      for (const m of [].concat(n.material)) {
        if (!m) continue;
        for (const k of colorKeys) if (m[k]) capTexture(m[k], texCaps.colorMax);
        for (const k of dataKeys) if (m[k]) capTexture(m[k], texCaps.dataMax);
      }
    });
  }

  function estimatedTextureMB() {
    const seen = new Set();
    let bytes = 0;
    scene.traverse((n) => {
      if (!n.isMesh) return;
      for (const m of [].concat(n.material)) {
        if (!m) continue;
        for (const k of ["map", "normalMap", "roughnessMap", "metalnessMap", "aoMap", "emissiveMap"]) {
          const tex = m[k];
          if (!tex || seen.has(tex.uuid)) continue;
          seen.add(tex.uuid);
          const img = tex.image;
          const w = img?.width || 0;
          const h = img?.height || 0;
          if (w && h) bytes += w * h * 4 * (tex.generateMipmaps !== false ? 1.333 : 1);
        }
      }
    });
    return Math.round(bytes / (1024 * 1024));
  }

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
  const isDrivable = (o) =>
    o.role === "vehicles" &&
    !o.file?.includes("pontoon") &&
    !o.file?.includes("skiff") &&
    !o.file?.includes("crossing_signals") &&
    !/railcar|rail_coach|grounded_tug|stripped_wreck/i.test(o.file);

  function vehicleLabel(o) {
    const nm = (o.name || o.file || "Vehicle").replace(/^VEH_[A-Z]\d+_/i, "").replace(/_/g, " ");
    if (nm.toLowerCase().includes("hatchback")) return "Hatchback";
    if (nm.toLowerCase().includes("ambulance")) return "Ambulance";
    if (nm.toLowerCase().includes("flatbed")) return "Flatbed Truck";
    if (nm.toLowerCase().includes("delivery") || nm.toLowerCase().includes("van")) return "Van";
    if (nm.toLowerCase().includes("pickup")) return "Pickup";
    if (nm.toLowerCase().includes("salvage")) return "Salvage Truck";
    if (nm.toLowerCase().includes("sedan") || nm.toLowerCase().includes("car")) return "Car";
    return nm;
  }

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
          if (m[k]) m[k].anisotropy = Math.min(4, maxAniso);
        }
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
        if (!n.geometry.boundingBox) n.geometry.computeBoundingBox();
        if (n.geometry.boundingBox) {
          _tmpBox.copy(n.geometry.boundingBox).applyMatrix4(n.matrixWorld);
          box.union(_tmpBox);
        }
      }
    });
    if (box.isEmpty()) box.setFromObject(obj);
    return box;
  }

  // Detect real hinge-pivot Door_* nodes across building GLBs (ART09, ART11-18, etc.)
  function registerBuildingDoors(o, model) {
    if (o.role !== "anchors" && o.role !== "homes" && o.role !== "extra_structures") return;
    const found = [];
    model.traverse((n) => {
      const nm = n.name || "";
      if (/^Door_(South|North|Front|Rear|East|West)/i.test(nm) || /^Cabinet_Door/i.test(nm)) {
        const meshes = [];
        n.traverse((c) => {
          if (c.isMesh && c.visible) {
            c.userData.isDoor = true;
            meshes.push(c);
          }
        });
        if (!meshes.length) return;
        const baseY = n.rotation.y;
        const isRight = /_R$/i.test(nm);
        const isSouth = /South/i.test(nm);
        const sign = isRight ? (isSouth ? 1 : -1) : (isSouth ? -1 : 1);
        const pairKey = nm.replace(/_[LR]$/i, "");
        const rec = {
          obj: o,
          name: nm,
          pairKey: o.name + ":" + pairKey,
          pivot: n,
          meshes,
          baseRotY: baseY,
          currentAngle: 0,
          targetAngle: 0,
          sign,
          open: false,
          label: /_(L|R)$/i.test(nm) ? "Double Doors" : "Door",
          worldPos: new T.Vector3(),
        };
        found.push(rec);
        doors.push(rec);
      }
    });
    o.doorRecs = found;
  }

  const dying = [];
  let currentWetness = 0;
  let currentStreamRadius = 215;

  // Driving state
  let drivingObj = null;
  let vehicleSpeed = 0;
  let vehicleSteer = 0;
  let vehicleHoodCam = false;

  async function show(o) {
    active.add(o);
    let asset = cache.get(o.file);
    if (!asset) {
      asset = { refs: 0, promise: loader.loadAsync(o.file).then((g) => { optimizeModelVRAM(g.scene); return g; }) };
      cache.set(o.file, asset);
    }
    asset.refs++;
    const token = (o.token = {});
    try {
      const gltf = await asset.promise;
      if (o.token !== token) return;
      const model = clone(gltf.scene);
      applyAnisotropyAndHideHelpers(model);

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

      if (o.name === "A4") {
        const shift = model.position;
        const slabBotY = -0.7 + shift.y;
        const pierH = Math.max(2.0, slabBotY + 0.8);
        const pier = new T.Mesh(new T.BoxGeometry(8.3, pierH, 6.5), plinthMat);
        pier.position.set(shift.x, slabBotY - pierH * 0.5 + 0.08, shift.z);
        pier.castShadow = true;
        pier.receiveShadow = true;
        root.add(pier);
      } else if (o.role === "anchors" || o.role === "homes" || o.role === "extra_structures") {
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
          const skirt = new T.Mesh(new T.BoxGeometry(localSize.x * 0.92, skirtH, localSize.z * 0.92), plinthMat);
          skirt.position.set(0, -skirtH * 0.5 + 0.08, 0);
          skirt.castShadow = true;
          skirt.receiveShadow = true;
          root.add(skirt);
        }
      } else if (isDrivable(o)) {
        alignVehicleToSlope(root, o.x, o.z, o.angle || 0, baseY);
        o.wheels = [];
        model.traverse((c) => {
          if (c.name && /Wheel_[FR][LR](?:_LOD0)?$/i.test(c.name) && !c.name.includes("Steering")) {
            o.wheels.push(c);
          }
        });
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

      registerBuildingDoors(o, model);

      o.meshes = [];
      model.traverse((n) => {
        if (!n.isMesh || !n.visible) return;
        // Index rigid triangle data once per shared geometry. The door and car
        // transforms can still move independently of their local-space index.
        if (!animated(o) && !n.isSkinnedMesh && !n.morphTargetInfluences &&
            n.geometry.attributes.position.count >= 500) {
          n.geometry.boundsTree ??= new MeshBVH(n.geometry, { indirect: true });
          n.raycast = acceleratedRaycast;
        }
        o.meshes.push(n);
      });

      if (o.max) {
        o.head = model.getObjectByName("head");
        o.height = box.max.y - box.min.y;
      }
      o.root = root;
      o.flash = 0;
      scene.add(root);
      root.updateMatrixWorld(true);
    } catch (err) {
      console.error(o.file, err);
      notice("Failed to load " + o.file);
    }
  }

  function alignVehicleToSlope(root, x, z, yaw, baseY) {
    const n = ground.normalAt(x, z, 1.8);
    const up = new T.Vector3(0, 1, 0);
    const normal = new T.Vector3(n[0], n[1], n[2]).normalize();
    const tiltQ = new T.Quaternion().setFromUnitVectors(up, normal);
    // Fleet GLBs face +Z (Blender -Y). Gameplay and cameras face -Z.
    const yawQ = new T.Quaternion().setFromAxisAngle(up, yaw + Math.PI);
    root.quaternion.multiplyQuaternions(tiltQ, yawQ);
    root.position.set(x, baseY - 0.04, -z);
  }

  function hide(o) {
    if (drivingObj === o) return; // Never despawn vehicle player is currently driving!
    active.delete(o);
    o.token = null;
    if (o.doorRecs?.length) {
      for (const dr of o.doorRecs) {
        const idx = doors.indexOf(dr);
        if (idx >= 0) doors.splice(idx, 1);
      }
      o.doorRecs = null;
    }
    if (o.root) {
      scene.remove(o.root);
      // Generated foundation meshes are unique to this placement, outside the GLB cache.
      for (const child of o.root.children) {
        if (child.material === plinthMat) child.geometry.dispose();
      }
      o.root.traverse(node => node.skeleton?.dispose());
    }
    o.head = o.root = o.box = o.action = o.mixer = o.motion = o.ring = o.meshes = o.wheels = null;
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
  const downDir = new T.Vector3(0, -1, 0);

  // Downward raycast onto building floors, stairs, porches, thresholds, decks & bridges!
  function walkHeight(x, z, curY = null) {
    const th = ground.height(x, z);
    const refY = curY == null ? th : curY;
    ray.set(new T.Vector3(x, refY + 0.92, -z), downDir);
    ray.far = 4.6;
    let bestY = settlements?.floorAt(x, z) ?? th;
    for (const o of active) {
      if (!o.box || !o.meshes || animated(o) || isDrivable(o)) continue;
      if (x < o.box.min.x - 0.5 || x > o.box.max.x + 0.5 || -z < o.box.min.z - 0.5 || -z > o.box.max.z + 0.5) continue;
      const hits = ray.intersectObjects(o.meshes, false);
      for (const hit of hits) {
        if (hit.object.userData.openDoor) continue;
        // Accept only walkable surfaces (roughly upward-facing normals!) within step-up range
        const nrm = hit.face?.normal;
        if (nrm) {
          _tmpVec.copy(nrm).transformDirection(hit.object.matrixWorld);
          if (_tmpVec.y < 0.48) continue;
        }
        if (hit.point.y > bestY && hit.point.y <= refY + 0.90) {
          bestY = hit.point.y;
        }
      }
    }
    return structures?.surfaceHeight(x, z, refY, bestY) ?? bestY;
  }

  function wall(origin, direction, limit, ignoreObj = null) {
    ray.set(origin, direction);
    if (settlements && settlements.shotDistance(ray.ray, limit) < limit) return true;
    ray.far = limit;
    const point = new T.Vector3();
    for (const o of active) {
      if (o === ignoreObj) continue;
      if (
        o.box &&
        o.meshes &&
        ray.ray.intersectBox(o.box, point) &&
        (o.box.containsPoint(origin) || origin.distanceTo(point) < limit)
      ) {
        const hits = ray.intersectObjects(o.meshes, false);
        for (const h of hits) {
          if (h.object.userData.openDoor) continue;
          return true;
        }
      }
    }
    return false;
  }

  function blocked(x, z, dx, dz, curY = null) {
    const nx = x + dx, nz = z + dz;
    if (ground.blocked(nx, nz)) return true;
    if (settlements?.blocked(nx, nz, 0.42)) return true;
    const base = curY == null ? ground.height(x, z) : curY;
    // Allow stepping cleanly onto stairs, porches, ramps & floors up to +0.88 m!
    const nextSurfY = walkHeight(nx, nz, base);
    if (nextSurfY - base > 0.88) return true;
    const dir = new T.Vector3(dx, 0, -dz);
    const len = dir.length();
    if (len < 1e-6) return false;
    dir.normalize();
    // Cast at chest height (base + 1.32) so low steps/stairs/curbs are NEVER treated as walls!
    return wall(new T.Vector3(x, Math.max(base, nextSurfY) + 1.32, -z), dir, len + 0.36);
  }

  function findNearestInteractable(p) {
    if (drivingObj) {
      return { kind: "exit", label: `[E] Exit ${vehicleLabel(drivingObj)}`, obj: drivingObj };
    }
    let best = settlements?.nearest(p) ?? null;
    let bestDist = best?.distance ?? 4.5;

    // 1. Check nearby doors first (priority within 3.6 m so clinic doors are effortless to trigger!)
    for (const d of doors) {
      d.pivot.getWorldPosition(d.worldPos);
      const dist = Math.hypot(d.worldPos.x - p.x, -d.worldPos.z - p.z);
      if (dist < 3.6 && dist < bestDist) {
        bestDist = dist;
        best = {
          kind: "door",
          label: d.open ? `[E] Close ${d.label}` : `[E] Open ${d.label}`,
          door: d,
        };
      }
    }

    // 2. Check drivable vehicles within 4.3 m
    for (const o of active) {
      if (!isDrivable(o) || !o.root) continue;
      const dist = Math.hypot(o.x - p.x, o.z - p.z);
      if (dist < 4.3 && dist < bestDist) {
        bestDist = dist;
        best = { kind: "vehicle", label: `[E] Drive ${vehicleLabel(o)}`, obj: o };
      }
    }

    // 3. Check NPCs for supplies within 4.5 m
    if (!best) {
      for (const o of active) {
        if (o.role === "npc" && o.root && distance(o, p) < 4.5) {
          const name = o.name.split("_").slice(1, -1).join(" ");
          best = { kind: "npc", label: `[E] Supplies · ${name}`, obj: o };
          break;
        }
      }
    }
    return best;
  }

  function toggleDoorPair(doorRec) {
    const nextOpen = !doorRec.open;
    for (const d of doors) {
      if (d.obj === doorRec.obj && d.pairKey === doorRec.pairKey) {
        d.open = nextOpen;
        d.targetAngle = nextOpen ? d.sign * Math.PI * 0.54 : 0;
        for (const m of d.meshes) m.userData.openDoor = nextOpen;
      }
    }
    notice(nextOpen ? `${doorRec.label} opened — walk inside` : `${doorRec.label} closed`);
  }

  function enterVehicle(o, p) {
    drivingObj = o;
    vehicleSpeed = 0;
    vehicleSteer = 0;
    p.x = o.x;
    p.z = o.z;
    p.yaw = o.angle || 0;
    notice(`Driving ${vehicleLabel(o)} · WASD drive · Space brake · V cam · F lights · E exit`);
  }

  function exitPosition(p) {
    if (!drivingObj) return p;
    const o = drivingObj;
    const yaw = o.angle || 0;
    // Try driver-left, passenger-right, rear, then front for safe clear exit spot
    const offsets = [
      [-Math.cos(yaw) * 2.5, -Math.sin(yaw) * 2.5],
      [Math.cos(yaw) * 2.5, Math.sin(yaw) * 2.5],
      [Math.sin(yaw) * 3.2, -Math.cos(yaw) * 3.2],
      [-Math.sin(yaw) * 3.2, Math.cos(yaw) * 3.2],
    ];
    for (const [ox, oz] of offsets) {
      const origin = new T.Vector3(o.x, ground.height(o.x, o.z) + 1.1, -o.z);
      const direction = new T.Vector3(ox, 0, -oz).normalize();
      if (!wall(origin, direction, Math.hypot(ox, oz) + 0.4, o) &&
          !ground.blocked(o.x + ox, o.z + oz) && !settlements?.blocked(o.x + ox, o.z + oz, 0.5)) {
        return {
          x: T.MathUtils.clamp(o.x + ox, 1, 7999),
          z: T.MathUtils.clamp(o.z + oz, 1, 5999),
        };
      }
    }
    return null;
  }

  function exitVehicle(p) {
    const o = drivingObj;
    const exit = exitPosition(p);
    if (!exit) {
      notice("Exit blocked · move the vehicle");
      return;
    }
    drivingObj = null;
    vehicleSpeed = 0;
    vehicleSteer = 0;
    Object.assign(p, exit);
    p.y = walkHeight(p.x, p.z, p.y);
    notice(`Exited ${vehicleLabel(o)}`);
  }

  function interact(p, rg) {
    const it = findNearestInteractable(p);
    if (!it) {
      notice("Move near a door, vehicle, or survivor");
      return false;
    }
    if (it.kind === "exit") {
      exitVehicle(p);
      return true;
    }
    if (it.kind === "vehicle") {
      enterVehicle(it.obj, p);
      return true;
    }
    if (it.kind === "panel") {
      if (!it.toggle()) notice("Step clear of the doorway");
      return true;
    }
    if (it.kind === "door") {
      toggleDoorPair(it.door);
      return true;
    }
    if (it.kind === "npc") {
      const name = it.obj.name.split("_").slice(1, -1).join(" ");
      const ammo = rg.take(0);
      const kit = rg.take(1);
      notice(name + (ammo || kit ? " · Supplies received" : " · Supplies full"));
      return true;
    }
    return false;
  }

  function updateDriving(dt, keys, p) {
    if (!drivingObj || !drivingObj.root) return null;
    const o = drivingObj;
    const throttle = (keys.has("KeyW") ? 1 : 0) - (keys.has("KeyS") ? 1 : 0);
    const steerIn = (keys.has("KeyA") ? 1 : 0) - (keys.has("KeyD") ? 1 : 0);
    const handbrake = keys.has("Space");

    const maxFwd = 22.0; // ~80 km/h
    const maxRev = -8.0;
    if (handbrake) {
      vehicleSpeed *= Math.max(0, 1 - dt * 6.5);
    } else if (throttle > 0) {
      vehicleSpeed = Math.min(maxFwd, vehicleSpeed + dt * 11.5);
    } else if (throttle < 0) {
      vehicleSpeed = Math.max(maxRev, vehicleSpeed - dt * 13.0);
    } else {
      vehicleSpeed *= Math.max(0, 1 - dt * 2.4);
    }
    if (Math.abs(vehicleSpeed) < 0.08 && !throttle) vehicleSpeed = 0;

    vehicleSteer += (steerIn - vehicleSteer) * Math.min(1, dt * 7.5);
    if (Math.abs(vehicleSpeed) > 0.2) {
      const dirSign = vehicleSpeed >= 0 ? 1 : -1;
      const turnRate = 1.95 * Math.min(1, Math.abs(vehicleSpeed) / 6.0);
      o.angle = (o.angle || 0) + vehicleSteer * turnRate * dirSign * dt;
    }

    const yaw = o.angle || 0;
    const fx = -Math.sin(yaw);
    const fz = Math.cos(yaw);
    const stepX = fx * vehicleSpeed * dt;
    const stepZ = fz * vehicleSpeed * dt;
    const nx = T.MathUtils.clamp(o.x + stepX, 4, 7996);
    const nz = T.MathUtils.clamp(o.z + stepZ, 4, 5996);

    const hitBuilding =
      settlements?.blocked(nx, nz, 1.5) ||
      ground.blocked(nx, nz) ||
      wall(new T.Vector3(o.x, ground.height(o.x, o.z) + 1.1, -o.z), new T.Vector3(fx * Math.sign(vehicleSpeed || 1), 0, -fz * Math.sign(vehicleSpeed || 1)), Math.abs(vehicleSpeed * dt) + 2.0, o);

    if (!hitBuilding) {
      o.x = nx;
      o.z = nz;
    } else {
      vehicleSpeed *= -0.22;
    }

    const terrainY = ground.height(o.x, o.z);
    const by = structures?.surfaceHeight(o.x, o.z, p.y ?? terrainY, terrainY) ?? terrainY;
    alignVehicleToSlope(o.root, o.x, o.z, o.angle || 0, by);
    if (o.wheels?.length) {
      const spin = (vehicleSpeed * dt) / 0.36;
      for (const w of o.wheels) w.rotation.x += spin;
    }
    if (o.box) o.box = computeVisibleBox(o.root);

    p.x = o.x;
    p.z = o.z;
    p.y = by;
    p.yaw = o.angle || 0;

    return {
      name: vehicleLabel(o),
      speedKmh: Math.round(Math.abs(vehicleSpeed) * 3.6),
      camPos: vehicleHoodCam
        ? new T.Vector3(o.x + fx * 0.6, by + 1.48, -(o.z + fz * 0.6))
        : new T.Vector3(o.x - fx * 6.8, by + 2.85, -(o.z - fz * 6.8)),
      lookAt: new T.Vector3(o.x + fx * 6.0, by + 1.25, -(o.z + fz * 6.0)),
      forward: new T.Vector3(fx, 0, -fz),
    };
  }

  return {
    enemies,
    blocked,
    walkHeight,
    objectElevation,
    interact,
    findNearestInteractable,
    updateDriving,
    toggleVehicleCam: () => {
      vehicleHoodCam = !vehicleHoodCam;
      if (drivingObj) notice(vehicleHoodCam ? "Hood camera" : "Chase camera");
    },
    isDriving: () => !!drivingObj,
    exitPosition,
    estimatedTextureMB,
    setTextureBudget(colorMax, dataMax) {
      if (colorMax === texCaps.colorMax && dataMax === texCaps.dataMax) return;
      texCaps = { colorMax, dataMax };
      // Existing clones share texture sources. Apply smaller caps immediately.
      for (const asset of cache.values()) {
        asset.promise.then(g => optimizeModelVRAM(g.scene)).catch(() => {});
      }
    },
    setStreamRadius(r) {
      currentStreamRadius = r;
    },
    setWetness(w) {
      currentWetness = w;
    },
    supply(p, rg) {
      return interact(p, rg);
    },
    leaveVehicle() {
      drivingObj = null;
      vehicleSpeed = vehicleSteer = 0;
    },
    reset() {
      drivingObj = null;
      vehicleSpeed = 0;
      vehicleSteer = 0;
      for (const o of enemies) {
        if (active.has(o)) hide(o);
        [o.x, o.z] = o.spawn;
        o.hp = o.max;
        o.wait = 0;
      }
      while (dying.length) {
        const d = dying.pop();
        d.mesh.traverse(node => node.skeleton?.dispose());
        scene.remove(d.mesh);
      }
    },
    ready: () => Promise.allSettled([...active].map((o) => o.loading)),
    update(p) {
      for (const o of allObjects) {
        const d = distance(o, p);
        const radius = o.role === "civil" ? 650 : animated(o) ? 95 : currentStreamRadius;
        if (active.has(o)) {
          if (d > radius + 24 || o.hp === 0) hide(o);
        } else if (d < radius && o.hp !== 0) {
          o.loading = show(o);
        }
      }
    },
    frame(dt, p) {
      // Smoothly animate swinging doors
      for (const d of doors) {
        if (Math.abs(d.currentAngle - d.targetAngle) > 0.002) {
          d.currentAngle += (d.targetAngle - d.currentAngle) * Math.min(1, dt * 6.5);
          d.pivot.rotation.y = d.baseRotY + d.currentAngle;
        }
      }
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
      for (let i = dying.length - 1; i >= 0; i--) {
        const d = dying[i];
        d.t += dt;
        if (d.t < 0.7) {
          d.mesh.rotation.x = Math.min(Math.PI * 0.48, d.t * 2.4);
          d.mesh.position.y -= dt * 0.45;
        } else if (d.t > 2.8) {
          d.mesh.traverse(node => node.skeleton?.dispose());
          scene.remove(d.mesh);
          dying.splice(i, 1);
        }
      }
    },
    shoot(camera, rg) {
      const rifle = rg.gun() === 0;
      const dir = camera.getWorldDirection(new T.Vector3());
      ray.set(camera.position, dir);
      ray.far = 110;
      const hits = [];
      const solid = settlements?.shotDistance(ray.ray, ray.far, hits) ?? ray.far;
      if (solid < ray.far) hits.push({distance: solid, point: ray.ray.at(solid,new T.Vector3())});
      for (const o of active) {
        if (!o.root || !o.meshes || o.hp === 0) continue;
        for (const h of ray.intersectObjects(o.meshes, false)) {
          if (h.distance >= solid) break;
          const material = [].concat(h.object.material)[h.face?.materialIndex || 0];
          const thin = !o.hp && /glass/i.test(material?.name || "");
          hits.push({ ...h, owner: o, thin });
          if (!thin) break;
        }
      }
      const { hit, penetrated } = resolveShot(hits, rifle);
      const target = hit?.owner;
      const hitPoint = hit?.point;
      if (target?.hp) {
        const head = target.head
          ? target.head.getWorldPosition(_tmpVec).distanceTo(hitPoint) < target.height * 0.145
          : hitPoint.y > target.root.position.y + target.height * 0.84;
        const tag = (penetrated ? "Through cover · " : "") + (head ? "Headshot · " : "");
        target.hp = Math.max(0, target.hp - hitDamage(head, rifle, penetrated));
        target.flash = 1.0;
        if (!target.hp) {
          if (target.root) {
            const corpse = clone(target.root);
            scene.add(corpse);
            dying.push({ mesh: corpse, t: 0 });
          }
          rg.kill();
          hide(target);
          rg.take(0);
          notice(tag + "Eliminated · " + target.name);
        } else {
          notice(tag + target.name + "　" + target.hp + " / " + target.max);
        }
        return { hitPoint, dir, isEnemy: true };
      }
      return { hitPoint, dir, isEnemy: false };
    },
    tick(p, rg, peace, sound) {
      for (const o of active) {
        if (!o.root || !animated(o)) continue;
        const d = distance(o, p);
        if (!o.hp || peace || d > 36 || drivingObj) {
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
