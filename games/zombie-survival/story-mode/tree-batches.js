/**
 * Per-species instanced tree/rock batching in 32 m spatial cells with alpha-tested
 * crown-atlas impostors and 8 m LOD hysteresis.
 *
 * Invariant: While a tree/rock collider is within active view range, it belongs to
 * either the detailed 32 m instanced batch OR the impostor batch — never neither.
 */

export const TREE_CELL_SIZE_M = 32;
export const TREE_HYSTERESIS_M = 8;

export function treeCellKey(x, z) {
  return `${Math.floor(x / TREE_CELL_SIZE_M)},${Math.floor(z / TREE_CELL_SIZE_M)}`;
}

/**
 * Pure LOD state transition with hysteresis (testable in Node without WebGL).
 * States: 'hidden' | 'impostor' | 'detail'.
 */
export function nextTreeLod(prevLod, distSq, detailRadius, impostorRadius, hysteresis = TREE_HYSTERESIS_M) {
  const detailIn = detailRadius * detailRadius;
  const detailOut = (detailRadius + hysteresis) * (detailRadius + hysteresis);
  const impIn = impostorRadius * impostorRadius;
  const impOut = (impostorRadius + hysteresis) * (impostorRadius + hysteresis);

  if (prevLod === 'detail') {
    if (distSq <= detailOut) return 'detail';
    if (distSq <= impOut) return 'impostor';
    return 'hidden';
  }
  if (prevLod === 'impostor') {
    if (distSq <= detailIn) return 'detail';
    if (distSq <= impOut) return 'impostor';
    return 'hidden';
  }
  if (distSq <= detailIn) return 'detail';
  if (distSq <= impIn) return 'impostor';
  return 'hidden';
}

/**
 * Generate a shared RGBA alpha-tested crown atlas (left half: Scots pine, right half: birch)
 * on a Canvas when running in a browser, or fall back to null in headless Node.
 * Matches silhouette, trunk base, and natural needle/leaf clusters instead of triangular cones.
 */
