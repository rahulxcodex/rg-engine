import * as T from "three";

/**
 * Multi-layered animated water bodies matching build_karst_valley_map.py:
 * - Lake Vela (organic shoreline at 152.0 m)
 * - Reed Port lagoon & channel (0.0 m tide datum)
 * - E4 sump pond (53.0 m)
 * - D3 spillway mist plumes
 */
export function createWater(scene, field) {
  const uniforms = {
    uTime: { value: 0 },
    uSunDir: { value: new T.Vector3(-0.46, 0.78, 0.42).normalize() },
    uSunColor: { value: new T.Color(0xfff3dc) },
    uSkyColor: { value: new T.Color(0x8bb2cc) },
    uShallow: { value: new T.Color(0x2d646b) },
    uDeep: { value: new T.Color(0x0c242c) },
    uRain: { value: 0 },
    uFogColor: { value: new T.Color(0xaec4cf) },
    uFogDensity: { value: 0.0022 },
  };

  const mat = new T.ShaderMaterial({
    transparent: true,
    depthWrite: false,
    uniforms,
    vertexShader: /* glsl */ `
      uniform float uTime;
      varying vec3 vWorld;
      varying vec2 vUv;
      varying float vFogDepth;
      void main() {
        vUv = uv;
        vec4 wp = modelMatrix * vec4(position, 1.0);
        float w = sin(wp.x * 0.19 + uTime * 1.15) * 0.045
                + cos(wp.z * 0.23 - uTime * 0.92) * 0.035;
        wp.y += w;
        vWorld = wp.xyz;
        vec4 mv = viewMatrix * wp;
        vFogDepth = -mv.z;
        gl_Position = projectionMatrix * mv;
      }
    `,
    fragmentShader: /* glsl */ `
      uniform float uTime, uRain, uFogDensity;
      uniform vec3 uSunDir, uSunColor, uSkyColor, uShallow, uDeep, uFogColor;
      varying vec3 vWorld;
      varying vec2 vUv;
      varying float vFogDepth;

      float wave(vec2 p, float t) {
        return sin(p.x * 0.42 + t * 1.3) * 0.35
             + cos(p.y * 0.51 - t * 1.05) * 0.35
             + sin((p.x + p.y) * 0.95 + t * 2.0) * 0.18
             + cos((p.x * 1.6 - p.y * 1.2) - t * 2.4) * 0.12;
      }

      void main() {
        vec2 p = vWorld.xz;
        float e = 0.28;
        float h0 = wave(p, uTime);
        float hx = wave(p + vec2(e, 0.0), uTime);
        float hz = wave(p + vec2(0.0, e), uTime);

        // Rain ripple rings
        float rip = 0.0;
        if (uRain > 0.05) {
          vec2 cell = floor(p * 1.1);
          vec2 f = fract(p * 1.1) - 0.5;
          float phase = fract(uTime * 1.4 + sin(dot(cell, vec2(12.9, 78.2))) * 437.5);
          float r = length(f);
          rip = sin((r - phase * 0.48) * 38.0) * exp(-abs(r - phase * 0.48) * 14.0) * (1.0 - phase) * uRain * 0.32;
        }

        vec3 n = normalize(vec3((h0 - hx) * 0.24 + rip, 1.0, (h0 - hz) * 0.24 + rip));
        vec3 v = normalize(cameraPosition - vWorld);
        float nv = clamp(dot(n, v), 0.0, 1.0);
        float fresnel = 0.04 + 0.96 * pow(1.0 - nv, 4.2);

        // Radial edge depth/foam proxy for organic lakes
        float edgeDist = length(vUv - vec2(0.5)) * 2.0;
        float shallowMask = smoothstep(0.62, 0.98, edgeDist);
        vec3 bodyCol = mix(uDeep, uShallow, shallowMask * 0.85);

        vec3 refl = reflect(-v, n);
        float skyMix = smoothstep(-0.05, 0.7, refl.y);
        vec3 skyRefl = mix(uFogColor * 0.85, uSkyColor * 1.15, skyMix);
        vec3 col = mix(bodyCol, skyRefl, clamp(fresnel * 0.92 + 0.08, 0.0, 0.96));

        // Sun glint
        vec3 l = normalize(uSunDir);
        vec3 h = normalize(l + v);
        float spec = pow(max(dot(n, h), 0.0), 190.0) * 1.85 + pow(max(dot(n, h), 0.0), 28.0) * 0.14;
        col += uSunColor * spec;

        // Shoreline foam crest
        float foam = smoothstep(0.91, 0.99, edgeDist) * (0.45 + 0.55 * sin(p.x * 0.7 + p.y * 0.5 + uTime * 2.2));
        col = mix(col, vec3(0.76, 0.82, 0.84), clamp(foam * 0.55, 0.0, 0.55));

        float alpha = mix(0.9, 0.56, smoothstep(0.86, 1.0, edgeDist));

        // Exponential distance fog matching scene
        float fogF = 1.0 - exp(-uFogDensity * uFogDensity * vFogDepth * vFogDepth);
        col = mix(col, uFogColor, clamp(fogF, 0.0, 1.0));

        gl_FragColor = vec4(col, alpha);
        #include <colorspace_fragment>
      }
    `,
  });

  function makeOrganicDisc(cx, cy, y, rx, ry, segs = 96) {
    const pos = [0, 0, 0];
    const uvs = [0.5, 0.5];
    const idx = [];
    for (let i = 0; i <= segs; i++) {
      const a = (i / segs) * Math.PI * 2;
      const wob = 1.0 + 0.14 * Math.sin(a * 3.0 + 0.7) + 0.08 * Math.cos(a * 5.0);
      const x = Math.cos(a) * rx * wob;
      const z = -Math.sin(a) * ry * wob;
      pos.push(x, 0, z);
      uvs.push(0.5 + Math.cos(a) * 0.5, 0.5 + Math.sin(a) * 0.5);
      if (i > 0) idx.push(0, i, i + 1);
    }
    const geo = new T.BufferGeometry();
    geo.setAttribute("position", new T.Float32BufferAttribute(pos, 3));
    geo.setAttribute("uv", new T.Float32BufferAttribute(uvs, 2));
    geo.setIndex(idx);
    geo.computeVertexNormals();
    const mesh = new T.Mesh(geo, mat);
    mesh.position.set(cx, y, -cy);
    mesh.renderOrder = 2;
    scene.add(mesh);
    return mesh;
  }

  // Lake Vela at 152 m (matching build_organic_water in build_karst_valley_map.py)
  makeOrganicDisc(field.lake.cx, field.lake.cy, field.lake.z, field.lake.rx * 1.02, field.lake.ry * 1.02, 96);

  // Reed Port lagoon & channel at 0 m tide datum
  const lagoonGeo = new T.PlaneGeometry(2040, 2040, 48, 48);
  lagoonGeo.rotateX(-Math.PI / 2);
  const lagoon = new T.Mesh(lagoonGeo, mat);
  lagoon.position.set(7020, 0.0, -1020);
  lagoon.renderOrder = 2;
  scene.add(lagoon);

  // E4 sump pond at 53 m
  makeOrganicDisc(field.sump.cx, field.sump.cy, field.sump.z, field.sump.rx, field.sump.ry, 48);

  // Spillway mist spray cards near D3 plunge basin
  const sprayMat = new T.MeshBasicMaterial({
    color: 0xd8e6ea,
    transparent: true,
    opacity: 0.14,
    depthWrite: false,
    side: T.DoubleSide,
  });
  const sprayGroup = new T.Group();
  for (let i = 0; i < 6; i++) {
    const m = new T.Mesh(new T.PlaneGeometry(42 + i * 8, 22 + i * 3), sprayMat);
    m.position.set(6860 + (i - 2.5) * 18, 146 + (i % 3) * 5, -(5020 + (i - 2) * 14));
    m.rotation.y = i * 0.55;
    sprayGroup.add(m);
  }
  scene.add(sprayGroup);

  return {
    update(dt, skyState) {
      uniforms.uTime.value += dt;
      uniforms.uSunDir.value.copy(skyState.sunDir);
      uniforms.uRain.value = skyState.rain;
      uniforms.uFogColor.value.copy(skyState.fogColor);
      uniforms.uFogDensity.value = skyState.fogDensity;
      const night = skyState.preset === "night" ? 1 : skyState.preset === "sunset" ? 0.35 : 0;
      uniforms.uSkyColor.value.setRGB(
        0.55 * (1 - night) + 0.12 * night,
        0.7 * (1 - night) + 0.18 * night,
        0.82 * (1 - night) + 0.28 * night,
      );
      uniforms.uSunColor.value.setHex(
        skyState.preset === "sunset" ? 0xffa459 : skyState.preset === "night" ? 0x8db2e0 : 0xfff3dc,
      );
      sprayGroup.children.forEach((m, i) => {
        m.position.y = 146 + (i % 3) * 5 + Math.sin(uniforms.uTime.value * 0.8 + i) * 1.4;
      });
    },
  };
}
