import * as T from 'three';
import { CSM } from 'three/addons/csm/CSM.js';

const smooth = T.MathUtils.smoothstep;
export function noise(i) {
  let n = Math.imul(i + 937, 0x45d9f3b);
  n = Math.imul(n ^ (n >>> 16), 0x45d9f3b);
  return ((n ^ (n >>> 16)) >>> 0) / 4294967296;
}

// One game day per 24 minutes. Weather cells last two minutes.
export function climate(seconds, seed = 71) {
  const angle = (seconds / 1440 + 0.18) * Math.PI * 2;
  const sun = new T.Vector3(Math.cos(angle), Math.sin(angle), 0.38).normalize();
  const day = smooth(sun.y, -0.18, 0.35);
  const cell = Math.floor(seconds / 120) + seed;
  const t = seconds % 120;
  const rain = (cell % 3 === 0 ? 0.6 + noise(cell) * 0.4 : 0) * smooth(t, 0, 18) * (1 - smooth(t, 84, 120));
  const flash = Math.max(0, 1 - Math.abs(t - 38 - noise(cell) * 36) * 5) * rain;
  return { sun, day, rain, flash, wind: 0.6 + rain * (noise(cell + 1) * 4 - 2), seconds };
}

export function accumulate(wet, rain, dt) {
  return rain + (wet - rain) * Math.exp(-dt / (rain > wet ? 9 : 95));
}

export function shelter(sites, x, z) {
  return sites.find((s) => Math.abs(x - s.x) < (s.w / 2 || s.hx) && Math.abs(z - s.z) < (s.d / 2 || s.hz));
}

// Bake a two-metre lattice once per occupied room and floor. Rays escaping
// through doors contribute skylight, plaster hits return diffuse bounce.
export function bakeRoom(site, walls, upper) {
  const local = walls.filter(
    (w) =>
      (w.level == null || w.level === upper) &&
      Math.abs(w.x - site.x) <= site.w / 2 + 1 &&
      Math.abs(w.z - site.z) <= site.d / 2 + 1,
  );
  const boxes = local.map(
    (w) =>
      new T.Box3(
        new T.Vector3(w.x - w.w / 2, -1, w.z - w.d / 2),
        new T.Vector3(w.x + w.w / 2, 1, w.z + w.d / 2),
      ),
  );
  const ray = new T.Ray(),
    hit = new T.Vector3();
  function clear(x, z, dx, dz) {
    ray.origin.set(x, 0, z);
    ray.direction.set(dx, 0, dz).normalize();
    return !boxes.some(
      (b) => ray.intersectBox(b, hit) && hit.distanceToSquared(ray.origin) <= dx * dx + dz * dz,
    );
  }
  const probes = [];
  for (let x = site.x - site.w / 2 + 0.6; x < site.x + site.w / 2; x += 2)
    for (let z = site.z - site.d / 2 + 0.6; z < site.z + site.d / 2; z += 2) {
      let light = 0.1;
      for (let i = 0; i < 24; i++) {
        const a = (i * Math.PI) / 12;
        if (clear(x, z, 24 * Math.sin(a), 24 * Math.cos(a))) light += 0.85 / 24;
      }
      probes.push({ x, z, light });
    }
  return (x, z) => {
    let sum = 0,
      total = 0;
    for (const p of probes) {
      const dx = p.x - x,
        dz = p.z - z,
        d = Math.hypot(dx, dz);
      if (d >= 3 || !clear(x, z, dx, dz)) continue;
      const w = (3 - d) ** 2;
      sum += w * p.light;
      total += w;
    }
    return total ? sum / total : 0.1;
  };
}

// Tiled rifle finishes only. Keep their authored tangent-space channels
// registered across both streamed LODs. Minima are measured by phase01_density.
const rifleRepeat = new Map([
  ['DZ_CC0_gunmetal_uv20x20', 1.8],
  ['DZ_CC0_brushed_steel_uv22x22', 1.5],
  ['DZ_CC0_brushed_steel_uv30x30', 1.2],
  ['DZ_CC0_blued_steel_uv25x25', 1.4],
  ['DZ_CC0_plastic_polymer_uv35x35', 1.05],
  ['DZ_CC0_polymer_fde_uv28x28', 1.3],
  ['DZ_CC0_safety_orange', 6],
]);
const tiled = new WeakSet();
export function prepareMaterial(m, hero = false) {
  for (const slot of ['map', 'emissiveMap', 'normalMap', 'metalnessMap', 'roughnessMap', 'aoMap']) {
    const tex = m[slot];
    if (!tex) continue;
    const repeat = hero && rifleRepeat.get(m.name);
    if (repeat && !tiled.has(tex) && tex.wrapS === T.RepeatWrapping && tex.wrapT === T.RepeatWrapping) {
      tex.repeat.multiplyScalar(repeat);
      tiled.add(tex);
    }
    tex.colorSpace = ['map', 'emissiveMap'].includes(slot) ? T.SRGBColorSpace : T.NoColorSpace;
    if (!tex.isCompressedTexture) {
      tex.generateMipmaps = true;
      tex.minFilter = T.LinearMipmapLinearFilter;
    }
    tex.anisotropy = hero ? 8 : 4;
    tex.needsUpdate = true;
  }
  if (!m.isMeshStandardMaterial) return;
  if (/skin|face|hand/i.test(m.name)) {
    m.metalness = 0;
    m.roughness = 0.62;
  } else if (/steel|chrome/i.test(m.name)) {
    m.metalness = 0.92;
    m.roughness = 0.28;
  } else if (/plaster/i.test(m.name)) {
    m.metalness = 0;
    m.roughness = 0.89;
  }
}

