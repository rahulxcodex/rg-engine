import test from 'node:test';
import assert from 'node:assert/strict';
import * as T from 'three';
import { handlingPose, reloadPose, resonance } from '../field-motion.js';
import { recordCast } from '../cast-state.js';
import { finishAsset } from '../valley-finishes.js';
import { seatArm } from '../support-arm.js';

test('reload reaches, seats and returns to the support socket for both reload lengths', () => {
  const rifle = new T.Group(), arm = new T.Group(), socket = new T.Group();
  socket.name = 'SupportSocket';
  rifle.add(socket);
  for (const duration of [60,96]) {
    assert.deepEqual(reloadPose(duration,duration),reloadPose(0,duration));
    assert.equal(reloadPose(.6*duration,duration).reach,1);
    assert.ok(reloadPose(.36*duration,duration).seat > .99);
    assert.ok(reloadPose(.2*duration,duration).catchBolt > .99);
    seatArm(arm,rifle,duration,duration);
    const start = arm.position.clone();
    seatArm(arm,rifle,duration*.6,duration);
    assert.ok(arm.position.distanceTo(start) > .15);
    seatArm(arm,rifle,0,duration);
    assert.ok(arm.position.equals(start));
  }
});

test('stow meets draw below frame and both draw and shove settle at rest', () => {
  const sample = (ticks,start,stowing,shove) => handlingPose({ticks,reload:0},false,start,stowing,shove);
  const rest = sample(0,-30,false);
  assert.deepEqual(sample(6,0,true),sample(6,6,false));
  assert.ok(sample(6,6,false).y < -.4);
  assert.deepEqual(sample(24,6,false),rest);
  assert.ok(sample(7,-30,false,0).z < -.1);
  assert.deepEqual(sample(23,-30,false,0),rest);
});

test('only committed casts animate, anchored at the vehicle, view or original player position', () => {
  const scene = new T.Scene(), camera = new T.PerspectiveCamera();
  const update = resonance(scene,{roadHeight:()=>4, ground:()=>2});
  const local = {}, fight = {ticks:10}, p = {x:2,z:3}, cars = [{x:17,z:22}];
  const cast = power => recordCast(local,{power,targets:[1],hush:power===2?30:0},fight,p,cars);
  cast(-1);
  assert.equal(update(local,fight,camera),0);
  assert.ok(scene.children.every(m=>!m.visible));
  cast(1);
  fight.ticks+=6;
  assert.ok(update(local,fight,camera)>0);
  assert.deepEqual(scene.children[0].position.toArray(),[17,5.12,-22]);
  cast(2);
  fight.ticks+=5;
  update(local,fight,camera);
  assert.equal(scene.children[0].position.z,-.5);
  cast(0);
  update(local,fight,camera);
  assert.ok(scene.children.every(m=>!m.visible));
  cast(3);
  p.x=99;
  fight.ticks+=10;
  update(local,fight,camera);
  assert.equal(scene.children[0].position.x,2);
  assert.ok(scene.children.every(m=>m.visible));
  fight.ticks+=40;
  assert.equal(update(local,fight,camera),0);
  assert.ok(scene.children.every(m=>!m.visible));
});

test('district and fallback catalogs use the same weathering as hero buildings', () => {
  for (const name of ['catalog','districts/homes_shared','districts/district_A','districts/A01','districts/C3','clinic','cottage','relay']) {
    for (const [material,pattern] of [['P7_Plaster_Cream','masonry'],['P7_Slate_Roof','roofing']]) {
      const m = new T.MeshLambertMaterial({name:material});
      finishAsset(new T.Mesh(new T.BoxGeometry(),m),name,false);
      assert.equal(m.customProgramCacheKey(),'valley-'+pattern);
    }
  }
});

test('windup can cancel without a wave and upgraded Recoil points along the committed heading', () => {
  const local = {}, fight = {ticks:0}, p = {x:0,z:0,yaw:Math.PI/2};
  const scene = new T.Scene(), camera = new T.PerspectiveCamera();
  const update = resonance(scene,{ground:()=>0});
  recordCast(local,{power:0,winding:3},fight,p,[]);
  fight.ticks=6;
  assert.ok(update(local,fight,camera)<0);
  recordCast(local,{power:-1,winding:0},fight,p,[]);
  assert.equal(update(local,fight,camera),0);
  assert.ok(scene.children.every(mesh=>!mesh.visible));
  recordCast(local,{power:3,winding:0},fight,p,[],5);
  fight.ticks+=24;
  p.yaw=0;
  update(local,fight,camera);
  const wave = scene.children[0];
  assert.ok(wave.scale.x > 4 && wave.scale.x <= 5);
  assert.ok(new T.Vector3(0,1,0).applyQuaternion(wave.quaternion).x > .99);
  assert.ok(Math.abs(T.MathUtils.radToDeg(wave.geometry.parameters.thetaLength)-70)<.001);
});

test('only the solid facade catalog replaces clear glass with shaded panes', () => {
  for (const name of ['districts/homes_shared','clinic','cottage','districts/A01']) {
    const m = new T.MeshPhysicalMaterial({name:'P7_Glass_Clear',transparent:true,transmission:.82});
    finishAsset(new T.Mesh(new T.BoxGeometry(),m),name,false);
    const facade = name === 'districts/homes_shared';
    assert.equal(m.transparent,!facade);
    assert.equal(m.transmission,facade ? 0 : .82);
  }
});

test('the rifle support palm follows the moving magazine during extraction', () => {
  const rifle = new T.Group(), arm = new T.Group(), socket = new T.Group(), magazine = new T.Group();
  socket.name = 'ART02_AR30_Socket_SupportGripSocket';
  magazine.name = 'Magazine';
  rifle.add(socket,magazine);
  rifle.rotation.y = Math.PI/2;
  seatArm(arm,rifle,48);
  const start = arm.position.clone();
  magazine.position.z += .12;
  seatArm(arm,rifle,48);
  assert.ok(Math.abs(arm.position.x-start.x-.12)<1e-6);
});
