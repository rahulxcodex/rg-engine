import * as T from "three";

/**
 * Physically inspired HDR sky, PMREM environment lighting, drifting clouds,
 * sun/moon/stars, regional fog, rain streaks, wetness & thunderstorm lightning.
 */
export const WEATHER_PRESETS = {
  midday: {
    label: "Midday Sun",
    sunDir: [-0.46, 0.78, 0.42],
    sunColor: 0xfff3dc,
    sunIntensity: 2.85,
    hemiSky: 0xd9ecff,
    hemiGround: 0x6f6350,
    hemiIntensity: 1.15,
    fogColor: 0xaec4cf,
    fogDensity: 0.00042,
    skyHorizon: [0.56, 0.69, 0.78],
    skyZenith: [0.09, 0.27, 0.56],
    sunGlow: [1.0, 0.9, 0.7],
    cloudCover: 0.42,
    cloudDark: 0.0,
    wetness: 0.0,
    rain: 0.0,
    storm: 0.0,
    night: 0.0,
    exposure: 1.0,
    practicalBoost: 0.15,
  },
  sunset: {
    label: "Golden Sunset",
    sunDir: [-0.82, 0.24, 0.52],
    sunColor: 0xffa459,
    sunIntensity: 2.65,
    hemiSky: 0xf0a67c,
    hemiGround: 0x3b3330,
    hemiIntensity: 0.88,
    fogColor: 0xc28a6c,
    fogDensity: 0.00068,
    skyHorizon: [0.85, 0.44, 0.24],
    skyZenith: [0.14, 0.17, 0.36],
    sunGlow: [1.0, 0.52, 0.2],
    cloudCover: 0.52,
    cloudDark: 0.12,
    wetness: 0.08,
    rain: 0.0,
    storm: 0.0,
    night: 0.18,
    exposure: 1.02,
    practicalBoost: 0.85,
  },
  dawn: {
    label: "Cold Dawn",
    sunDir: [0.78, 0.22, -0.58],
    sunColor: 0xffcda3,
    sunIntensity: 1.9,
    hemiSky: 0x8ea9cc,
    hemiGround: 0x32363a,
    hemiIntensity: 0.9,
    fogColor: 0x8ca0b5,
    fogDensity: 0.00088,
    skyHorizon: [0.64, 0.58, 0.62],
    skyZenith: [0.1, 0.18, 0.34],
    sunGlow: [1.0, 0.72, 0.52],
    cloudCover: 0.48,
    cloudDark: 0.08,
    wetness: 0.22,
    rain: 0.0,
    storm: 0.0,
    night: 0.25,
    exposure: 1.05,
    practicalBoost: 0.75,
  },
  overcast: {
    label: "Overcast",
    sunDir: [-0.35, 0.86, 0.36],
    sunColor: 0xe6edf2,
    sunIntensity: 1.45,
    hemiSky: 0xbac7cf,
    hemiGround: 0x56544e,
    hemiIntensity: 1.35,
    fogColor: 0x9eaab0,
    fogDensity: 0.00105,
    skyHorizon: [0.5, 0.55, 0.58],
    skyZenith: [0.24, 0.29, 0.34],
    sunGlow: [0.85, 0.88, 0.92],
    cloudCover: 0.82,
    cloudDark: 0.24,
    wetness: 0.32,
    rain: 0.0,
    storm: 0.0,
    night: 0.0,
    exposure: 1.0,
    practicalBoost: 0.45,
  },
  night: {
    label: "Moonlit Night",
    sunDir: [0.42, 0.62, -0.66],
    sunColor: 0x8db2e0,
    sunIntensity: 0.62,
    hemiSky: 0x2a3f5c,
    hemiGround: 0x131618,
    hemiIntensity: 0.55,
    fogColor: 0x14202c,
    fogDensity: 0.00115,
    skyHorizon: [0.045, 0.075, 0.12],
    skyZenith: [0.008, 0.016, 0.036],
    sunGlow: [0.58, 0.72, 0.92],
    cloudCover: 0.34,
    cloudDark: 0.45,
    wetness: 0.18,
    rain: 0.0,
    storm: 0.0,
    night: 1.0,
    exposure: 1.25,
    practicalBoost: 1.45,
  },
  fog: {
    label: "Valley Fog",
    sunDir: [-0.42, 0.66, 0.62],
    sunColor: 0xe6e8df,
    sunIntensity: 1.25,
    hemiSky: 0xbac4c2,
    hemiGround: 0x5c5b53,
    hemiIntensity: 1.2,
    fogColor: 0x9aa6a5,
    fogDensity: 0.0068,
    skyHorizon: [0.52, 0.56, 0.56],
    skyZenith: [0.28, 0.35, 0.39],
    sunGlow: [0.88, 0.88, 0.82],
    cloudCover: 0.74,
    cloudDark: 0.12,
    wetness: 0.38,
    rain: 0.0,
    storm: 0.0,
    night: 0.0,
    exposure: 1.02,
    practicalBoost: 0.75,
  },
  rain: {
    label: "Thunderstorm",
    sunDir: [-0.32, 0.62, 0.71],
    sunColor: 0xb6c8d9,
    sunIntensity: 0.95,
    hemiSky: 0x627380,
    hemiGround: 0x26292a,
    hemiIntensity: 0.95,
    fogColor: 0x596872,
    fogDensity: 0.0028,
    skyHorizon: [0.24, 0.29, 0.33],
    skyZenith: [0.09, 0.12, 0.16],
    sunGlow: [0.55, 0.62, 0.72],
    cloudCover: 0.94,
    cloudDark: 0.42,
    wetness: 0.95,
    rain: 1.0,
    storm: 1.0,
    night: 0.35,
    exposure: 1.12,
    practicalBoost: 1.25,
  },
};