export function lighting(scene, camera, world, low) {
  const fill = new T.HemisphereLight(0xc1d8eb, 0x9e9b83);
  const lamp = new T.PointLight(0xffad68, 0, 10);
  scene.add(fill, lamp);
  const clinic = world.sites.find((s) => s.id === 'I1');
  const entrance = new T.PointLight(0xff9050, 0, 5);
  if (clinic) {
    entrance.position.set(clinic.x, clinic.y + 2.66, -clinic.z + clinic.d / 2 + 0.85);
    scene.add(entrance);
  }
  scene.fog = new T.FogExp2(0x829b99, 0.014);
  const params = new URLSearchParams(globalThis.location?.search ?? '');
  const forceShadows1024 = params.has('shadows1024');
  const shadowSize = forceShadows1024 ? 1024 : 2048;
  const csm =
    low && !forceShadows1024
      ? null
      : new CSM({
          camera,
          parent: scene,
          cascades: forceShadows1024 ? 1 : 2,
          maxFar: forceShadows1024 ? 65 : 85,
          shadowMapSize: shadowSize,
          shadowBias: -0.000035,
          lightMargin: 100,
          lightFar: 320,
        });
  const fittedProjection = camera.projectionMatrix.clone();
  const lights = csm?.lights ?? [new T.DirectionalLight()];
  if (!csm) scene.add(lights[0], lights[0].target);
  for (const l of lights) l.shadow.normalBias = 0.008;
  const sky = new T.Mesh(
    new T.SphereGeometry(420, 32, 16),
    new T.ShaderMaterial({
      side: T.BackSide,
      depthWrite: false,
      uniforms: {
        sun: { value: new T.Vector3() },
        day: { value: 1 },
        storm: { value: 0 },
        haze: { value: scene.fog.color },
        time: { value: 0 },
      },
      vertexShader: `varying vec3 dir;
      void main(){dir=position;gl_Position=(projectionMatrix*modelViewMatrix*vec4(position,1.)).xyww;}`,
      fragmentShader: `varying vec3 dir;
      uniform vec3 sun,haze;
      uniform float day,storm,time;
      float hashCloud(vec2 p){
        vec3 q=fract(vec3(p.xyx)*.1031);
        q+=dot(q,q.yzx+33.33);
        return fract((q.x+q.y)*q.z);
      }
      float cloudNoise(vec2 p){
        vec2 i=floor(p), f=fract(p);
        f=f*f*(3.-2.*f);
        return mix(mix(hashCloud(i),hashCloud(i+vec2(1,0)),f.x),
                   mix(hashCloud(i+vec2(0,1)),hashCloud(i+vec2(1)),f.x),f.y);
      }
      void main(){
        vec3 d=normalize(dir);
        vec2 p=d.xz/(.16+max(d.y,0.))*2.1+time*vec2(.016,.004);
        float density=0.;
        for(int i=0;i<5;i++){
          density+=cloudNoise(p)*(.52*exp2(-float(i)));
          p=mat2(1.6,1.25,-1.25,1.6)*p;
        }
        float clouds=smoothstep(.34-storm*.22,.64-storm*.2,density)*smoothstep(.01,.18,d.y);
        float altitude=sqrt(clamp(d.y,0.,1.));
        vec3 sky=mix(vec3(.25,.35,.36),vec3(.018,.056,.092),altitude);
        float dusk=1.-smoothstep(.0,.32,abs(sun.y));
        float glow=pow(max(dot(d,sun),0.),4.);
        sky+=vec3(.84,.19,.07)*glow*(.04+dusk);
        vec3 cloud=mix(vec3(.085,.12,.15),vec3(.53,.57,.52),density+glow*.25);
        sky=mix(sky,cloud,clouds);
        sky=mix(vec3(.012,.021,.053)*(1.3-altitude+.2*clouds),sky,day);
        sky+=vec3(3.,2.4,1.6)*pow(max(dot(d,sun),0.),800.)*(1.-clouds);
        sky+=vec3(.8)*pow(max(dot(d,-sun),0.),1800.)*(1.-clouds);
        gl_FragColor=vec4(mix(haze,sky*(1.-storm*.6),smoothstep(0.,.19,d.y)),1.);
        #include <tonemapping_fragment>
        #include <colorspace_fragment>
      }`,
    }),
  );
  sky.renderOrder = 100;
  scene.add(sky);
  const tint = new T.Color();
  const seen = new WeakSet(),
    surfaces = [],
    rooms = new Map();
  let wet = 0,
    last = 0;
  function register(m) {
    if (seen.has(m) || !(m.isMeshStandardMaterial || m.isMeshLambertMaterial || m.isMeshPhongMaterial))
      return;
    seen.add(m);
    if (csm) {
      const original = m.onBeforeCompile,
        key = m.customProgramCacheKey();
      csm.setupMaterial(m);
      const setup = m.onBeforeCompile;
      m.onBeforeCompile = function (shader, r) {
        setup.call(this, shader, r);
        original.call(this, shader, r);
      };
      m.customProgramCacheKey = () => key + '-csm2';
    }
    if (m.isMeshStandardMaterial && (m.vertexColors || /steel|roof|asphalt|stone|glass/i.test(m.name)))
      surfaces.push([m, m.roughness]);
  }
  return {
    lights,
    update(seconds, actors = []) {
      const weather = climate(seconds);
      const { sun, day, rain, flash } = weather;
      wet = accumulate(wet, rain, Math.max(0, seconds - last));
      last = seconds;
      const u = sky.material.uniforms;
      sky.position.copy(camera.position);
      u.sun.value.copy(sun);
      u.day.value = day;
      u.storm.value = rain;
      u.time.value = seconds;
      fill.intensity = 0.38 + day * 0.65 + flash * 3;
      scene.fog.color.set(0x829b99).multiplyScalar((0.09 + 0.91 * day) * (1 - 0.5 * rain));
      // Broad banks drift across district boundaries independently of enemy perception.
      const mist = Math.sin(camera.position.x / 95 + seconds / 31) *
        Math.cos(camera.position.z / 72 - seconds / 43);
      scene.fog.density = (low ? 0.014 : 0.0075) + 0.003 * mist + 0.006 * rain + 0.002 * (1 - day);
      const direction = sun.clone().multiplyScalar(sun.y >= 0 ? 1 : -1);
      for (const l of lights) {
        l.color.set(sun.y >= 0 ? 0xf3e0c9 : 0x94baff);
        l.intensity = (sun.y >= 0 ? 1.65 : 0.48) * smooth(Math.abs(sun.y), 0, 0.32) * (1 - 0.7 * rain);
      }
      camera.updateMatrixWorld();
      if (csm) {
        if (!fittedProjection.equals(camera.projectionMatrix)) {
          csm.updateFrustums();
          fittedProjection.copy(camera.projectionMatrix);
        }
        csm.lightDirection.copy(direction).negate();
        csm.update();
      } else lights[0].position.copy(direction);
      const near = world.sites.find(
        (s) => s.room && Math.hypot(s.x - camera.position.x, s.z + camera.position.z) < 14,
      );
      entrance.intensity = 1.5 + 13 * (1 - day) + 2 * rain;
      // A slow, uneven brownout, offset by building. Keep a steady light floor.
      const phase = seconds + (near?.x ?? 0);
      const dip = Math.max(0, Math.sin(phase * 0.83)) ** 12;
      lamp.intensity = near ? (5 + 14 * (1 - day)) * (1 - 0.38 * dip) : 0;
      if (near) lamp.position.set(near.x, near.y + 2.5, -near.z);
      // Reduce skylight inside rooms continuously over the doorway.
      const cover = near
        ? smooth(
            Math.min(
              near.w / 2 - Math.abs(near.x - camera.position.x),
              near.d / 2 - Math.abs(near.z + camera.position.z),
            ),
            -0.5,
            1.5,
          )
        : 0;
      fill.intensity *= 1 - 0.44 * cover;
      scene.traverseVisible((o) => {
        if (o.isMesh) Array.isArray(o.material) ? o.material.forEach(register) : register(o.material);
      });
      for (const [m, dry] of surfaces) m.roughness = T.MathUtils.lerp(dry, Math.min(0.18, dry), wet);
      for (const actor of actors) {
        if (!actor.visible) continue;
        const { x, y, z } = actor.position;
        const s = shelter(world.sites, x, -z);
        let bounce = 0.21;
        if (s?.room) {
          const upper = y > s.y + 2.6,
            id = s.id + upper;
          if (!rooms.has(id)) rooms.set(id, bakeRoom(s, world.walls, upper));
          const sample = rooms.get(id);
          bounce = (2 * sample(x, -z) + sample(x - 0.22, -z) + sample(x + 0.22, -z)) / 4;
        }
        actor.traverse((o) => {
          if (!o.isMesh || !o.material.emissive) return;
          if (!o.userData.bounceBase) {
            o.material = o.material.clone();
            o.userData.bounceBase = o.material.emissive.clone();
            register(o.material);
          }
          o.material.emissive
            .copy(o.userData.bounceBase)
            .add(tint.copy(o.material.color).multiplyScalar(bounce * (0.25 + 0.75 * day)));
        });
      }
      return { ...weather, wet };
    },
  };
}
