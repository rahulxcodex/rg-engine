import { fitEquipment, centerVehicle } from '../fleet.js';
import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import { createTreeBatches } from '../tree-batches.js';
import { finishAsset } from '../valley-finishes.js';

test('lineup offsets do not move trunks away from the map or distant crowns', () => {
  for (const [type, name, x, z] of [
    ['pine','P8_Tree_ScotsPine_Hero_Trunk',-9.2,-1.5],
    ['birch','P8_Tree_Birch_Trunk',12.6,-5.8],
  ]) {
    const model = new T.Group();
    const trunk = new T.Mesh(new T.BoxGeometry());
    trunk.name = name;
    trunk.position.set(x,.3,z);
    model.add(trunk);
    const scene = new T.Scene();
    const tree = { type, x: 12, y: 1, z: 16, angle: 1.3, size: .7 };
    const batches = createTreeBatches(T,scene,{trees:[tree]},{[type]:model},{bakedCrownAtlas:new T.Texture()});
    const matrix = new T.Matrix4();
    const colors = [];
    for (const distance of [0,110,0]) {
      batches.update({x:12+distance,z:16});
      const mesh = scene.children[0].children[0];
      mesh.getMatrixAt(0,matrix);
      assert.equal(matrix.elements[12],12);
      assert.equal(matrix.elements[14],-16);
      colors.push(mesh.instanceColor.array.slice());
    }
    assert.deepEqual(colors[0],colors[1]);
    batches.dispose();
  }
});

test('vehicle dirt uses rest height and leaves shared geometry intact', () => {
  const material = new T.MeshStandardMaterial({name:'MAT_FleetRailBlue'});
  const geometry = new T.BoxGeometry();
  const mesh = new T.Mesh(geometry,material);
  mesh.position.y = 1;
  finishAsset(mesh,'van',false);
  assert.equal(geometry.attributes.restPoint,undefined);
  assert.equal(mesh.geometry.attributes.restPoint.getY(0),geometry.attributes.position.getY(0)+1);
  assert.equal(material.customProgramCacheKey(),'valley-paint');
});

test('steel finish leaves sights and unrelated props alone', () => {
  for (const [weapon,name,expected] of [[true,'Mat_ParkedSteel',true],[true,'optic_lens',false],[false,'steel',false]]) {
    const m = new T.MeshStandardMaterial({name});
    finishAsset(new T.Mesh(new T.BoxGeometry(),m),'model',weapon);
    assert.equal(m.customProgramCacheKey() === 'valley-gun',expected);
  }
});

test('fleet equipment stays centered on the body after removing lineup offsets', () => {
  for (const [name,bodyName,offset] of [['van','ART20_utility_van_LOD0',-4.4],['pickup','ART20_service_pickup_LOD0',4.4]]) {
    const model = new T.Group();
    const body = new T.Mesh(new T.BoxGeometry(2,2,5));
    body.name = bodyName;
    body.position.x = offset;
    model.add(body);
    fitEquipment(model,name);
    const vehicle = centerVehicle(model);
    vehicle.updateMatrixWorld();
    assert.equal(body.children.length,1);
    assert.ok(body.children[0].isInstancedMesh);
    assert.ok(Math.abs(body.getWorldPosition(new T.Vector3()).x) < .001);
  }
});