export function createSkyWeather(scene, renderer) {
  const skyUniforms = {
    uSunDir: { value: new T.Vector3(-0.46, 0.78, 0.42).normalize() },
    uHorizon: { value: new T.Color(0.56, 0.69, 0.78) },
    uZenith: { value: new T.Color(0.09, 0.27, 0.56) },
    uSunGlow: { value: new T.Color(1.0, 0.9, 0.7) },
    uCloudCover: { value: 0.42 },
    uCloudDark: { value: 0.0 },
    uNight: { value: 0.0 },
    uTime: { value: 0.0 },
    uFlash: { value: 0.0 },
  };

  const skyGeo = new T.SphereGeometry(10500, 40, 20);
  const skyMat = new T.ShaderMaterial({
    side: T.BackSide,
    depthWrite: false,
    fog: false,
    uniforms: skyUniforms,
    vertexShader: /* glsl */ `
      varying vec3 vDir;
      void main() {
        vDir = normalize(position);
        gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.0);
      }
    `,
    fragmentShader: /* glsl */ `
      uniform vec3 uSunDir, uHorizon, uZenith, uSunGlow;
      uniform float uCloudCover, uCloudDark, uNight, uTime, uFlash;
      varying vec3 vDir;

      float hash(vec2 p) {
        return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453);
      }
      float vnoise(vec2 p) {
        vec2 i = floor(p);
        vec2 f = fract(p);
        vec2 u = f * f * (3.0 - 2.0 * f);
        return mix(
          mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
          mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x),
          u.y
        );
      }
      float fbm(vec2 p) {
        float s = 0.0, a = 0.52;
        mat2 m = mat2(0.8, 0.6, -0.6, 0.8);
        for (int i = 0; i < 4; i++) {
          s += a * vnoise(p);
          p = m * p * 2.07;
          a *= 0.48;
        }
        return s;
      }

      void main() {
        vec3 d = normalize(vDir);
        float elev = clamp(d.y, 0.0, 1.0);
        vec3 sky = mix(uHorizon, uZenith, pow(elev, 0.58));

        // Mie horizon scattering & sun/moon disc
        float mu = max(dot(d, normalize(uSunDir)), 0.0);
        float horizonGlow = pow(1.0 - elev, 4.0);
        sky += uSunGlow * (0.28 * pow(mu, 6.0) * (0.4 + 0.6 * horizonGlow) + 0.48 * pow(mu, 32.0));
        float disc = smoothstep(0.99935, 0.99972, mu) * (1.0 - uCloudCover * 0.72);
        sky += uSunGlow * disc * mix(4.2, 1.4, uNight);

        // Stars at night
        if (uNight > 0.15 && d.y > 0.02) {
          vec2 sp = floor(d.xz / (d.y + 0.18) * 190.0);
          float st = hash(sp);
          float tw = 0.7 + 0.3 * sin(uTime * 1.9 + st * 40.0);
          if (st > 0.9945) {
            sky += vec3(0.75, 0.86, 1.0) * (st - 0.9945) * 260.0 * tw * uNight * smoothstep(0.02, 0.25, d.y) * (1.0 - uCloudCover * 0.85);
          }
        }

        // Layered drifting clouds
        if (d.y > 0.015) {
          vec2 cp = d.xz / (d.y + 0.14) * 1.55 + vec2(uTime * 0.011, uTime * 0.004);
          float c1 = fbm(cp);
          float c2 = fbm(cp * 2.1 - vec2(uTime * 0.006, 0.0));
          float density = smoothstep(1.0 - uCloudCover, 1.08 - uCloudCover * 0.55, c1 * 0.72 + c2 * 0.35);
          float lit = smoothstep(0.35, 0.9, c1 + 0.25 * mu);
          vec3 cShadow = mix(uHorizon * 0.68, vec3(0.06, 0.08, 0.11), uCloudDark + uNight * 0.65);
          vec3 cLight = mix(uHorizon * 1.18 + uSunGlow * 0.35, vec3(0.22, 0.28, 0.38), uNight * 0.75);
          vec3 cloudCol = mix(cShadow, cLight, lit) + vec3(0.75, 0.82, 1.0) * uFlash * 0.65;
          sky = mix(sky, cloudCol, density * smoothstep(0.015, 0.18, d.y) * 0.88);
        }

        // Ground bounce below horizon
        if (d.y < 0.0) {
          sky = mix(uHorizon, uHorizon * 0.38, clamp(-d.y * 3.0, 0.0, 1.0));
        }

        sky += vec3(0.65, 0.74, 0.92) * uFlash * 0.35;
        gl_FragColor = vec4(sky, 1.0);
        #include <colorspace_fragment>
      }
    `,
  });
  const sky = new T.Mesh(skyGeo, skyMat);
  sky.frustumCulled = false;
  sky.renderOrder = -100;
  scene.add(sky);

  // Rain streaks instanced around camera
  const RAIN_COUNT = 1600;
  const rainGeo = new T.BufferGeometry();
  const rainPos = new Float32Array(RAIN_COUNT * 6);
  const rainSeeds = new Float32Array(RAIN_COUNT * 3);
  for (let i = 0; i < RAIN_COUNT; i++) {
    rainSeeds[i * 3 + 0] = (Math.random() - 0.5) * 44;
    rainSeeds[i * 3 + 1] = Math.random() * 26;
    rainSeeds[i * 3 + 2] = (Math.random() - 0.5) * 44;
  }
  rainGeo.setAttribute("position", new T.BufferAttribute(rainPos, 3));
  const rainMat = new T.LineBasicMaterial({
    color: 0xc8dce8,
    transparent: true,
    opacity: 0.34,
    depthWrite: false,
  });
  const rainLines = new T.LineSegments(rainGeo, rainMat);
  rainLines.frustumCulled = false;
  rainLines.visible = false;
  scene.add(rainLines);

  const pmrem = new T.PMREMGenerator(renderer);
  pmrem.compileEquirectangularShader();
  const envCache = new Map();
  let lastEnvPreset = null;

  const state = {
    preset: "midday",
    wetness: 0,
    targetWetness: 0,
    rain: 0,
    flash: 0,
    nextLightning: 6 + Math.random() * 10,
    time: 0,
    reducedFlash: false,
    effectsLevel: 2, // 0 off, 1 low, 2 high, 3 ultra
    sunDir: new T.Vector3(-0.46, 0.78, 0.42).normalize(),
    fogColor: new T.Color(0xaec4cf),
    fogDensity: 0.0022,
    practicalBoost: 0.15,
  };

  function rebuildEnv(presetKey) {
    if (lastEnvPreset === presetKey && envCache.has(presetKey)) return;
    lastEnvPreset = presetKey;
    if (envCache.has(presetKey)) {
      scene.environment = envCache.get(presetKey).texture;
      return;
    }
    if (envCache.size >= 2) {
      const oldest = envCache.keys().next().value;
      envCache.get(oldest)?.dispose();
      envCache.delete(oldest);
    }
    const envScene = new T.Scene();
    const dome = new T.Mesh(
      new T.SphereGeometry(20, 16, 8),
      skyMat.clone(),
    );
    dome.material.uniforms = {
      uSunDir: { value: skyUniforms.uSunDir.value.clone() },
      uHorizon: { value: skyUniforms.uHorizon.value.clone() },
      uZenith: { value: skyUniforms.uZenith.value.clone() },
      uSunGlow: { value: skyUniforms.uSunGlow.value.clone() },
      uCloudCover: { value: skyUniforms.uCloudCover.value },
      uCloudDark: { value: skyUniforms.uCloudDark.value },
      uNight: { value: skyUniforms.uNight.value },
      uTime: { value: 0 },
      uFlash: { value: 0 },
    };
    envScene.add(dome);
    const rt = pmrem.fromScene(envScene, 0.04);
    envCache.set(presetKey, rt);
    scene.environment = rt.texture;
    dome.geometry.dispose();
    dome.material.dispose();
  }

  function apply(name, sun, hemi, userExposure = 1.0, instant = false) {
    const p = WEATHER_PRESETS[name] || WEATHER_PRESETS.midday;
    const key = name in WEATHER_PRESETS ? name : "midday";
    state.preset = key;
    state.sunDir.set(...p.sunDir).normalize();
    skyUniforms.uSunDir.value.copy(state.sunDir);
    skyUniforms.uHorizon.value.setRGB(...p.skyHorizon);
    skyUniforms.uZenith.value.setRGB(...p.skyZenith);
    skyUniforms.uSunGlow.value.setRGB(...p.sunGlow);
    skyUniforms.uCloudCover.value = p.cloudCover;
    skyUniforms.uCloudDark.value = p.cloudDark;
    skyUniforms.uNight.value = p.night;

    sun.color.setHex(p.sunColor);
    sun.intensity = p.sunIntensity;
    hemi.color.setHex(p.hemiSky);
    hemi.groundColor.setHex(p.hemiGround);
    hemi.intensity = p.hemiIntensity;

    state.fogColor.setHex(p.fogColor);
    state.fogDensity = p.fogDensity;
    state.targetWetness = p.wetness;
    if (instant) state.wetness = p.wetness;
    state.rain = p.rain;
    state.practicalBoost = p.practicalBoost;
    scene.background = state.fogColor.clone();
    scene.fog = new T.FogExp2(state.fogColor.getHex(), state.fogDensity);
    renderer.toneMappingExposure = p.exposure * userExposure;
    rainLines.visible = p.rain > 0.05 && state.effectsLevel > 0;
    rebuildEnv(key);
    return p;
  }

  function update(dt, camPos, sun, baseSunIntensity) {
    state.time += dt;
    skyUniforms.uTime.value = state.time;
    sky.position.copy(camPos);

    // Smooth wetness/drying transition
    const rate = state.targetWetness > state.wetness ? 0.35 : 0.08;
    state.wetness += (state.targetWetness - state.wetness) * Math.min(1, dt * rate);

    // Regional fog modulation based on biome (Highland AB / Lake CDE / Civic FGH / Sea IJKL)
    const east = camPos.x;
    const north = -camPos.z;
    let regionMult = 1.0;
    if (east >= 4000 && north >= 4000) regionMult = 0.92;
    else if (north >= 4000) regionMult = 1.06;
    else if (east >= 2000 && north >= 2000) regionMult = 1.02;
    else if (east >= 6000) regionMult = 1.15;
    if (scene.fog) {
      scene.fog.density = state.fogDensity * regionMult * (state.effectsLevel === 0 ? 0.55 : 1.0);
    }

    // Thunderstorm lightning with reduced-flash safety option
    const preset = WEATHER_PRESETS[state.preset];
    if (preset.storm > 0.5 && !state.reducedFlash && state.effectsLevel > 0) {
      state.nextLightning -= dt;
      if (state.nextLightning <= 0) {
        state.flash = 1.0;
        state.nextLightning = 7 + Math.random() * 14;
      }
      state.flash = Math.max(0, state.flash - dt * 3.8);
    } else {
      state.flash = 0;
    }
    skyUniforms.uFlash.value = state.flash;
    sun.intensity = baseSunIntensity + state.flash * 3.4;

    // Animate rain streaks around camera
    if (state.rain > 0.05 && state.effectsLevel > 0) {
      rainLines.visible = true;
      const arr = rainGeo.attributes.position.array;
      const active = Math.min(RAIN_COUNT, state.effectsLevel === 1 ? 650 : state.effectsLevel === 2 ? 1200 : RAIN_COUNT);
      const speed = 19.0;
      const windX = 2.6;
      for (let i = 0; i < RAIN_COUNT; i++) {
        if (i >= active) {
          arr[i * 6 + 1] = -9999;
          arr[i * 6 + 4] = -9999;
          continue;
        }
        const sx = rainSeeds[i * 3 + 0];
        let sy = rainSeeds[i * 3 + 1] - speed * dt;
        const sz = rainSeeds[i * 3 + 2];
        if (sy < -4) sy = 22 + Math.random() * 4;
        rainSeeds[i * 3 + 1] = sy;
        const px = camPos.x + sx;
        const py = camPos.y + sy;
        const pz = camPos.z + sz;
        arr[i * 6 + 0] = px;
        arr[i * 6 + 1] = py;
        arr[i * 6 + 2] = pz;
        arr[i * 6 + 3] = px + windX * 0.045;
        arr[i * 6 + 4] = py - 0.85;
        arr[i * 6 + 5] = pz + 0.08;
      }
      rainGeo.attributes.position.needsUpdate = true;
    } else {
      rainLines.visible = false;
    }
  }

  return {
    state,
    apply,
    update,
    dispose() {
      for (const rt of envCache.values()) rt.dispose();
      envCache.clear();
      pmrem.dispose();
      skyGeo.dispose();
      skyMat.dispose();
      rainGeo.dispose();
      rainMat.dispose();
    },
  };
}
