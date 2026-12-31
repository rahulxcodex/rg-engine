// Run after export_valley.py --split-districts. Compare attached meshes as
// well as the named roots, without decoding textures or starting a GPU.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const pkg = new URL('../pkg/',import.meta.url);
const manifest = JSON.parse(readFileSync(new URL('catalog_manifest.json',pkg)));
function readCatalog(path) {
  const glb = readFileSync(new URL(path,pkg));
  assert.equal(glb.toString('ascii',0,4),'glTF');
  assert.equal(glb.readUInt32LE(8),glb.length);
  const {nodes,meshes,accessors} = JSON.parse(glb.toString('utf8',20,20+glb.readUInt32LE(12)));
  function describe(node) {
    const mesh = meshes[node.mesh];
    return {
      name:node.name,
      vertices:mesh?.primitives.map(p=>accessors[p.attributes.POSITION].count),
      children:(node.children ?? []).map(i=>describe(nodes[i])),
    };
  }
  return new Map(nodes.map(node=>[node.name,describe(node)]));
}
const full = readCatalog('catalog.glb');
const seen = new Set();
function verify(pack,entries) {
  const split = readCatalog('districts/'+pack+'.glb');
  for (const {nodeName} of entries) {
    assert.ok(!seen.has(nodeName),nodeName);
    seen.add(nodeName);
    assert.ok(full.has(nodeName),nodeName);
    assert.deepEqual(split.get(nodeName),full.get(nodeName),nodeName);
  }
}
verify('homes_shared',manifest.homePrototypes);
for (const [id,entries] of Object.entries(manifest.districts)) verify('district_'+id,entries);
assert.equal(seen.size,manifest.totalObjects);
console.log('Verified',seen.size,'catalog roots and their attached meshes');
