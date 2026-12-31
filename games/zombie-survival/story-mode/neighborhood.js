import { buildNeighborhood } from '../neighborhood.js';

export function populateCampaign(T,scene,world) {
  // Share the instanced shells, but keep the campaign's own terrain, roads,
  // encounter corridor, vehicle spawns and navigation clearances.
  const heightAt = world.ground;
  const hubs=world.sites.filter(s=>s.kind==='anchor').map(s=>({id:s.id,east_m:s.x,north_m:s.z}));
  world.neighborhood = buildNeighborhood(T, scene, {
    compact: true,
    // Append a second ring after the original lots to preserve saved door IDs.
    sites: [...hubs,...hubs.map(h=>({...h,outskirts:true}))],
    objects: world.sites.map(s=>({role:s.room?'homes':'anchors',x:s.x,z:s.z})),
  }, {
    height:heightAt, routeDistance:world.roadDist,
    exclude(x,z,pad) {
      return world.scenery?.some(t=>Math.abs(t.x-x)<pad+4 && Math.abs(t.z-z)<pad+4) || world.water.depth(x,z)>0 || (x>910 && x<1725 && z>900 && z<1430) ||
        world.trees.some(t=>Math.abs(t.x-x)<pad && Math.abs(t.z-z)<pad);
    },
    normalAt(x,z,r) {
      const dx=heightAt(x+r,z)-heightAt(x-r,z), dz=heightAt(x,z+r)-heightAt(x,z-r);
      return [0,2*r/Math.hypot(dx,dz,2*r),0];
    },
  }, {});
}