export function createCrownAtlasTexture(T, bakedTexture = null) {
  if (bakedTexture) {
    bakedTexture.colorSpace = T.SRGBColorSpace;
    bakedTexture.anisotropy = 4;
    bakedTexture.needsUpdate = true;
    return bakedTexture;
  }
  if (typeof document === 'undefined') return null;
  const W = 256;
  const H = 256;
  const canvas = document.createElement('canvas');
  canvas.width = W;
  canvas.height = H;
  const ctx = canvas.getContext('2d');
  ctx.clearRect(0, 0, W, H);

  // Deterministic pseudo-random helper so silhouettes are identical across runs.
  let seed = 1337;
  const rand = () => ((seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296);

  // Left half (0..127): Scots Pine — bark trunk + layered irregular needle tufts.
  ctx.fillStyle = '#5c412d';
  ctx.fillRect(59, 98, 10, 158);
  ctx.fillStyle = '#47301f';
  ctx.fillRect(64, 98, 5, 158);
  const pineClusters = [
    [64, 52, 28, 22], [44, 72, 24, 18], [84, 74, 24, 18],
    [36, 102, 28, 20], [92, 100, 26, 20], [64, 88, 34, 22],
    [48, 126, 24, 17], [82, 128, 24, 17], [64, 118, 30, 18],
    [64, 34, 18, 14],
  ];
  for (const [cx, cy, rx, ry] of pineClusters) {
    for (let i = 0; i < 24; i++) {
      const a = rand() * Math.PI * 2;
      const r = Math.sqrt(rand());
      const x = cx + Math.cos(a) * rx * r;
      const y = cy + Math.sin(a) * ry * r;
      const rad = 5 + rand() * 8;
      const shade = 0.72 + (1 - y / 160) * 0.35 + (rand() - 0.5) * 0.14;
      ctx.fillStyle = `rgb(${Math.round(48 * shade)},${Math.round(78 * shade)},${Math.round(46 * shade)})`;
      ctx.beginPath();
      ctx.ellipse(x, y, rad * 1.15, rad * 0.72, (rand() - 0.5) * 0.8, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  // Right half (128..255): Silver Birch — pale banded trunk + airy rounded crown.
  ctx.fillStyle = '#d4cec2';
  ctx.fillRect(188, 118, 8, 138);
  ctx.fillStyle = '#33302b';
  for (let y = 132; y < 248; y += 14) {
    ctx.fillRect(188, y, 4 + rand() * 4, 2 + rand() * 2);
  }
  const birchClusters = [
    [192, 68, 34, 30], [168, 92, 24, 24], [216, 92, 24, 24],
    [176, 122, 22, 20], [208, 120, 22, 20], [192, 48, 22, 20],
  ];
  for (const [cx, cy, rx, ry] of birchClusters) {
    for (let i = 0; i < 28; i++) {
      const a = rand() * Math.PI * 2;
      const r = Math.sqrt(rand());
      const x = cx + Math.cos(a) * rx * r;
      const y = cy + Math.sin(a) * ry * r;
      const rad = 4.5 + rand() * 7;
      const shade = 0.78 + (1 - y / 170) * 0.28 + (rand() - 0.5) * 0.16;
      ctx.fillStyle = `rgb(${Math.round(92 * shade)},${Math.round(124 * shade)},${Math.round(62 * shade)})`;
      ctx.beginPath();
      ctx.arc(x, y, rad, 0, Math.PI * 2);
      ctx.fill();
    }
  }

  const tex = new T.CanvasTexture(canvas);
  tex.colorSpace = T.SRGBColorSpace;
  tex.minFilter = T.LinearMipmapLinearFilter;
  tex.magFilter = T.LinearFilter;
  tex.anisotropy = 4;
  tex.needsUpdate = true;
  return tex;
}

/**
 * Extract shared geometry+material prototypes per mesh inside a loaded species GLB.
 * Preserves each child mesh's local transform so trunk and canopy stay aligned.
 */
function extractSpeciesParts(T, model) {
  const parts = [];
  model.updateMatrixWorld(true);
  model.traverse((node) => {
    if (!node.isMesh || node.name.startsWith('COL_') || node.name.startsWith('UCX_')) return;
    const mat = node.material;
    parts.push({
      geometry: node.geometry,
      material: mat,
      localMatrix: node.matrixWorld.clone(),
      castShadow: true,
      receiveShadow: true,
    });
  });
  return parts;
}

/**
 * Build crossed alpha-tested billboard card geometry covering one half of the crown atlas.
 */
function createImpostorCardGeo(T, uStart, uEnd, width, height) {
  const positions = [];
  const normals = [];
  const uvs = [];
  const indices = [];
  // Two crossed vertical quads anchored at y=0 (trunk base) so silhouettes never collapse edge-on.
  for (let p = 0; p < 2; p++) {
    const yaw = p * (Math.PI / 2);
    const c = Math.cos(yaw);
    const s = Math.sin(yaw);
    const hw = width * 0.5;
    const base = positions.length / 3;
    positions.push(-hw * c, 0, -hw * s, hw * c, 0, hw * s, hw * c, height, hw * s, -hw * c, height, -hw * s);
    const ny = 0.25 / Math.hypot(1, 0.25);
    const nHoriz = 1 / Math.hypot(1, 0.25);
    for (let i = 0; i < 4; i++) normals.push(-s * nHoriz, ny, c * nHoriz);
    uvs.push(uStart, 0, uEnd, 0, uEnd, 1, uStart, 1);
    indices.push(base, base + 1, base + 2, base, base + 2, base + 3);
  }
  const geo = new T.BufferGeometry();
  geo.setAttribute('position', new T.Float32BufferAttribute(positions, 3));
  geo.setAttribute('normal', new T.Float32BufferAttribute(normals, 3));
  geo.setAttribute('uv', new T.Float32BufferAttribute(uvs, 2));
  geo.setIndex(indices);
  geo.computeBoundingSphere();
  return geo;
}

export function createTreeBatches(T, scene, world, art, { low = true, bakedCrownAtlas = null } = {}) {
  const detailRadius = low ? 65 : 135;
  const impostorRadius = low ? 190 : 320;
  const windTime={value:0};
  const crowns=new Set();
  const speciesNames = ['pine', 'birch', 'rocks'];
  const prototypes = {};
  const speciesHeight = {};

  for (const name of speciesNames) {
    const model = art[name];
    if (!model) continue;
    // Both exports parent the canopy to a trunk in a Blender lineup.
    // Remove the horizontal offset once, before capturing child transforms.
    const trunk = model.getObjectByProperty('name', name === 'pine'
      ? 'P8_Tree_ScotsPine_Hero_Trunk' : 'P8_Tree_Birch_Trunk');
    if (name !== 'rocks' && trunk) {
      const base = trunk.getWorldPosition(new T.Vector3());
      model.position.x -= base.x;
      model.position.z -= base.z;
    }
    prototypes[name] = extractSpeciesParts(T, model);
    for (const {material} of prototypes[name]) {
      if (!/Leaves|Needles/.test(material.name) || crowns.has(material)) continue;
      crowns.add(material);
      const finish=material.onBeforeCompile;
      material.onBeforeCompile=function(shader,renderer) {
        finish.call(this,shader,renderer);
        shader.uniforms.windTime=windTime;
        // Move only the leaf meshes, with a shared gust and smaller branch flutter.
        shader.vertexShader='uniform float windTime;\n'+shader.vertexShader.replace(
          '#include <project_vertex>', `#include <project_vertex>
          #ifdef USE_INSTANCING
            vec3 branch=(instanceMatrix*vec4(transformed,1.)).xyz;
            float gust=sin(windTime*1.55+dot(branch.xz,vec2(.13,.08)));
            float flutter=sin(windTime*3.8+branch.x+branch.y*.8);
            mvPosition.xyz+=mat3(viewMatrix)*vec3(.085,.012,.032)*(gust+.3*flutter);
            gl_Position=projectionMatrix*mvPosition;
          #endif`);
      };
    }
    const box = new T.Box3().setFromObject(model);
    speciesHeight[name] = Math.max(2, box.max.y - box.min.y);
  }

  // The source is an off-centre cliff assembly. Fit its rotated footprint
  // inside the 3 m collider, and put its base just below the terrain.
  function placeRock(t) {
    const box = rockBounds;
    const c = Math.abs(Math.cos(t.angle)), s = Math.abs(Math.sin(t.angle));
    const span = Math.max(c * box.width + s * box.depth, s * box.width + c * box.depth);
    const scale = Math.min(t.size, 3 / span);
    dummy.position.set(t.x, t.y - 0.06, -t.z);
    dummy.rotation.set(0, t.angle, 0);
    dummy.scale.set(scale, Math.min(t.size, 1.2 / box.height), scale);
    dummy.updateMatrix();
    dummy.matrix.multiply(box.recenter);
  }
  const rockBounds = art.rocks && (() => {
    const b = new T.Box3().setFromObject(art.rocks);
    const size = b.getSize(new T.Vector3());
    const mid = b.getCenter(new T.Vector3());
    return {width:size.x, depth:size.z, height:size.y,
      recenter:new T.Matrix4().makeTranslation(-mid.x, -b.min.y, -mid.z)};
  })();

  const atlasTex = createCrownAtlasTexture(T, bakedCrownAtlas);
  const impostorMat = new T.MeshLambertMaterial({
    map: atlasTex,
    alphaTest: 0.42,
    side: T.DoubleSide,
    vertexColors: false,
    color: 0xffffff,
  });

  const impostorGeos = {
    pine: createImpostorCardGeo(T, 0, 0.5, speciesHeight.pine * 0.52 || 5.2, speciesHeight.pine || 10.5),
    birch: createImpostorCardGeo(T, 0.5, 1.0, speciesHeight.birch * 0.58 || 4.8, speciesHeight.birch || 9.0),
  };

  // Pre-group all world trees/rocks into 32 m cells.
  const cells = new Map();
  for (let i = 0; i < world.trees.length; i++) {
    const t = world.trees[i];
    const key = treeCellKey(t.x, t.z);
    if (!cells.has(key)) {
      const cx = (Math.floor(t.x / TREE_CELL_SIZE_M) + 0.5) * TREE_CELL_SIZE_M;
      const cz = (Math.floor(t.z / TREE_CELL_SIZE_M) + 0.5) * TREE_CELL_SIZE_M;
      cells.set(key, {
        key,
        cx,
        cz,
        items: [],
        lod: 'hidden',
        detailGroup: null,
        impostorGroup: null,
      });
    }
    cells.get(key).items.push({ ...t, index: i });
  }

  const dummy = new T.Object3D();
  const mat4 = new T.Matrix4();
  const tint = new T.Color();
  function shadeTree(mesh, i, t, species) {
    const shade = 0.88 + ((t.index * 37) % 19) * 0.012;
    tint.setRGB(shade, shade * (species === 'birch' ? 1.02 : 0.99), shade * 0.96);
    mesh.setColorAt(i, tint);
  }

  function releaseCellGroup(group) {
    if (!group) return;
    group.traverse?.((child) => {
      if (child.isInstancedMesh) child.dispose?.();
    });
    scene.remove(group);
  }

  function buildDetailGroup(cell) {
    const group = new T.Group();
    group.name = `TreesDetail_${cell.key}`;
    for (const species of speciesNames) {
      const list = cell.items.filter((t) => t.type === species);
      const parts = prototypes[species];
      if (!list.length || !parts?.length) continue;
      for (const part of parts) {
        const mesh = new T.InstancedMesh(part.geometry, part.material, list.length);
        mesh.castShadow = part.castShadow;
        mesh.receiveShadow = part.receiveShadow;
        for (let i = 0; i < list.length; i++) {
          const t = list[i];
          if (species === 'rocks') placeRock(t);
          else {
            dummy.position.set(t.x, t.y - 0.1, -t.z);
            dummy.rotation.set(0, t.angle, 0);
            dummy.scale.setScalar(t.size);
            dummy.updateMatrix();
          }
          if (species !== 'rocks') shadeTree(mesh, i, t, species);
          mat4.multiplyMatrices(dummy.matrix, part.localMatrix);
          mesh.setMatrixAt(i, mat4);
        }
        mesh.instanceMatrix.needsUpdate = true;
        mesh.computeBoundingSphere();
        group.add(mesh);
      }
    }
    return group;
  }

  function buildImpostorGroup(cell) {
    const group = new T.Group();
    group.name = `TreesImpostor_${cell.key}`;
    for (const species of ['pine', 'birch']) {
      const list = cell.items.filter((t) => t.type === species);
      if (!list.length) continue;
      const mesh = new T.InstancedMesh(impostorGeos[species], impostorMat, list.length);
      for (let i = 0; i < list.length; i++) {
        const t = list[i];
        dummy.position.set(t.x, t.y - 0.1, -t.z);
        dummy.rotation.set(0, t.angle, 0);
        dummy.scale.setScalar(t.size);
        dummy.updateMatrix();
        mesh.setMatrixAt(i, dummy.matrix);
        shadeTree(mesh, i, t, species);
      }
      mesh.instanceMatrix.needsUpdate = true;
      if (mesh.instanceColor) mesh.instanceColor.needsUpdate = true;
      mesh.computeBoundingSphere();
      group.add(mesh);
    }
    // Keep rocks visible in impostor range using the shared low-poly geometry.
    const rocks = cell.items.filter((t) => t.type === 'rocks');
    const rockParts = prototypes.rocks;
    if (rocks.length && rockParts?.length) {
      for (const part of rockParts) {
        const mesh = new T.InstancedMesh(part.geometry, part.material, rocks.length);
        for (let i = 0; i < rocks.length; i++) {
          const t = rocks[i];
          placeRock(t);
          mat4.multiplyMatrices(dummy.matrix, part.localMatrix);
          mesh.setMatrixAt(i, mat4);
        }
        mesh.instanceMatrix.needsUpdate = true;
        mesh.computeBoundingSphere();
        group.add(mesh);
      }
    }
    return group;
  }

  // Revisit the local window plus the previous window on travel to retire old groups.
  const radius=impostorRadius+TREE_HYSTERESIS_M+TREE_CELL_SIZE_M;
  const nearby=new Set();
  let liveTrees = 0;
  let impostorTrees = 0;

  return {
    update(p,seconds=0) {
      windTime.value=seconds;
      liveTrees = 0;
      impostorTrees = 0;
      for (let x=p.x-radius;x<=p.x+radius;x+=TREE_CELL_SIZE_M) {
        for (let z=p.z-radius;z<=p.z+radius;z+=TREE_CELL_SIZE_M) {
          const cell=cells.get(treeCellKey(x,z));
          if (cell) nearby.add(cell);
        }
      }
      for (const cell of nearby) {
        const dx = cell.cx - p.x;
        const dz = cell.cz - p.z;
        const distSq = dx * dx + dz * dz;
        const next = nextTreeLod(cell.lod, distSq, detailRadius, impostorRadius);
        if (next !== cell.lod) {
          releaseCellGroup(cell.detailGroup);
          releaseCellGroup(cell.impostorGroup);
          cell.detailGroup = null;
          cell.impostorGroup = null;
          cell.lod = next;
          if (next === 'detail') {
            cell.detailGroup = buildDetailGroup(cell);
            scene.add(cell.detailGroup);
          } else if (next === 'impostor') {
            cell.impostorGroup = buildImpostorGroup(cell);
            scene.add(cell.impostorGroup);
          }
        }
        if (next==='hidden') nearby.delete(cell);
        if (cell.lod === 'detail') liveTrees += cell.items.length;
        else if (cell.lod === 'impostor') impostorTrees += cell.items.length;
      }
    },
    counts: () => ({ liveTrees, impostorTrees, cellCount: cells.size }),
    dispose() {
      for (const cell of cells.values()) {
        releaseCellGroup(cell.detailGroup);
        releaseCellGroup(cell.impostorGroup);
        cell.detailGroup = null;
        cell.impostorGroup = null;
        cell.lod = 'hidden';
      }
      impostorGeos.pine.dispose();
      impostorGeos.birch.dispose();
      impostorMat.dispose();
      atlasTex?.dispose?.();
    },
  };
}
