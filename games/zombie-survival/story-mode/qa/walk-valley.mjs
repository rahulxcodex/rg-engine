// Run after build.sh. Walk a continuous tour using real campaign collisions and WASM.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import * as THREE from 'three';
import {Clinic, initSync} from '../pkg/second_bell.js';
import {landscape} from '../valley.js';
import {populateCampaign} from '../neighborhood.js';

const read = path => readFileSync(new URL('../pkg/' + path, import.meta.url));
initSync({module: read('second_bell_bg.wasm')});
const room = Clinic.new_story();
const layout = JSON.parse(read('campaign.json'));
const world = landscape(JSON.parse(room.valley_scene()), layout);
populateCampaign(THREE, new THREE.Scene(), world);
const {player, parked} = JSON.parse(room.travel_state()).travel;
const remaining = world.sites.slice();
for (const district of 'ABCDEFGHIJKL') {
  assert.equal(remaining.filter(s => s.id.startsWith(district)).length, 11, district);
}
assert.equal(remaining.length, 132);
assert.deepEqual([world.width, world.depth], [8000, 6000]);
assert.equal(layout.cell_size_m, 250);

// A point within 100 m of the centre is unambiguously inside a 250 m sector.
const size = layout.cell_size_m;
for (let x = size/2; x < world.width; x += size) {
  for (let z = size/2; z < world.depth; z += size) {
    remaining.push({id: 'sector ' + x + ',' + z, x, z, radius: 100});
  }
}
assert.equal(remaining.length, 132 + 768);

// Keep clear of the opening fence and the full turning radius of parked cars.
const extra = (x,z) => (Math.abs(x-1690)<2.22 && Math.abs(z-1385)<0.26) ||
  parked.some(q => Math.hypot(x-q.x,z-q.z)<3.1);
const distance = (a,b) => Math.hypot(a.x-b.x,a.z-b.z);
const stride = 0.05;
const steps = 80;
let metres = 0;

// Greedy grid search with backtracking. Sample whole edges so walls between
// nodes cannot be skipped. Stop on the approach, outside the building shell.
function approach(target) {
  const frontier = [{x:player.x,z:player.z}];
  const visited = new Set();
  while (frontier.length) {
    const node = frontier.pop();
    if (distance(node,target) <= (target.radius ?? 18)) {
      const path = [];
      for (let q=node; q.previous; q=q.previous) path.push(q);
      return path.reverse();
    }
    const next = [];
    for (const [dx,dz] of [[1,0],[-1,0],[0,1],[0,-1]]) {
      const x = node.x + dx*steps*stride, z = node.z + dz*steps*stride;
      const key = Math.round(x) + ',' + Math.round(z);
      if (visited.has(key)) continue;
      let clear = true;
      // Conservative clearance for 20 cm probes. Replay at 5 cm below.
      for (let i=4; i<=steps; i+=4) {
        const a = node.x + dx*i*stride, b = node.z + dz*i*stride;
        if (world.blocked(a,b,0.33) || extra(a,b)) {
          clear = false;
          break;
        }
      }
      if (!clear) continue;
      visited.add(key);
      next.push({x,z,dx,dz,previous:node});
    }
    frontier.push(...next.sort((a,b)=>distance(b,target)-distance(a,target)));
  }
  assert.fail('No walking approach to ' + target.id);
}

while (remaining.length) {
  remaining.sort((a,b)=>distance(player,b)-distance(player,a));
  const target = remaining.pop();
  for (const {dx,dz,x,z} of approach(target)) {
    for (let i=0; i<steps; i++) {
      world.move(player,dx*stride,dz*stride,extra);
      room.travel_move(player.x,player.z,Math.atan2(dx,dz),false,false,0);
    }
    assert.ok(distance(player,{x,z})<0.001,'Blocked approaching '+target.id);
    metres += steps*stride;
  }
  const saved = JSON.parse(room.travel_state()).travel.player;
  assert.ok(distance(saved,target)<=(target.radius ?? 18)+0.001,target.id);
  if (!target.radius) console.log(target.id,metres,'m walked');
}
console.log('Reached 132 sites and 768 sectors in',metres,'m');
room.free();
