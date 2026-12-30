import * as T from 'three';
import { mergeGeometries } from 'three/addons/utils/BufferGeometryUtils.js';

function join(parts) {
  const geometry = mergeGeometries(parts);
  parts.forEach(part => part.dispose());
  return geometry;
}

const box = (w,h,d,x,y,z) => new T.BoxGeometry(w,h,d).translate(x,y,z);

export function entrances(scene, doors) {
  const timber = new T.MeshStandardMaterial({color:0x85563b, roughness:0.8});
  const iron = new T.MeshStandardMaterial({color:0x353b3b, metalness:0.6, roughness:0.42});
  const shapes = new Map();
  const panels = doors.map(d => {
    const h = d.gate ? 1.24 : 2.18;
    const key = [d.width,h].join('/');
    if (!shapes.has(key)) {
      const n = Math.ceil(d.width/0.16);
      const boards = Array.from({length:n}, (_,i) =>
        box(d.width/n-0.005,h,0.10,d.width*((i+0.5)/n-0.5),h/2,0));
      const trim = [0.19,h-0.19].map(y => box(d.width,0.085,0.12,0,y,0));
      for (const side of [-1,1]) {
        trim.push(box(0.055,0.19,0.035,-d.width/2+0.12,0.97,side*0.065),
          box(0.15,0.035,0.06,-d.width/2+0.17,0.99,side*0.1));
      }
      shapes.set(key,[join(boards),join(trim)]);
    }
    const [wood,metal] = shapes.get(key);
    const panel = new T.Mesh(wood,timber);
    panel.add(new T.Mesh(metal,iron));
    panel.castShadow = panel.receiveShadow = true;
    scene.add(panel);
    if (d.gate) {
      const sides = new T.Mesh(wood,timber);
      sides.position.set(d.x-d.width,d.floor,-d.z);
      const right = sides.clone();
      right.position.x = d.x+d.width;
      scene.add(sides,right);
    }
    return {d,panel,t:Number(d.open)};
  });
  return (p,ticks) => {
    for (const entry of panels) {
      const {panel,d} = entry;
      panel.visible = Math.hypot(p.x-d.x,p.z-d.z) < 95;
      entry.t = T.MathUtils.clamp(entry.t + (d.open ? 1 : -1)*ticks/16,0,1);
      const slide = T.MathUtils.smoothstep(entry.t,0,1);
      panel.position.set(d.x + (d.width+0.035)*slide,d.floor,
        -d.z - d.sign*(d.gate ? 0.14 : 0.21));
    }
  };
}

export function utilityEffects(scene,load) {
  const models = new Map();
  function prepare(id) {
    if (!load || !id || models.has(id)) return;
    models.set(id,null);
    load(id).then(model => {
      const bounds = new T.Box3().setFromObject(model);
      const size = bounds.getSize(new T.Vector3());
      const extent = Math.max(size.x,size.y,size.z);
      if (!extent) return;
      model.position.sub(bounds.getCenter(new T.Vector3()));
      const pivot = new T.Group();
      pivot.add(model);
      const height = {IC52:0.27, IC54:0.24, IC55:0.20}[id] ?? 0.14;
      pivot.scale.setScalar(height/extent);
      pivot.visible = false;
      scene.add(pivot);
      models.set(id,pivot);
    }).catch(error => console.warn('Throwable model unavailable',id,error));
  }
  const sphere = new T.IcosahedronGeometry(1,2);
  const meshes = [];
  const colors = {IC05:0xff963c, IC06:0xbac5c8, IC07:0xffffff, IC34:0xd2af6f,
    IC52:0x67aaa2, IC53:0xf8f2dc, IC54:0x55ffdc, IC55:0xfe542e};
  const glow = new T.PointLight(0x55ffdc,0,9);
  scene.add(glow);
  return (fight,selected) => {
    prepare(selected);
    for (const model of models.values()) if (model) model.visible = false;
    let count = 0;
    glow.intensity = 0;
    function draw(q,r,h,opacity) {
      if (!meshes[count]) {
        const mesh = new T.Mesh(sphere,new T.MeshBasicMaterial({transparent:true,depthWrite:false}));
        meshes.push(mesh);
        scene.add(mesh);
      }
      const mesh = meshes[count++];
      mesh.visible = true;
      mesh.position.set(q.x,q.y,-q.z);
      mesh.scale.set(r,h,r);
      mesh.material.color.setHex(colors[q.id]);
      mesh.material.opacity = opacity;
    }
    const q = fight?.projectile;
    if (q) {
      prepare(q.id);
      const model = models.get(q.id);
      if (model) {
        model.visible = true;
        model.position.set(q.x,q.y,-q.z);
        model.rotation.set(q.rest ? Math.PI/2 : q.age*0.21,q.age*0.07,0.5);
      } else draw(q,0.065,0.09,1);
    }
    for (const e of fight?.utilities ?? []) {
      if (e.id === 'IC06') {
        const size = Math.min(1,(511-e.life)/35,e.life/60);
        for (let i=0;i<6;i++) {
          const a = i*2.4 + e.life/450;
          draw({...e,x:e.x+1.45*Math.sin(a),z:e.z+1.45*Math.cos(a),y:e.y+0.6+i/5},
            2.45*size,1.8*size,0.42*size);
        }
      } else if (e.id === 'IC54') {
        draw(e,0.055,0.18,1);
        glow.position.set(e.x,e.y+0.35,-e.z);
        glow.intensity = 6*Math.min(1,e.life/90);
      } else if (e.id === 'IC53' || e.id === 'IC55') {
        draw(e,0.48,0.025,Math.min(0.85,e.life/90));
      } else {
        const r = (25-e.life) * (e.id === 'IC05' || e.id === 'IC07' ? 0.13 : 0.04);
        draw(e,r,r*0.72,e.life/30);
      }
    }
    for (;count<meshes.length;count++) meshes[count].visible = false;
  };
}
