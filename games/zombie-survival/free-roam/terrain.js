import * as T from "three";
import { GLTFLoader } from "three/addons/loaders/GLTFLoader.js";

export async function landscape(scene, world) {
  const loader = new GLTFLoader(),
    textures = new T.TextureLoader();
  const [data, soil, road, ...trees] = await Promise.all([
    fetch("height.bin")
      .then((r) => r.arrayBuffer())
      .then((b) => new Float32Array(b)),
    textures.loadAsync("forest.jpg"),
    textures.loadAsync("road.jpg"),
    ...["Birch", "ScotsPine_Hero"].map((n) =>
      loader.loadAsync("P8_Tree_" + n + ".glb"),
    ),
  ]);
  for (const t of [soil, road]) {
    t.wrapS = t.wrapT = T.RepeatWrapping;
    t.colorSpace = T.SRGBColorSpace;
    t.anisotropy = 8;
  }
  // The source GLBs are exported from a lineup. Use the trunk axis as the
  // placement origin so render positions match exclusions and collision.
  for (const { scene: root } of trees) {
    const trunk = root.children.find((n) => n.name.endsWith("_Trunk"));
    if (!trunk) throw Error("Tree export has no trunk");
    trunk.position.x = trunk.position.z = 0;
  }
  const clamp = T.MathUtils.clamp;
  function height(x, z) {
    x = clamp(x / 10, 0, 799.99999);
    z = clamp(z / 10, 0, 599.99999);
    let i = Math.floor(x) + 801 * Math.floor(z),
      u = x % 1,
      v = z % 1;
    return u + v <= 1
      ? data[i] * (1 - u - v) + data[i + 1] * u + data[i + 801] * v
      : data[i + 802] * (u + v - 1) +
          data[i + 1] * (1 - v) +
          data[i + 801] * (1 - u);
  }
  const size = 120,
    tiles = new Map();
  const routes = world.routes.filter(
    (r) => !["lift", "overhead"].includes(r.kind),
  );
  const blades = new T.BufferGeometry();
  blades.setAttribute(
    "position",
    new T.Float32BufferAttribute(
      [
        -0.028, 0, 0, 0.028, 0, 0, 0.12, 0.42, 0, 0, 0, -0.035, 0, 0, 0.035, 0,
        0.29, -0.14, -0.15, 0, 0.06, -0.1, 0, 0.06, -0.23, 0.25, 0.07,
      ],
      3,
    ),
  );
  const green = new T.MeshBasicMaterial({
    side: T.DoubleSide,
    color: 0xffffff,
  });
  function tile(x, z) {
    let seed = (x * 953 + z * 827 + 17) >>> 0;
    const rand = () =>
      (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
    const group = new T.Group(),
      trunks = [],
      canopy = [];
    const canvas = document.createElement("canvas");
    canvas.width = canvas.height = 512;
    const ctx = canvas.getContext("2d"),
      scale = 512 / size;
    ctx.scale(scale, scale);
    ctx.translate(-x, -z);
    ctx.fillStyle = "black";
    ctx.fillRect(x, z, size, size);
    ctx.lineCap = ctx.lineJoin = "round";
    // Roads and verges share the ground triangles, including across tile edges.
    for (const [border, color] of [
      [3, "#363636"],
      [1, "#959595"],
      [0, "white"],
    ]) {
      for (const r of routes) {
        ctx.beginPath();
        for (const p of r.points) ctx.lineTo(p.east_m, p.north_m);
        ctx.strokeStyle = r.kind === "foot" && border === 0 ? "#989898" : color;
        ctx.lineWidth = r.width_m + border;
        ctx.stroke();
      }
    }
    const pixels = ctx.getImageData(0, 0, 512, 512).data;
    const mask = new T.CanvasTexture(canvas);
    mask.flipY = false;
    const mat = new T.MeshStandardMaterial({ map: soil, roughness: 1 });
    mat.onBeforeCompile = (s) => {
      Object.assign(s.uniforms, {
        paving: { value: road },
        coverage: { value: mask },
      });
      s.fragmentShader =
        "uniform sampler2D paving,coverage;\n" +
        s.fragmentShader.replace(
          "#include <map_fragment>",
          `
 vec4 dirt=texture2D(map,vMapUv*20.0);
 float lane=texture2D(coverage,vMapUv).r;
 vec4 asphalt=texture2D(paving,vMapUv*16.0);
 diffuseColor*=mix(dirt*vec4(.55,1.18,.52,1.),asphalt*vec4(.68,.66,.63,1.),lane);
 `,
        );
    };
    const geo = new T.PlaneGeometry(size, size, 12, 12)
      .rotateX(-Math.PI / 2)
      .translate(x + 60, 0, -z - 60);
    const pos = geo.attributes.position;
    for (let i = 0; i < pos.count; i++)
      pos.setY(i, height(pos.getX(i), -pos.getZ(i)));
    // Match the height sampler's southwest / northeast triangles.
    const indices = [];
    for (let j = 0; j < 12; j++)
      for (let i = 0; i < 12; i++) {
        const k = j * 13 + i;
        indices.push(k, k + 13, k + 14, k, k + 14, k + 1);
      }
    geo.setIndex(indices);
    geo.computeVertexNormals();
    const surface = new T.Mesh(geo, mat);
    surface.receiveShadow = true;
    group.add(surface);
    const nearby = world.objects.filter(
      (o) => Math.abs(o.x - x - 60) < 100 && Math.abs(o.z - z - 60) < 100,
    );
    const grass = new T.InstancedMesh(blades, green, 6700),
      matrix = new T.Object3D(),
      forest = [[], []];
    let count = 0;
    for (let i = 0; i < 6700; i++) {
      const u = rand(),
        v = rand(),
        a = x + size * u,
        b = z + size * v,
        y = height(a, b),
        tree = i < 56;
      if (
        pixels[4 * (Math.floor(u * 512) + 512 * Math.floor(v * 512))] > 5 ||
        y < 0 ||
        ((a - 4980) / 560) ** 2 + ((b - 5050) / 420) ** 2 < 1.01
      )
        continue;
      if (
        nearby.some(
          (o) =>
            Math.hypot(o.x - a, o.z - b) <
            ({ anchors: 19, homes: 10, vehicles: 4, extra_structures: 10 }[
              o.role
            ] || 1.5),
        )
      )
        continue;
      const patch =
        Math.sin(a * 0.09) + Math.sin(b * 0.14) + Math.sin((a + b) * 0.2);
      if (patch < -1.15) continue;
      matrix.position.set(a, y - (tree ? 0.22 : 0.02), -b);
      matrix.rotation.y = rand() * 6.28;
      matrix.scale.setScalar(0.55 + rand() * 0.65);
      matrix.updateMatrix();
      if (tree) {
        if (trunks.some((t) => Math.hypot(t.x - a, t.z - b) < 5)) continue;
        trunks.push({ x: a, z: b });
        forest[rand() < 0.62 ? 0 : 1].push(matrix.matrix.clone());
      } else {
        grass.setMatrixAt(count, matrix.matrix);
        grass.setColorAt(
          count++,
          new T.Color().setHSL(
            0.18 + rand() * 0.065,
            0.31,
            0.08 + rand() * 0.09 + patch * 0.013,
          ),
        );
      }
    }
    grass.count = count;
    group.add(grass);
    trees.forEach(({ scene: root }, i) => {
      root.updateMatrixWorld(true);
      root.traverse((m) => {
        if (!m.isMesh || !forest[i].length) return;
        const batch = new T.InstancedMesh(
          m.geometry,
          m.material,
          forest[i].length,
        );
        forest[i].forEach((tr, k) =>
          batch.setMatrixAt(k, tr.clone().multiply(m.matrixWorld)),
        );
        batch.castShadow = true;
        group.add(batch);
        canopy.push(batch);
      });
    });
    scene.add(group);
    return {
      trunks,
      grass,
      canopy,
      dispose() {
        scene.remove(group);
        group.children.forEach((c) => c.dispose?.());
        geo.dispose();
        mat.dispose();
        mask.dispose();
      },
    };
  }
  const sky = new T.Mesh(
    new T.SphereGeometry(380, 32, 16),
    new T.ShaderMaterial({
      side: T.BackSide,
      depthWrite: false,
      vertexShader: `varying vec3 dir;
 void main(){dir=position;gl_Position=projectionMatrix*modelViewMatrix*vec4(position,1.);}`,
      fragmentShader: `varying vec3 dir;
 void main(){
 vec3 d=normalize(dir);
 float light=max(dot(d,normalize(vec3(-40.,62.,28.))),0.);
 vec3 col=mix(vec3(.47,.60,.65),vec3(.064,.21,.40),smoothstep(0.,.82,d.y));
 col+=vec3(1.,.84,.56)*(.55*pow(light,14.)+2.*pow(light,850.));
 gl_FragColor=vec4(col,1.);
 #include <colorspace_fragment>
 }`,
    }),
  );
  scene.add(sky);
  const water = new T.MeshStandardMaterial({
    color: 0x396670,
    roughness: 0.29,
  });
  for (const [x, z, y, w, h] of [
    [4980, 5050, 152, 560, 420],
    [7010, 1000, 0, 1410, 1410],
  ]) {
    const lake = new T.Mesh(new T.CircleGeometry(1, 96), water);
    lake.rotation.x = -Math.PI / 2;
    lake.scale.set(w, h, 1);
    lake.position.set(x, y, -z);
    scene.add(lake);
  }
  return {
    height,
    blocked(x, z) {
      return tiles
        .get(Math.floor(x / size) + "," + Math.floor(z / size))
        ?.trunks.some((t) => Math.hypot(t.x - x, t.z - z) < 0.55);
    },
    update(p) {
      sky.position.set(p.x, height(p.x, p.z), -p.z);
      const keep = new Set();
      for (let i = -2; i <= 2; i++)
        for (let j = -2; j <= 2; j++) {
          const a = Math.floor(p.x / size) + i,
            b = Math.floor(p.z / size) + j,
            key = a + "," + b;
          keep.add(key);
          if (!tiles.has(key)) tiles.set(key, tile(a * size, b * size));
          const t = tiles.get(key),
            distance = Math.hypot(a * size + 60 - p.x, b * size + 60 - p.z);
          t.grass.visible = distance < 129;
          for (const batch of t.canopy) batch.visible = distance < 235;
        }
      for (const [key, t] of tiles)
        if (!keep.has(key)) {
          t.dispose();
          tiles.delete(key);
        }
    },
  };
}
