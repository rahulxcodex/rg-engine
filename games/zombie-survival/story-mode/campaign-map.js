// Keep the authored polyline and the surface used by movement in the same units.
export function authoredLanes(layout) {
  const lanes = [];
  const anchors=new Map(layout.anchors.map(site=>[site.id,site]));
  const arrivals=new Map();
  // The map file uses building centres as graph nodes. Clip only the terminal
  // section of each approach to the pad, keeping all intermediate waypoints.
  function approach(points,id){
    const a=anchors.get(id);
    if(!a || points.length<2) return;
    const radius=18;
    const distance=q=>Math.hypot(q.east_m-a.east_m,q.north_m-a.north_m);
    if(distance(points[0])>=radius) return;
    while(points.length>2 && distance(points[1])<=radius) points.shift();
    if(distance(points[1])<=radius) return;
    const [u,v]=points;
    let lo=0,hi=1;
    const at=t=>({east_m:u.east_m+(v.east_m-u.east_m)*t,north_m:u.north_m+(v.north_m-u.north_m)*t});
    for(let n=0;n<28;n++){
      const mid=(lo+hi)/2;
      if(distance(at(mid))<radius) lo=mid;
      else hi=mid;
    }
    const q=points[0]=at(hi);
    if(!arrivals.has(id)) arrivals.set(id,[]);
    arrivals.get(id).push(Math.atan2(q.north_m-a.north_m,q.east_m-a.east_m));
  }
  for (const route of [...layout.routes, ...layout.cross_district_edges]) {
    const points=route.points.slice();
    approach(points,route.from);
    approach(points.reverse(),route.to);
    points.reverse();
    const spans = [];
    let total = 0;
    for (let i=1; i<points.length; i++) {
      const a=points[i-1], b=points[i];
      const dx=b.east_m-a.east_m, dz=b.north_m-a.north_m;
      const len=Math.hypot(dx,dz);
      if (!len) continue;
      spans.push({id:route.id, a:route.from,b:route.to,kind:route.kind,
        x:a.east_m,z:a.north_m,dx,dz,len,start:total,width:route.width_m,mission:route.unlock_mission??0});
      total+=len;
    }
    const bridges=[];
    for (const c of layout.separated_crossings.filter(c=>c.upper_route_id===route.id)) {
      let nearest=Infinity, at=0;
      for(const l of spans){
        const [d,t]=project(l,c.east_m,c.north_m);
        if(d<nearest){ nearest=d; at=l.start+t*l.len; }
      }
      bridges.push({at,height:c.clearance_m});
    }
    for(const l of spans){
      l.rise=t=>{
        const s=l.start+t*l.len, end=Math.min(s,total-s);
        let h=['overhead','lift'].includes(l.kind) && !bridges.length ? Math.min(5,end*.12) : 0;
        for(const b of bridges){
          const ramp=Math.max(1,Math.min(b.at,total-b.at,b.height*7));
          h=Math.max(h,b.height*Math.min(1,end/ramp,1-Math.max(0,Math.abs(s-b.at)-6)/ramp));
        }
        return h;
      };
      lanes.push(l);
    }
  }
  // Join the arrivals along the shortest continuous arc outside the footprint.
  for(const [id,angles] of arrivals){
    const a=anchors.get(id);
    angles.sort((x,y)=>x-y);
    const gaps=angles.map((x,i)=>(angles[i+1]??angles[0]+2*Math.PI)-x);
    const skip=gaps.indexOf(Math.max(...gaps));
    for(const [i,gap] of gaps.entries()){
      if(i===skip || gap<0.001) continue;
      const n=Math.ceil(gap/0.28);
      for(let j=0;j<n;j++){
        const u=angles[i]+gap*j/n,v=u+gap/n;
        const x=a.east_m+18*Math.cos(u),z=a.north_m+18*Math.sin(u);
        const dx=18*(Math.cos(v)-Math.cos(u)),dz=18*(Math.sin(v)-Math.sin(u));
        lanes.push({kind:'service',width:6,x,z,dx,dz,len:Math.hypot(dx,dz),mission:0});
      }
    }
  }
  return lanes;
}

function project(l,x,z) {
  const t=Math.max(0,Math.min(1,((x-l.x)*l.dx+(z-l.z)*l.dz)/(l.len*l.len)));
  return [Math.hypot(x-l.x-l.dx*t,z-l.z-l.dz*t),t];
}

export function indexLanes(lanes) {
  const cells=new Map(), key=(x,z)=>Math.floor(x/64)+256*Math.floor(z/64);
  for(const l of lanes){
    const n=Math.ceil(l.len/24);
    for(let i=0;i<=n;i++){
      const k=key(l.x+l.dx*i/n,l.z+l.dz*i/n);
      for(let a=-1;a<=1;a++) for(let b=-1;b<=1;b++){
        const id=k+a+256*b;
        if(!cells.has(id)) cells.set(id,new Set());
        cells.get(id).add(l);
      }
    }
  }
  const empty=[];
  function distance(x,z,paved=false){
    let best=Infinity;
    for(const l of cells.get(key(x,z))??empty){
      if(paved && l.kind && !['road','service'].includes(l.kind)) continue;
      const [d]=project(l,x,z);
      best=Math.min(best,d+4-(l.width??8)/2);
    }
    return Math.max(0,best);
  }
  function deck(x,z,previous=0){
    let height=0,delta=Infinity;
    for(const l of cells.get(key(x,z))??empty){
      if(!l.rise) continue;
      const [d,t]=project(l,x,z);
      if(d>l.width/2) continue;
      const h=l.rise(t), gap=Math.abs(previous-h);
      if(gap<delta && gap<0.55){height=h;delta=gap;}
    }
    return height;
  }
  return {distance,deck};
}
