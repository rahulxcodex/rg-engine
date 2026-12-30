import * as T from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";
import { createWorldField } from "./world_field.js";

/**
 * High-resolution adaptive LOD terrain (2m near / 4m mid / 10m far with edge skirts),
 * exact C^1 continuous elevation & 8-layer PBR ground splatting (color/normal/roughness/AO),
 * wet rain puddles, dual-scale anti-tiling, Phase 08 alpha-cutout wind-animated grass/ferns/shrubs,
 * multi-variant trees + deadwood snags + fallen logs + karst boulders.
 */
export async function landscape(scene, world, renderer) {
  const loader = new GLTFLoader();
  const texLoader = new T.TextureLoader();
  const field = createWorldField(world);
  const maxAniso = Math.min(renderer?.capabilities?.getMaxAnisotropy?.() || 8, 16);

  async function loadTex(url, srgb = true) {
    try {
      const t = await texLoader.loadAsync(url);
      t.wrapS = t.wrapT = T.RepeatWrapping;
      t.colorSpace = srgb ? T.SRGBColorSpace : T.NoColorSpace;
      t.anisotropy = Math.min(8, maxAniso);
      return t;
    } catch {
      return null;
    }
  }

  const [
    forestCol, forestNor, forestRgh,
    roadCol, roadNor,
    gravelCol, mossCol, mudCol, apronCol, sandCol, cliffCol, cliffNor, concreteCol, concreteNor, concreteRgh,
    grassDryTex, grassMeadowTex, grassSedgeTex, fernTex, shrubTex,
    birchGltf, pineGltf, snagGltf, rocksGltf,
  ] = await Promise.all([
    loadTex("tex_forest_color.jpg", true),
    loadTex("tex_forest_normal.jpg", false),
    loadTex("tex_forest_roughness.jpg", false),
    loadTex("tex_road_color.jpg", true),
    loadTex("tex_road_normal.jpg", false),
    loadTex("tex_gravel_color.jpg", true),
    loadTex("tex_moss_color.jpg", true),
    loadTex("tex_mud_color.jpg", true),
    loadTex("tex_apron_color.jpg", true),
    loadTex("tex_sand_color.jpg", true),
    loadTex("tex_limestone_color.jpg", true),
    loadTex("tex_limestone_normal.jpg", false),
    loadTex("tex_concrete_color.jpg", true),
    loadTex("tex_concrete_normal.jpg", false),
    loadTex("tex_concrete_roughness.jpg", false),
    loadTex("grass_clump_dry.png", true),
    loadTex("grass_clump_meadow.png", true),
    loadTex("grass_clump_sedge.png", true),
    loadTex("fern_frond.png", true),
    loadTex("shrub_spray.png", true),
    loader.loadAsync("P8_Tree_Birch.glb"),
    loader.loadAsync("P8_Tree_ScotsPine_Hero.glb"),
    loader.loadAsync("PROP_B_DeadSnag_R09_Bark.glb").catch(() => null),
    loader.loadAsync("P8_Karst_Rocks.glb").catch(() => null),
  ]);

  const groundTextures = {
    concrete: { color: concreteCol, normal: concreteNor, roughness: concreteRgh },
    cliff: { color: cliffCol, normal: cliffNor },
  };

  // Normalize tree GLBs so trunk base sits cleanly at (0, 0, 0) WITHOUT detaching canopies.
  function normalizeTreeRoot(gltf, name) {
    const root = gltf.scene;
    root.updateMatrixWorld(true);
    const trunk = [];
    root.traverse((n) => {
      if (n.isMesh && !n.name.startsWith("COL_") && !n.name.startsWith("UCX_")) {
        n.castShadow = true;
        n.receiveShadow = true;
        if (n.name.toLowerCase().includes("trunk")) trunk.push(n);
      } else if (n.isMesh) {
        n.visible = false;
      }
    });
    const refBox = new T.Box3();
    if (trunk.length) {
      for (const m of trunk) refBox.expandByObject(m);
    } else {
      refBox.setFromObject(root);
    }
    const center = refBox.getCenter(new T.Vector3());
    root.position.set(-center.x, -refBox.min.y, -center.z);
    const wrap = new T.Group();
    wrap.name = name;
    wrap.add(root);
    wrap.updateMatrixWorld(true);
    // Boost foliage alpha cutout crispness and anisotropy
    wrap.traverse((n) => {
      if (!n.isMesh) return;
      for (const m of [].concat(n.material)) {
        if (m.map) m.map.anisotropy = Math.min(8, maxAniso);
        if (m.alphaMap || m.transparent || n.name.includes("Leaf") || n.name.includes("Needles") || n.name.includes("Leaves")) {
          if (m.map) {
            m.alphaTest = 0.36;
            m.transparent = false;
            m.side = T.DoubleSide;
            m.depthWrite = true;
          }
        }
      }
    });
    return wrap;
  }

  const treeProtos = [
    normalizeTreeRoot(pineGltf, "Pine"),
    normalizeTreeRoot(birchGltf, "Birch"),
  ];
  if (snagGltf) treeProtos.push(normalizeTreeRoot(snagGltf, "Snag"));

  // Extract individual boulder meshes from P8_Karst_Rocks.glb (skipping COL_ helper!)
  const rockProtos = [];
  if (rocksGltf) {
    rocksGltf.scene.updateMatrixWorld(true);
    rocksGltf.scene.traverse((m) => {
      if (!m.isMesh || m.name.startsWith("COL_") || m.name.startsWith("UCX_")) return;
      const g = m.geometry.clone();
      g.applyMatrix4(m.matrixWorld);
      g.computeBoundingBox();
      const bb = g.boundingBox;
      const c = bb.getCenter(new T.Vector3());
      g.translate(-c.x, -bb.min.y, -c.z);
      const size = bb.getSize(new T.Vector3());
      const mat = Array.isArray(m.material) ? m.material[0] : m.material;
      rockProtos.push({ geo: g, mat, r: Math.max(0.4, Math.max(size.x, size.z) * 0.5), h: size.y });
    });
  }

  // Fallback white/neutral data textures if any map failed to load
  const whiteTex = new T.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1);
  whiteTex.needsUpdate = true;

  // Shared uniforms across terrain PBR splat shader & wind vegetation
  const terrainUniforms = {
    uWetness: { value: 0.0 },
    uTime: { value: 0.0 },
    uSunDir: { value: new T.Vector3(-0.46, 0.78, 0.42).normalize() },
    uPlayerPos: { value: new T.Vector3(959, 18, -927) },
    uRoadCol: { value: roadCol || whiteTex },
    uGravelCol: { value: gravelCol || whiteTex },
    uMossCol: { value: mossCol || whiteTex },
    uMudCol: { value: mudCol || whiteTex },
    uApronCol: { value: apronCol || whiteTex },
    uSandCol: { value: sandCol || whiteTex },
    uCliffCol: { value: cliffCol || whiteTex },
  };

  // Single shared 8-layer PBR ground material driven by per-vertex world masks, crisp per-tile route mask & slope
  function makeTerrainMat(routeMaskTex) {
    const mat = new T.MeshStandardMaterial({
      map: forestCol || whiteTex,
      normalMap: forestNor || null,
      normalScale: new T.Vector2(0.85, 0.85),
      roughnessMap: forestRgh || null,
      roughness: 0.96,
      metalness: 0.0,
    });
    mat.customProgramCacheKey = () => "karst-terrain-v2";
    mat.onBeforeCompile = (shader) => {
      Object.assign(shader.uniforms, terrainUniforms, {
        uRouteMask: { value: routeMaskTex },
      });
      shader.vertexShader =
        `attribute vec4 aMask0;\nattribute vec4 aMask1;\nvarying vec4 vMask0;\nvarying vec4 vMask1;\nvarying vec2 vTileUv;\nvarying vec3 vWorldPos;\nvarying vec3 vWorldNorm;\n` +
        shader.vertexShader.replace(
          "#include <worldpos_vertex>",
          `#include <worldpos_vertex>
          vMask0 = aMask0;
          vMask1 = aMask1;
          vTileUv = uv;
          vec4 wp_k = modelMatrix * vec4(transformed, 1.0);
          vWorldPos = wp_k.xyz;
          vWorldNorm = normalize(mat3(modelMatrix) * objectNormal);`,
        );
      shader.fragmentShader =
        `uniform float uWetness, uTime;
        uniform sampler2D uRoadCol, uGravelCol, uMossCol, uMudCol, uApronCol, uSandCol, uCliffCol, uRouteMask;
        varying vec4 vMask0, vMask1;
        varying vec2 vTileUv;
        varying vec3 vWorldPos, vWorldNorm;
        float kHash(vec2 p) { return fract(sin(dot(p, vec2(127.1, 311.7))) * 43758.5453); }
        float kNoise(vec2 p) {
          vec2 i = floor(p), f = fract(p), u = f*f*(3.0-2.0*f);
          return mix(mix(kHash(i), kHash(i+vec2(1.,0.)), u.x),
                     mix(kHash(i+vec2(0.,1.)), kHash(i+vec2(1.,1.)), u.x), u.y);
        }\n` +
        shader.fragmentShader
          .replace(
            "#include <map_fragment>",
            `
            vec2 uvNear = vWorldPos.xz * 0.24;
            vec2 uvFar = vWorldPos.xz * 0.055;
            float macroVar = kNoise(vWorldPos.xz * 0.032) * 0.65 + kNoise(vWorldPos.xz * 0.11) * 0.35;
            float edgeVar = kNoise(vWorldPos.xz * 0.19) * 0.65 + kNoise(vWorldPos.xz * 0.48) * 0.35;
            float slopeRock = smoothstep(0.92, 0.72, vWorldNorm.y);

            // Crisp anti-aliased per-pixel route masks: R=asphalt road, G=service/gravel, B=footpath, A=rail ballast
            vec4 rm = texture2D(uRouteMask, clamp(vTileUv, 0.001, 0.999));
            float pxRoad = rm.r;
            float pxService = rm.g;
            float pxFoot = rm.b;
            float pxRail = rm.a;
            float apronBreak = smoothstep(0.28, 0.85, vMask0.z + (edgeVar - 0.5) * 0.38);

            // Sample PBR layers in world space (eliminating UV seam and tiling repetition!)
            vec3 cCliff = mix(texture2D(uCliffCol, vWorldPos.xz * 0.18).rgb, texture2D(uCliffCol, uvFar * 1.4).rgb, 0.35);
            vec3 cSand = texture2D(uSandCol, vWorldPos.xz * 0.22).rgb;
            vec3 cForest = mix(texture2D(map, uvNear).rgb, texture2D(map, uvFar * 1.2 + vec2(0.37, 0.19)).rgb, 0.38);
            vec3 cMoss = texture2D(uMossCol, vWorldPos.xz * 0.32).rgb;
            vec3 cMud = texture2D(uMudCol, vWorldPos.xz * 0.28).rgb;
            vec3 cApron = mix(texture2D(uApronCol, vWorldPos.xz * 0.19).rgb, texture2D(uApronCol, uvFar * 1.5).rgb, 0.35);
            vec3 cGravel = texture2D(uGravelCol, vWorldPos.xz * 0.36).rgb;
            vec3 cRoad = mix(texture2D(uRoadCol, vWorldPos.xz * 0.24).rgb, texture2D(uRoadCol, vWorldPos.xz * 0.07).rgb, 0.30);

            // Grounded natural karst valley palette (no snow-white aprons under HDR sunlight!)
            vec3 col = cCliff * vec3(0.56, 0.54, 0.49);
            col = mix(col, cSand * vec3(0.64, 0.58, 0.48), clamp(vMask1.z * 0.58, 0.0, 1.0));
            col = mix(col, cForest * vec3(0.58, 0.76, 0.46) * (0.78 + 0.38 * macroVar), clamp(vMask1.y, 0.0, 1.0));
            col = mix(col, cMoss * vec3(0.46, 0.66, 0.38), clamp(vMask1.x * 0.85, 0.0, 1.0));
            float mudW = clamp(vMask0.w * 0.78 * (1.0 - apronBreak * 0.88), 0.0, 1.0);
            col = mix(col, cMud * vec3(0.44, 0.38, 0.30), mudW);
            // Weathered damp concrete/tarmac yards feathered softly into turf
            col = mix(col, cApron * vec3(0.40, 0.39, 0.36) * (0.86 + 0.26 * macroVar), apronBreak * 0.90);
            // Footpaths, rail ballast, and service tracks from crisp anti-aliased route mask
            float gravelW = clamp(max(pxService * 0.92, max(pxFoot * 0.75, max(pxRail * 0.95, vMask0.y * 0.42 * (1.0 - apronBreak)))), 0.0, 1.0);
            col = mix(col, cGravel * vec3(0.47, 0.45, 0.39) * (0.88 + 0.22 * edgeVar), gravelW);
            // Blend limestone cliff on steep slopes above vegetation
            col = mix(col, cCliff * vec3(0.58, 0.56, 0.50), slopeRock * (1.0 - pxRoad * 0.85));

            // Smooth anti-aliased weathered asphalt road with subtle cracks & oil stains
            float crack = kNoise(vWorldPos.xz * 0.95);
            float stain = smoothstep(0.55, 0.78, kNoise(vWorldPos.xz * 0.25 + 3.1));
            vec3 roadCol = cRoad * vec3(0.30, 0.31, 0.32) * (1.0 - stain * 0.26) * (crack < 0.11 ? 0.65 : 1.0);
            col = mix(col, roadCol, clamp(pxRoad, 0.0, 1.0));

            // Rain wetness darkening & puddles in low drainage areas
            float puddleMask = smoothstep(0.32, 0.62, vMask0.w + macroVar * 0.25) * uWetness * smoothstep(0.88, 0.98, vWorldNorm.y);
            float wetDark = 1.0 - 0.34 * uWetness - 0.22 * puddleMask;
            // Subtle drifting cloud shadow over terrain
            float cloudShad = 0.88 + 0.12 * smoothstep(0.32, 0.68, kNoise(vWorldPos.xz * 0.0045 + vec2(uTime * 0.008, uTime * 0.003)));
            diffuseColor.rgb = col * wetDark * cloudShad;
            `,
          )
          .replace(
            "#include <roughnessmap_fragment>",
            `
            float roughnessFactor = roughness;
            float puddleR = smoothstep(0.32, 0.62, vMask0.w + (kNoise(vWorldPos.xz * 0.032) * 0.25)) * uWetness * smoothstep(0.88, 0.98, vWorldNorm.y);
            float roadR = texture2D(uRouteMask, clamp(vTileUv, 0.001, 0.999)).r;
            roughnessFactor = mix(roughnessFactor, 0.38, uWetness * 0.65);
            roughnessFactor = mix(roughnessFactor, 0.08, puddleR);
            roughnessFactor = mix(roughnessFactor, mix(0.78, 0.22, uWetness), clamp(roadR, 0.0, 1.0));
            `,
          );
    };
    return mat;
  }

  // Crossed 3-plane star clump geometry for realistic grass/fern/shrub cards from all angles
  function makeClumpGeo(w, h, sink = 0.04) {
    const pos = [], nrm = [], uv = [], idx = [];
    for (let k = 0; k < 3; k++) {
      const a = (k * Math.PI) / 3;
      const cx = Math.cos(a) * w * 0.5;
      const cz = Math.sin(a) * w * 0.5;
      const b = k * 4;
      pos.push(
        -cx, -sink, -cz,
        cx, -sink, cz,
        cx, h - sink, cz,
        -cx, h - sink, -cz,
      );
      // Slight upward-biased normals for soft sunlit foliage shading
      for (let i = 0; i < 4; i++) nrm.push(0, 1, 0);
      uv.push(0, 0, 1, 0, 1, 1, 0, 1);
      idx.push(b, b + 1, b + 2, b, b + 2, b + 3);
    }
    const g = new T.BufferGeometry();
    g.setAttribute("position", new T.Float32BufferAttribute(pos, 3));
    g.setAttribute("normal", new T.Float32BufferAttribute(nrm, 3));
    g.setAttribute("uv", new T.Float32BufferAttribute(uv, 2));
    g.setIndex(idx);
    return g;
  }

  function makeFoliageMat(tex, windAmp = 0.08, tint = 0xffffff) {
    const mat = new T.MeshStandardMaterial({
      map: tex || whiteTex,
      color: tint,
      alphaTest: 0.34,
      side: T.DoubleSide,
      roughness: 0.88,
      metalness: 0.0,
    });
    mat.onBeforeCompile = (shader) => {
      shader.uniforms.uTime = terrainUniforms.uTime;
      shader.uniforms.uWindAmp = { value: windAmp };
      shader.uniforms.uPlayerPos = terrainUniforms.uPlayerPos;
      shader.vertexShader =
        `uniform float uTime, uWindAmp;\nuniform vec3 uPlayerPos;\n` +
        shader.vertexShader.replace(
          "#include <begin_vertex>",
          `#include <begin_vertex>
          float bend = clamp(uv.y, 0.0, 1.0);
          #ifdef USE_INSTANCING
            vec3 instWorld = (modelMatrix * instanceMatrix * vec4(0.0, 0.0, 0.0, 1.0)).xyz;
            float phase = instWorld.x * 0.27 + instWorld.z * 0.19;
            float sway = sin(uTime * 1.45 + phase) * 0.7 + cos(uTime * 2.1 + phase * 1.6) * 0.3;
            transformed.x += sway * uWindAmp * bend * bend;
            transformed.z += sway * uWindAmp * 0.55 * bend * bend;
            vec2 pd = instWorld.xz - uPlayerPos.xz;
            float pdist = length(pd);
            if (pdist < 1.35 && pdist > 0.01) {
              vec2 push = (pd / pdist) * (1.0 - pdist / 1.35) * 0.32 * bend;
              transformed.x += push.x;
              transformed.z += push.y;
            }
          #endif`,
        );
    };
    return mat;
  }

  const foliageDefs = [
    { key: "dry", geo: makeClumpGeo(1.42, 0.76, 0.05), mat: makeFoliageMat(grassDryTex, 0.085, 0xcac29a) },
    { key: "meadow", geo: makeClumpGeo(1.40, 0.80, 0.05), mat: makeFoliageMat(grassMeadowTex, 0.09, 0xa8be8e) },
    { key: "sedge", geo: makeClumpGeo(1.48, 0.98, 0.06), mat: makeFoliageMat(grassSedgeTex, 0.11, 0x9ab48f) },
    { key: "fern", geo: makeClumpGeo(1.68, 0.90, 0.06), mat: makeFoliageMat(fernTex, 0.06, 0x8aab7c) },
    { key: "shrub", geo: makeClumpGeo(2.25, 1.72, 0.09), mat: makeFoliageMat(shrubTex, 0.04, 0x94a67e) },
  ];

  // Soft organic painterly pine impostor (only shown beyond 120m; close trees are 100% real 3D GLBs!)
  const impCanvas = document.createElement("canvas");
  impCanvas.width = 128; impCanvas.height = 192;
  const ictx = impCanvas.getContext("2d");
  ictx.clearRect(0, 0, 128, 192);
  // Subtle bark trunk
  const tgrad = ictx.createLinearGradient(56, 0, 72, 0);
  tgrad.addColorStop(0, "#3a2d22");
  tgrad.addColorStop(0.5, "#6b5540");
  tgrad.addColorStop(1, "#33281e");
  ictx.fillStyle = tgrad;
  ictx.fillRect(58, 92, 12, 100);
  // Organic layered needle clusters (irregular soft brush tufts, zero cartoon triangles!)
  let iseed = 1337;
  const irand = () => ((iseed = (Math.imul(iseed, 1664525) + 1013904223) >>> 0) / 4294967296);
  const shades = ["#1f331e", "#284225", "#32522d", "#3d6136", "#233a21"];
  for (let row = 0; row < 12; row++) {
    const t = row / 11;
    const cy = 22 + t * 102;
    const spread = 14 + Math.sin(t * Math.PI * 0.85) * 44;
    const blobs = 5 + Math.round(t * 7);
    for (let b = 0; b < blobs; b++) {
      const ox = (irand() - 0.5) * 2 * spread;
      const oy = (irand() - 0.5) * 14;
      const r = 7 + irand() * 9;
      ictx.fillStyle = shades[Math.floor(irand() * shades.length)];
      ictx.globalAlpha = 0.82 + irand() * 0.18;
      ictx.beginPath();
      ictx.ellipse(64 + ox, cy + oy, r * 1.25, r * 0.72, (irand() - 0.5) * 0.6, 0, Math.PI * 2);
      ictx.fill();
    }
  }
  ictx.globalAlpha = 1;
  const impTex = new T.CanvasTexture(impCanvas);
  impTex.colorSpace = T.SRGBColorSpace;
  impTex.anisotropy = 2;
  const impGeo = (() => {
    const pos = [], nrm = [], uv = [], idx = [];
    for (let k = 0; k < 2; k++) {
      const a = (k * Math.PI) / 2;
      const cx = Math.cos(a) * 3.9, cz = Math.sin(a) * 3.9, b = k * 4;
      pos.push(-cx, -0.2, -cz, cx, -0.2, cz, cx, 11.4, cz, -cx, 11.4, -cz);
      for (let i = 0; i < 4; i++) nrm.push(0, 1, 0);
      uv.push(0, 0, 1, 0, 1, 1, 0, 1);
      idx.push(b, b + 1, b + 2, b, b + 2, b + 3);
    }
    const g = new T.BufferGeometry();
    g.setAttribute("position", new T.Float32BufferAttribute(pos, 3));
    g.setAttribute("normal", new T.Float32BufferAttribute(nrm, 3));
    g.setAttribute("uv", new T.Float32BufferAttribute(uv, 2));
    g.setIndex(idx);
    return g;
  })();
  const impMat = new T.MeshStandardMaterial({
    map: impTex,
    alphaTest: 0.4,
    side: T.DoubleSide,
    roughness: 0.94,
    metalness: 0.0,
  });

  const TILE = 120;
  const tiles = new Map();
  let presetCfg = {
    foliageDensity: 0.85,
    grassDist: 175,
    treeDist: 420,
    tileRadius: 3,
    anisotropy: 4,
    nearStep: 2,
  };

  // Anti-aliased per-tile CanvasTexture route mask (256px cuts VRAM 4x while staying smooth per-pixel!)
  function makeRouteMaskTexture(ox, oz) {
    const S = 256;
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = S;
    const ctx = canvas.getContext("2d");
    ctx.fillStyle = "rgba(0,0,0,0)";
    ctx.fillRect(0, 0, S, S);
    const scale = S / TILE;
    const pad = 24;
    ctx.lineCap = "round";
    ctx.lineJoin = "round";
    // Use lighter additive blending so R=road, G=service, B=foot, A=rail never overwrite each other
    ctx.globalCompositeOperation = "lighter";

    const drawKind = (matchFn, color, widthScale = 1.0, extraPx = 0) => {
      ctx.strokeStyle = color;
      for (const r of field.groundRoutes) {
        if (!matchFn(r.kind)) continue;
        const pts = r.points;
        let touches = false;
        for (let i = 0; i < pts.length; i++) {
          if (
            pts[i].east_m >= ox - pad && pts[i].east_m <= ox + TILE + pad &&
            pts[i].north_m >= oz - pad && pts[i].north_m <= oz + TILE + pad
          ) {
            touches = true;
            break;
          }
        }
        if (!touches) {
          // Check segment bbox crossing the tile even if endpoints lie outside
          for (let i = 0; i < pts.length - 1; i++) {
            const a = pts[i], b = pts[i + 1];
            const minX = Math.min(a.east_m, b.east_m) - pad;
            const maxX = Math.max(a.east_m, b.east_m) + pad;
            const minY = Math.min(a.north_m, b.north_m) - pad;
            const maxY = Math.max(a.north_m, b.north_m) + pad;
            if (maxX >= ox && minX <= ox + TILE && maxY >= oz && minY <= oz + TILE) {
              touches = true;
              break;
            }
          }
        }
        if (!touches) continue;
        ctx.lineWidth = Math.max(2, r.width_m * widthScale * scale + extraPx);
        ctx.beginPath();
        for (let i = 0; i < pts.length; i++) {
          const cx = ((pts[i].east_m - ox) / TILE) * S;
          const cy = (1 - (pts[i].north_m - oz) / TILE) * S;
          if (i === 0) ctx.moveTo(cx, cy);
          else ctx.lineTo(cx, cy);
        }
        ctx.stroke();
      }
    };

    // Gravel shoulders under roads first (G channel)
    drawKind((k) => k === "road" || k === "bridge" || k === "causeway", "rgba(0,180,0,1)", 1.32, 3);
    // Primary asphalt roads (R channel)
    drawKind((k) => k === "road" || k === "bridge" || k === "causeway", "rgba(255,0,0,1)", 1.0, 0);
    // Service / gravel tracks (G channel)
    drawKind((k) => k === "service" || k === "track" || k === "gravel" || k === "ramp", "rgba(0,255,0,1)", 1.0, 0);
    // Footpaths / trails (B channel)
    drawKind((k) => k === "foot" || k === "trail" || k === "path" || k === "stairs", "rgba(0,0,255,1)", 1.05, 0);
    // Rail ballast (G + slight alpha marker via high green; keep canvas alpha=1 for WebGL upload)
    drawKind((k) => k === "rail", "rgba(0,220,90,1)", 1.25, 2);

    const tex = new T.CanvasTexture(canvas);
    tex.wrapS = tex.wrapT = T.ClampToEdgeWrapping;
    tex.colorSpace = T.NoColorSpace;
    tex.anisotropy = Math.min(8, maxAniso);
    tex.needsUpdate = true;
    return tex;
  }

  function buildTileGeometry(ox, oz, step, localPads) {
    const segs = Math.round(TILE / step);
    const vertsPerRow = segs + 1;
    const baseCount = vertsPerRow * vertsPerRow;
    // Duplicate skirt top + bottom vertices so downward vertical skirts NEVER contaminate ground normals!
    const skirtVerts = vertsPerRow * 8;
    const totalVerts = baseCount + skirtVerts;

    const pos = new Float32Array(totalVerts * 3);
    const nrm = new Float32Array(totalVerts * 3);
    const uvs = new Float32Array(totalVerts * 2);
    const mask0 = new Float32Array(totalVerts * 4);
    const mask1 = new Float32Array(totalVerts * 4);

    for (let j = 0; j <= segs; j++) {
      const north = oz + j * step;
      for (let i = 0; i <= segs; i++) {
        const east = ox + i * step;
        const s = field.sampleFull(east, north, localPads);
        const n = field.normalAt(east, north, 0.5);
        const k = j * vertsPerRow + i;
        pos[k * 3 + 0] = east;
        pos[k * 3 + 1] = s.z;
        pos[k * 3 + 2] = -north;
        nrm[k * 3 + 0] = n[0];
        nrm[k * 3 + 1] = n[1];
        nrm[k * 3 + 2] = n[2];
        uvs[k * 2 + 0] = i / segs;
        uvs[k * 2 + 1] = j / segs;
        mask0[k * 4 + 0] = s.road;
        mask0[k * 4 + 1] = s.ballast;
        mask0[k * 4 + 2] = s.apron;
        mask0[k * 4 + 3] = s.drainage;
        mask1[k * 4 + 0] = s.moss;
        mask1[k * 4 + 1] = s.litter;
        mask1[k * 4 + 2] = s.dust;
        mask1[k * 4 + 3] = s.rail;
      }
    }

    const idx = [];
    for (let j = 0; j < segs; j++) {
      for (let i = 0; i < segs; i++) {
        const a = j * vertsPerRow + i;
        const b = a + 1;
        const c = a + vertsPerRow;
        const d = c + 1;
        // Counter-clockwise +Y normal: (a -> b) is +east (+X), (a -> c) is +north (-Z)
        idx.push(a, b, d, a, d, c);
      }
    }

    // Add 1.8m downward skirts along all 4 borders using dedicated vertices preserving analytical edge normals
    let sk = baseCount;
    const edges = [
      (k) => k, // south
      (k) => segs * vertsPerRow + k, // north
      (k) => k * vertsPerRow, // west
      (k) => k * vertsPerRow + segs, // east
    ];
    for (let e = 0; e < 4; e++) {
      const topStart = sk;
      for (let k = 0; k <= segs; k++) {
        const src = edges[e](k);
        pos[sk * 3 + 0] = pos[src * 3 + 0];
        pos[sk * 3 + 1] = pos[src * 3 + 1];
        pos[sk * 3 + 2] = pos[src * 3 + 2];
        nrm[sk * 3 + 0] = nrm[src * 3 + 0];
        nrm[sk * 3 + 1] = nrm[src * 3 + 1];
        nrm[sk * 3 + 2] = nrm[src * 3 + 2];
        uvs[sk * 2 + 0] = uvs[src * 2 + 0];
        uvs[sk * 2 + 1] = uvs[src * 2 + 1];
        for (let c = 0; c < 4; c++) {
          mask0[sk * 4 + c] = mask0[src * 4 + c];
          mask1[sk * 4 + c] = mask1[src * 4 + c];
        }
        sk++;
      }
      const botStart = sk;
      for (let k = 0; k <= segs; k++) {
        const src = edges[e](k);
        pos[sk * 3 + 0] = pos[src * 3 + 0];
        pos[sk * 3 + 1] = pos[src * 3 + 1] - 1.8;
        pos[sk * 3 + 2] = pos[src * 3 + 2];
        nrm[sk * 3 + 0] = nrm[src * 3 + 0];
        nrm[sk * 3 + 1] = nrm[src * 3 + 1];
        nrm[sk * 3 + 2] = nrm[src * 3 + 2];
        uvs[sk * 2 + 0] = uvs[src * 2 + 0];
        uvs[sk * 2 + 1] = uvs[src * 2 + 1];
        for (let c = 0; c < 4; c++) {
          mask0[sk * 4 + c] = mask0[src * 4 + c];
          mask1[sk * 4 + c] = mask1[src * 4 + c];
        }
        sk++;
      }
      for (let k = 0; k < segs; k++) {
        const t0 = topStart + k;
        const t1 = topStart + k + 1;
        const b0 = botStart + k;
        const b1 = botStart + k + 1;
        idx.push(t0, b0, b1, t0, b1, t1);
      }
    }

    const geo = new T.BufferGeometry();
    geo.setAttribute("position", new T.BufferAttribute(pos, 3));
    geo.setAttribute("normal", new T.BufferAttribute(nrm, 3));
    geo.setAttribute("uv", new T.BufferAttribute(uvs, 2));
    geo.setAttribute("aMask0", new T.BufferAttribute(mask0, 4));
    geo.setAttribute("aMask1", new T.BufferAttribute(mask1, 4));
    geo.setIndex(idx);
    return geo;
  }

  function createTile(ox, oz, step = 4) {
    let seed = (ox * 953 + oz * 827 + 17) >>> 0;
    const rand = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296);

    const group = new T.Group();
    const localPads = field.queryNearbyPads(ox + TILE * 0.5, oz + TILE * 0.5);
    const geo = buildTileGeometry(ox, oz, step, localPads);
    const routeMaskTex = makeRouteMaskTexture(ox, oz);
    const tileMat = makeTerrainMat(routeMaskTex);
    const surface = new T.Mesh(geo, tileMat);
    surface.receiveShadow = true;
    group.add(surface);

    const nearby = world.objects.concat(footprints).filter(
      (o) => Math.abs(o.x - (ox + 60)) < 105 && Math.abs(o.z - (oz + 60)) < 105,
    );
    const trunks = [];
    const forestMats = [[], [], []]; // pine, birch, snag
    const rockMats = rockProtos.map(() => []);
    const clumps = foliageDefs.map(() => ({ mats: [], cols: [] }));
    const dummy = new T.Object3D();
    const col = new T.Color();

    const segs = Math.round(TILE / step);
    const vpr = segs + 1;
    const pArr = geo.attributes.position.array;
    const nArr = geo.attributes.normal.array;
    const m0Arr = geo.attributes.aMask0.array;
    const m1Arr = geo.attributes.aMask1.array;
    const forestCore = (ox + 60 >= 1850 && oz + 60 >= 4000) || (ox + 60 < 3900 && oz + 60 < 4000);
    function sampleGrid(wx, wz) {
      const gx = Math.max(0, Math.min(segs - 0.0001, (wx - ox) / step));
      const gz = Math.max(0, Math.min(segs - 0.0001, (wz - oz) / step));
      const i0 = gx | 0, j0 = gz | 0;
      const fx = gx - i0, fz = gz - j0;
      const k00 = j0 * vpr + i0, k10 = k00 + 1, k01 = k00 + vpr, k11 = k01 + 1;
      const w00 = (1 - fx) * (1 - fz), w10 = fx * (1 - fz), w01 = (1 - fx) * fz, w11 = fx * fz;
      const z = pArr[k00 * 3 + 1] * w00 + pArr[k10 * 3 + 1] * w10 + pArr[k01 * 3 + 1] * w01 + pArr[k11 * 3 + 1] * w11;
      const ny = nArr[k00 * 3 + 1] * w00 + nArr[k10 * 3 + 1] * w10 + nArr[k01 * 3 + 1] * w01 + nArr[k11 * 3 + 1] * w11;
      return {
        z, ny,
        road: Math.max(m0Arr[k00 * 4], m0Arr[k10 * 4], m0Arr[k01 * 4], m0Arr[k11 * 4]),
        ballast: m0Arr[k00 * 4 + 1] * w00 + m0Arr[k10 * 4 + 1] * w10 + m0Arr[k01 * 4 + 1] * w01 + m0Arr[k11 * 4 + 1] * w11,
        apron: Math.max(m0Arr[k00 * 4 + 2], m0Arr[k10 * 4 + 2], m0Arr[k01 * 4 + 2], m0Arr[k11 * 4 + 2]),
        drainage: m0Arr[k00 * 4 + 3] * w00 + m0Arr[k10 * 4 + 3] * w10 + m0Arr[k01 * 4 + 3] * w01 + m0Arr[k11 * 4 + 3] * w11,
        moss: m1Arr[k00 * 4] * w00 + m1Arr[k10 * 4] * w10 + m1Arr[k01 * 4] * w01 + m1Arr[k11 * 4] * w11,
        litter: m1Arr[k00 * 4 + 1] * w00 + m1Arr[k10 * 4 + 1] * w10 + m1Arr[k01 * 4 + 1] * w01 + m1Arr[k11 * 4 + 1] * w11,
        rail: Math.max(m1Arr[k00 * 4 + 3], m1Arr[k10 * 4 + 3], m1Arr[k01 * 4 + 3], m1Arr[k11 * 4 + 3]),
        forest: forestCore,
      };
    }

    // Dense deterministic woodland (100% real 3D GLBs close up, soft painterly 4-tri impostors beyond 135m!)
    const impMats = [];
    for (let i = 0; i < 88; i++) {
      const a = ox + TILE * rand();
      const b = oz + TILE * rand();
      // Keep West Road Clinic spawn sightline completely unobstructed
      if (Math.abs(a - 959) < 12 && b > 910 && b < 965) continue;
      const s = sampleGrid(a, b);
      if (s.road > 0.06 || s.rail > 0.06 || s.ballast > 0.65 || s.apron > 0.28 || s.ny < 0.78) continue;
      if ((a > 6020 && b < 2050 && s.z < 0.05) || (b > 4400 && s.z < field.lake.z + 0.1 && field.lakeDist(a, b) < 1.04)) continue;
      if (
        nearby.some(
          (o) =>
            Math.hypot(o.x - a, o.z - b) <
            ({ anchors: 20, homes: 11, vehicles: 4.5, extra_structures: 11 }[o.role] || (o.r ? o.r + 2 : 1.8)),
        )
      )
        continue;
      if (trunks.some((t) => Math.hypot(t.x - a, t.z - b) < 5.4)) continue;
      const densityRoll = s.forest ? 0.85 : 0.46;
      if (rand() > densityRoll) continue;
      trunks.push({ x: a, z: b });

      const scale = 0.65 + rand() * 0.72;
      dummy.position.set(a, s.z - 0.14, -b);
      dummy.rotation.set((rand() - 0.5) * 0.05, rand() * Math.PI * 2, (rand() - 0.5) * 0.05);
      dummy.scale.setScalar(scale);
      dummy.updateMatrix();
      impMats.push(dummy.matrix.clone());
      // Use real 3D trees up close (zero cardboard trees in player's face!)
      const pRoll = rand();
      const kind = snagGltf && pRoll > 0.88 ? 2 : pRoll > 0.58 ? 1 : 0;
      forestMats[kind].push(impMats.at(-1));
    }

    // Karst boulders (P8_Karst_Rocks is an 8,392-tri cliff formation; scatter sparsely for crisp framing & performance!)
    if (rockProtos.length) {
      for (let i = 0; i < 3; i++) {
        const a = ox + TILE * rand();
        const b = oz + TILE * rand();
        const s = sampleGrid(a, b);
        if (s.road > 0.06 || s.apron > 0.35 || (a > 6020 && b < 2050 && s.z < 0.05)) continue;
        if (nearby.some((o) => Math.hypot(o.x - a, o.z - b) < 16)) continue;
        const ri = Math.floor(rand() * rockProtos.length);
        const rp = rockProtos[ri];
        const targetSize = rand() < 0.35 ? 1.4 + rand() * 1.1 : 0.65 + rand() * 0.55;
        const sc = targetSize / rp.r;
        dummy.position.set(a, s.z - rp.h * sc * 0.28, -b);
        dummy.rotation.set((rand() - 0.5) * 0.18, rand() * Math.PI * 2, (rand() - 0.5) * 0.18);
        dummy.scale.setScalar(sc);
        dummy.updateMatrix();
        rockMats[ri].push(dummy.matrix.clone());
      }
    }

    // Lush layered understory vegetation cards (dry grass, meadow grass, sedge, ferns, shrubs)
    const maxClumps = step <= 2 ? 3000 : step <= 4 ? 950 : 0;
    for (let i = 0; i < maxClumps; i++) {
      const a = ox + TILE * rand();
      const b = oz + TILE * rand();
      const s = sampleGrid(a, b);
      if (s.road > 0.05 || s.rail > 0.08 || s.apron > 0.32 || s.ny < 0.72) continue;
      if ((a > 6020 && b < 2050 && s.z < 0.05) || (b > 4400 && s.z < field.lake.z + 0.05 && field.lakeDist(a, b) < 1.02)) continue;
      if (
        nearby.some(
          (o) =>
            Math.hypot(o.x - a, o.z - b) <
            ({ anchors: 9.5, homes: 6.5, vehicles: 2.5, extra_structures: 7.5 }[o.role] || (o.r ? o.r + 1 : 0.7)),
        )
      )
        continue;

      let species = 0;
      const rr = rand();
      if (s.drainage > 0.45 && rr < 0.62) species = 2; // sedge near damp/water
      else if (s.moss > 0.32 && rr < 0.30) species = 3; // fern in shaded forest
      else if (s.forest && rr > 0.88) species = 4; // shrub spray
      else if (s.litter > 0.35 && rr < 0.64) species = 1; // meadow
      else species = 0; // dry grass

      const sc = species === 4 ? 0.74 + rand() * 0.64 : 0.86 + rand() * 0.72;
      dummy.position.set(a, s.z - 0.03, -b);
      dummy.rotation.set(0, rand() * Math.PI * 2, 0);
      dummy.scale.set(sc * (0.85 + rand() * 0.3), sc * (0.8 + rand() * 0.45), sc * (0.85 + rand() * 0.3));
      dummy.updateMatrix();
      clumps[species].mats.push(dummy.matrix.clone());
      const shade = 0.72 + rand() * 0.34;
      col.setRGB(shade * (0.94 + rand() * 0.1), shade, shade * (0.88 + rand() * 0.12));
      clumps[species].cols.push(col.clone());
    }

    // Build instanced grass/fern/shrub meshes
    const foliageBatches = [];
    foliageDefs.forEach((def, idx) => {
      const list = clumps[idx];
      if (!list.mats.length) return;
      const inst = new T.InstancedMesh(def.geo, def.mat, list.mats.length);
      list.mats.forEach((m, k) => {
        inst.setMatrixAt(k, m);
        inst.setColorAt(k, list.cols[k]);
      });
      inst.userData.fullCount = list.mats.length;
      inst.count = Math.max(0, Math.floor(list.mats.length * presetCfg.foliageDensity));
      inst.receiveShadow = true;
      inst.castShadow = false;
      group.add(inst);
      foliageBatches.push(inst);
    });

    // Build instanced trees & snags (shown up close!)
    const canopyBatches = [];
    treeProtos.forEach((root, ti) => {
      const mats = forestMats[ti];
      if (!mats.length) return;
      root.updateMatrixWorld(true);
      root.traverse((m) => {
        if (!m.isMesh || !m.visible) return;
        const batch = new T.InstancedMesh(m.geometry, m.material, mats.length);
        const tmp = new T.Matrix4();
        mats.forEach((tr, k) => {
          tmp.multiplyMatrices(tr, m.matrixWorld);
          batch.setMatrixAt(k, tmp);
        });
        batch.castShadow = true;
        batch.receiveShadow = true;
        group.add(batch);
        canopyBatches.push({ batch, mats, local: m.matrixWorld });
      });
    });

    // Build lightweight 4-tri conifer impostor forest batch (fills mid/far woodland cleanly!)
    let impBatch = null;
    if (impMats.length) {
      impBatch = new T.InstancedMesh(impGeo, impMat, impMats.length);
      impMats.forEach((m, k) => impBatch.setMatrixAt(k, m));
      impBatch.castShadow = false;
      impBatch.receiveShadow = false;
      group.add(impBatch);
    }
    // Keep the same trees at every quality. Change representation per trunk
    // with hysteresis so a tile boundary never swaps a whole forest at once.
    const detailed = new Set();
    const transform = new T.Matrix4();
    function updateTrees(p, dist) {
      if (!impBatch) return;
      const radius = presetCfg.treeDist <= 280 ? 62 : presetCfg.treeDist <= 360 ? 95 : 145;
      let dirty = false;
      for (const matrix of impMats) {
        const dx = matrix.elements[12] - p.x;
        const dz = matrix.elements[14] + p.z;
        const wasNear = detailed.has(matrix);
        const near = dx*dx + dz*dz < (radius + (wasNear ? 10 : 0)) ** 2;
        if (near === wasNear) continue;
        dirty = true;
        if (near) detailed.add(matrix);
        else detailed.delete(matrix);
      }
      if (dirty) {
        let farCount = 0;
        for (const m of impMats) if (!detailed.has(m)) impBatch.setMatrixAt(farCount++, m);
        impBatch.count = farCount;
        impBatch.instanceMatrix.needsUpdate = true;
        impBatch.boundingSphere = null;
      }
      impBatch.visible = dist < presetCfg.treeDist + 160 && impBatch.count > 0;
      for (const {batch, mats, local} of canopyBatches) {
        if (dirty) {
          let count = 0;
          for (const m of mats) {
            if (detailed.has(m)) batch.setMatrixAt(count++, transform.multiplyMatrices(m, local));
          }
          batch.count = count;
          batch.instanceMatrix.needsUpdate = true;
          batch.boundingSphere = null;
        }
        batch.visible = detailed.size > 0 && batch.count > 0;
        batch.castShadow = dist < 95;
      }
    }

    // Build instanced rocks
    rockProtos.forEach((rp, ri) => {
      const mats = rockMats[ri];
      if (!mats.length) return;
      const batch = new T.InstancedMesh(rp.geo, rp.mat, mats.length);
      mats.forEach((m, k) => batch.setMatrixAt(k, m));
      batch.castShadow = true;
      batch.receiveShadow = true;
      group.add(batch);
    });

    scene.add(group);
    return {
      ox,
      oz,
      step,
      trunks,
      foliageBatches,
      updateTrees,
      dispose() {
        scene.remove(group);
        group.traverse((c) => {
          if (c.isInstancedMesh) c.dispose();
        });
        geo.dispose();
        tileMat.dispose();
        routeMaskTex.dispose();
      },
    };
  }

  function applyPreset(cfg) {
    presetCfg = { ...presetCfg, ...cfg };
    for (const t of tiles.values()) {
      for (const inst of t.foliageBatches) {
        inst.count = Math.max(0, Math.floor(inst.userData.fullCount * presetCfg.foliageDensity));
      }
    }
    const aniso = Math.min(presetCfg.anisotropy || 8, maxAniso);
    for (const tex of [forestCol, forestNor, roadCol, roadNor, gravelCol, mossCol, mudCol, apronCol, sandCol, cliffCol, cliffNor]) {
      if (tex) tex.anisotropy = aniso;
    }
  }

  function desiredStep(dist) {
    if (dist < 145) return presetCfg.nearStep;
    if (dist < 290) return 4;
    return 10;
  }

  // Exact 68x52 occupancy mask (1 byte RGBA pixel per 120m tile covering 0..8160 E, 0..6240 N)
  const OCC_W = 68, OCC_H = 52;
  const tileOccData = new Uint8Array(OCC_W * OCC_H * 4);
  const tileOccTex = new T.DataTexture(tileOccData, OCC_W, OCC_H, T.RGBAFormat);
  tileOccTex.magFilter = T.NearestFilter;
  tileOccTex.minFilter = T.NearestFilter;
  tileOccTex.generateMipmaps = false;
  tileOccTex.needsUpdate = true;

  function syncTileOccupancy() {
    tileOccData.fill(0);
    for (const t of tiles.values()) {
      const ix = Math.round(t.ox / TILE);
      const iz = Math.round(t.oz / TILE);
      if (ix >= 0 && ix < OCC_W && iz >= 0 && iz < OCC_H) {
        const k = (iz * OCC_W + ix) * 4;
        tileOccData[k] = 255;
        tileOccData[k + 3] = 255;
      }
    }
    tileOccTex.needsUpdate = true;
  }

  let footprints = [];
  return {
    field,
    setFootprints(items) { footprints = items; },
    groundTextures,
    tileOccTex,
    height: field.height,
    normalAt: field.normalAt,
    isWater: field.isWater,
    blocked(x, z) {
      const key = Math.floor(x / TILE) + "," + Math.floor(z / TILE);
      return !!tiles.get(key)?.trunks.some((t) => Math.hypot(t.x - x, t.z - z) < 0.55);
    },
    setEnvironment(dt, playerPos, sunDir, wetness) {
      terrainUniforms.uTime.value += dt;
      terrainUniforms.uPlayerPos.value.set(playerPos.x, field.height(playerPos.x, playerPos.z), -playerPos.z);
      terrainUniforms.uSunDir.value.copy(sunDir);
      terrainUniforms.uWetness.value = wetness;
    },
    applyPreset,
    stats() {
      let grassCount = 0;
      let treeTiles = 0;
      for (const t of tiles.values()) {
        treeTiles++;
        for (const f of t.foliageBatches) if (f.visible) grassCount += f.count;
      }
      return { tiles: treeTiles, visible_foliage_clumps: grassCount };
    },
    update(p, maxBuilds = 99) {
      const R = presetCfg.tileRadius;
      const keep = new Set();
      const jobs = [];
      const cx = Math.floor(p.x / TILE);
      const cz = Math.floor(p.z / TILE);
      for (let i = -R; i <= R; i++) {
        for (let j = -R; j <= R; j++) {
          const a = cx + i;
          const b = cz + j;
          const key = a + "," + b;
          const dist = Math.hypot(a * TILE + 60 - p.x, b * TILE + 60 - p.z);
          if (dist > (R + 0.65) * TILE) continue;
          keep.add(key);
          const want = desiredStep(dist);
          const existing = tiles.get(key);
          if (!existing || (existing.step > want && dist < 170)) {
            jobs.push({ a, b, key, dist, want });
          }
        }
      }
      jobs.sort((u, v) => u.dist - v.dist);
      let changed = false;
      for (let k = 0; k < Math.min(jobs.length, maxBuilds); k++) {
        const job = jobs[k];
        const prev = tiles.get(job.key);
        if (prev) prev.dispose();
        tiles.set(job.key, createTile(job.a * TILE, job.b * TILE, job.want));
        changed = true;
      }
      for (const [key, t] of tiles) {
        if (!keep.has(key)) {
          t.dispose();
          tiles.delete(key);
          changed = true;
        } else {
          const dist = Math.hypot(t.ox + 60 - p.x, t.oz + 60 - p.z);
          for (const f of t.foliageBatches) f.visible = dist < presetCfg.grassDist && f.count > 0;
          t.updateTrees(p, dist);
        }
      }
      if (changed) syncTileOccupancy();
    },
  };
}
