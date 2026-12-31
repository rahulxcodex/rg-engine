// Fixed landmarks, independent of streaming order and graphics preset.
export function deerSites(world) {
  const herd = [];
  for (const site of world.sites) {
    for (let i = 0; i < 12; i++) {
      const a = i * 2.4 + site.x;
      const x = site.x + Math.sin(a)*25, z = site.z + Math.cos(a)*25;
      if (world.blocked(x,z,1) || world.onRoad(x,z) || world.water.depth(x,z)>0 ||
          herd.some(d => Math.hypot(d.x-x,d.z-z)<45)) continue;
      herd.push({id:site.id,x,z,y:world.ground(x,z)});
      break;
    }
  }
  return herd;
}

export function fieldShot(world, fight, p, solid, range, ballisticAt) {
  const dx = Math.sin(p.yaw), dz = Math.cos(p.yaw);
  const nearby = world.herd.filter(d => Math.hypot(d.x-p.x,d.z-p.z)<range+1 &&
    !Object.hasOwn(fight.downDeer ?? {},d.id));
  const event = {tick:fight.ticks,dx,dz};
  for (const d of nearby) {
    if (Math.hypot(d.x-p.x,d.z-p.z)<30) d.alert = fight.ticks;
  }
  // Sample the same trajectory as infected hits. Stop at terrain or cover.
  for (let distance=.08; distance<range; distance+=.08) {
    const x=p.x+dx*distance, z=p.z+dz*distance;
    const y=ballisticAt(distance)?.impactY;
    if (!Number.isFinite(y)) break;
    const height=y-world.ground(x,z);
    if (height<=0) return {kind:'earth',x,y,z,distance,...event};
    if (height<7 && solid(x,z)) {
      const tree=world.trees.find(t=>t.type!=='rocks' && Math.abs(x-t.x)<.36 && Math.abs(z-t.z)<.36);
      const kind=tree?'bark':solid.material(x,z)==='timber'?'timber':'masonry';
      return {kind,x,y,z,distance,...event};
    }
    for (const d of nearby) {
      const h=y-d.y, side=Math.abs(x-d.x), along=z-d.z;
      if (side>.24 || Math.abs(along)>.69) continue;
      if ((h>.48 && h<1.06) || (along>.24 && h>=1.06 && h<1.56)) {
        fight.downDeer ??= {};
        fight.downDeer[d.id]=fight.ticks;
        return {kind:'deer',x,y,z,distance,...event};
      }
    }
  }
}
