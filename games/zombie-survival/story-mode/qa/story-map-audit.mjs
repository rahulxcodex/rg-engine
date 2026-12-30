// Compare the playable campaign with the authored layout after build.sh.
import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import {Clinic,initSync} from '../pkg/second_bell.js';
import {landscape} from '../valley.js';
import {checkTerrainSeams} from './terrain-check.mjs';
const read = path => readFileSync(new URL(path,import.meta.url));
const layout = JSON.parse(read('../pkg/campaign.json'));
initSync({module:read('../pkg/second_bell_bg.wasm')});
const room = Clinic.new_story();
const data = JSON.parse(room.valley_scene());
room.free();
assert.ok(data.heights.every(Number.isFinite));
const world = landscape(data,layout);
assert.deepEqual([world.width,world.depth],layout.extent_m);
const sites = [...layout.anchors,...layout.homes];
assert.equal(world.byId.size,sites.length);
const distances = sites.map(({id,east_m,north_m})=>{
  const s = world.byId.get(id);
  assert.ok(s && Number.isFinite(s.y),id);
  return {id,offset:Math.hypot(s.x-east_m,s.z-north_m)};
});
for (const {id} of layout.districts) {
  const local = distances.filter(s=>s.id.startsWith(id));
  console.log(id,local.length,'sites, max horizontal offset (m)',Math.max(...local.map(s=>s.offset)).toFixed(3));
}
assert.ok(distances.every(s=>s.offset < 1), "Layout sites must be within one metre of campaign coordinates");
const linked = ({from,to})=>world.lanes.some(l=>(l.a===from && l.b===to)||(l.a===to && l.b===from));
for (const key of ['cross_district_edges','routes']) {
  assert.ok(layout[key].every(linked),key);
  console.log(key,layout[key].filter(linked).length,'of',layout[key].length,'endpoint pairs represented by direct lanes');
}
for (const f of world.fragments) assert.ok(Number.isFinite(f.y),f.id);
console.log(world.fragments.length,'fragment sites,',world.lanes.length,'lanes');
for (const cellSizeM of [2.5,4,8]) {
  const maxGapM = cellSizeM === 8 ? 0.1 : 0.05;
  const {checked,gaps} = checkTerrainSeams(world,{cellSizeM,maxGapM});
  const worst = gaps.reduce((a,b)=>b.gapM>a.gapM?b:a,{gapM:0});
  console.log(cellSizeM,'m terrain grid:',checked,'samples,',gaps.length,'over',maxGapM,'m',worst);
  assert.equal(gaps.length,0,'Terrain error at '+JSON.stringify(worst));
}
