import { acknowledgeHelpers, choirDialogue, closingDialogue, contactDialogue, departureCode, errandDialogue, fieldDialogue, jobDialogue, quietPad } from './field-dialogue.js';
import { effects } from './recordings.js';
import { spokenLines } from './voice-p06.js';
import { jobOptions, certificateSummary, musterSummary, scriptLines, districtBed } from './campaign-prompts.js';
import { phaseTarget } from './phase4-5-field.js';
import { advanceCoach, shadowCourier, arenaStep, checkAction, exposeLane, fieldHint, weakPoint } from './rail-port.js';
import { availableJobs, targetFor, escortReady, escortResidents, advanceCart } from './phase1-field.js';
import { phase67Target } from './phase6-7-field.js';
import { phase89Target } from './phase8-9-field.js';
import { phase10Target } from './phase10-field.js';
import {
  BOSS_SPECS,
  activeBossWaypoint,
  bossEncounterActions,
  createBossEncounter,
  enableSlowerTells,
  performBossAction,
  stepBossEncounter,
} from './boss-encounters.js';
import {
  createTaskState,
  isSustainedTask,
  performTaskAction,
  stepTask,
  taskActions,
} from './p0-field-engine.js';
import {
  createSideTaskState,
  formatStepLabel,
  isSideStoryTask,
  stepSideTask,
  tickSideTask,
} from './side-stories-field.js';
import { beginUse, advanceUse } from './supplies.js';
import { crashResponse } from './body-motion.js';
import { fieldShot } from './field-wildlife.js';
import { plantGroves } from './groves.js';
import { recordCast } from './cast-state.js';
import { notes, loseCase, recoverCase } from './west-road.js';
import { selectUtility, releaseItem, stepItems, utilities } from './field-items.js';
import {authoredLanes,indexLanes} from './campaign-map.js';
import {districtWave} from './campaign-encounters.js';
import { rollPage } from './evacuation.js';
import { placements } from './district-layout.js';
import { shorelines } from './valley-water.js';
import { districtSubtitle } from './district-dialogue.js';
import { issue, orders, enqueue, enqueueHud, follow, advancePeople, castPositions } from './people-p06.js';
import { ladder, inspectLine, encounter, restoreEncounter, combat, tick, sound, clear, getLastCombatEffect } from './encounter.js';
import { soundscape, updateLev } from './soundscape.js';
import { stepEffect } from './effect-events.js';
import { dispatch, dispatchEffects, dispatchVoice } from './dispatch.js';
import {
  STAND_EYE_M,
  STAND_HEIGHT_M,
  computeInjuryFeedback,
  severityFromHp,
  stepJump,
  stepPosture,
  stepStamina,
} from './movement-p03.js';
import { ADS_SENSITIVITY_SCALE } from './combat-p04.js';
// Metres, +X east, +Z north. Sample the same diagonal as the rendered mesh.
const clamp = (x, max) => Math.max(0, Math.min(max, x));
export function landscape({ cols, rows, step, heights, sites, homes, roads, fragments }, layout = null) {
  const width = (cols - 1) * step,
    depth = (rows - 1) * step;
  function elevation(x, z) {
    const u = clamp(x, width) / step,
      v = clamp(z, depth) / step;
    const i = Math.min(Math.floor(u), cols - 2),
      j = Math.min(Math.floor(v), rows - 2);
    const k = j * cols + i,
      a = u - i,
      b = v - j;
    const sw = heights[k],
      se = heights[k + 1],
      nw = heights[k + cols],
      ne = heights[k + cols + 1];
    return a + b <= 1
      ? sw + (se - sw) * a + (nw - sw) * b
      : ne + (nw - ne) * (1 - a) + (se - ne) * (1 - b);
  }
  const doors = [];
  const walls = [],
    trees = [],
    lanes = [];
  const byId = new Map(sites.map((s) => [s.id, s]));
  const sizes = {
    TwoUp: [8.8, 7.6],
    Rail: [11.4, 7],
    Flood: [8.4, 8.2],
    WalkUp: [10.6, 8.8],
    Quarry: [9.6, 7.2],
    Keeper: [7.8, 6.8],
  };
  for (const s of sites) {
    const { id, x, z, kind } = s;
    s.y = elevation(x, z);
    const clinic = id === 'I1',
      deni = id === 'I01';
    s.model = homes[id] ?? (kind === 'outpost' ? 'HOME_Keeper_Cabin_Adapted' : s.name);
    s.room = kind !== 'anchor' || clinic;
    s.floor = clinic ? 0.24 : deni ? 0.32 : 0.5;
    const wall = (dx, dz, w, d, level) => walls.push({ x: x + dx, z: z + dz, w, d, level, timber: !clinic && Math.min(w,d) <= 0.2 });
    if (!s.room) continue;
    s.size = sizes[s.model.split('_')[1]];
    s.w = clinic ? 16 : 10;
    s.d = clinic ? 12.5 : deni ? 12 : 8;
    const hx = s.w / 2,
      hz = s.d / 2;
    function across(at, left, right, gaps, level) {
      for (const [center, gap] of gaps) {
        const end = center - gap / 2;
        wall((left + end) / 2, at, end - left, 0.18, level);
        left = center + gap / 2;
      }
      wall((left + right) / 2, at, right - left, 0.18, level);
    }
    for (const sign of [-1, 1]) {
      doors.push({x:x+(deni && sign>0 ? 1.2 : 0), z:z+sign*(hz-0.1),
        sign, width:clinic ? 2 : 1.06, floor:s.y+s.floor, open:true});
      wall(sign * (hx - 0.1), 0, 0.2, s.d);
      across(sign * (hz - 0.1), -hx, hx, [[deni && sign > 0 ? 1.2 : 0, clinic ? 2 : 1.06]]);
    }
    if (deni) {
      across(-3.1, -hx, hx, [[0, 1.15]], false);
      wall(-0.3, -1.11, 0.14, 3.98, false);
      wall(-0.3, 3.96, 0.14, 4.06, false);
      across(2.2, -4.72, -0.3, [[-2.52, 0.95]], false);
      wall(0, -5.9, 10, 0.2, true);
      wall(0, 5.9, 10, 0.2, true);
    } else if (clinic) {
      across(-0.2, -hx, hx, [
        [-4.46, 1.15],
        [-0.06, 2.2],
        [4.74, 1.15],
      ]);
      wall(-1.8, 3, 0.16, 6.4);
      wall(2.2, 3, 0.16, 6.4);
    } else {
      const [w, d] = s.size;
      wall(-5 + 10 / w, 8 / d, 11 / w, 16 / d);
      wall(5 - 12 / w, 8 / d, 12 / w, 5.6 / d);
      wall(-5 + 3.9 / w, -14.4 / d, 4.3 / w, 12.8 / d);
    }
  }
  const links = roads.slice();
  // Bucket sites into 64 m cells so pad blending queries only immediate neighbours.
  const siteBuckets = new Map();
  for (const s of sites) {
    const key = Math.floor(s.x / 64) + 256 * Math.floor(s.z / 64);
    if (!siteBuckets.has(key)) siteBuckets.set(key, []);
    siteBuckets.get(key).push(s);
  }
  // Level each building pad by smooth IDW blend across nearby sites.
  const smooth = (t) => t * t * (3 - 2 * t);
  const water = shorelines(byId, elevation);
  function ground(x, z) {
    // Sample the same one-metre triangles as the steep shoreline mesh.
    if ((!Number.isInteger(x) || !Number.isInteger(z)) && water.pools.some(pool=>
        Math.abs(pool.x-x)<pool.width/2+6 && Math.abs(pool.z-z)<pool.length/2+6)) {
      const a=Math.floor(x), b=Math.floor(z), u=x-a, v=z-b;
      const se=ground(a+1,b), nw=ground(a,b+1);
      return u+v<=1 ? ground(a,b)*(1-u-v)+se*u+nw*v :
        ground(a+1,b+1)*(u+v-1)+nw*(1-u)+se*(1-v);
    }
    return water.terrain(x, z, dryGround(x, z));
  }
  function dryGround(x, z) {
    // Shallow bypass east of the parking lane, with a smooth C1 return to pad level.
    const dx = smooth(Math.max(0, 1 - Math.abs(x - 983) / 10));
    const dz = smooth(Math.max(0, 1 - Math.abs(z - 975) / 16));
    const h = elevation(x, z) - dx * dz * 0.9;
    const key = Math.floor(x / 64) + 256 * Math.floor(z / 64);
    let wSum = 0,
      ySum = 0,
      minR = 36;
    for (let j = -1; j <= 1; j++)
      for (let i = -1; i <= 1; i++) {
        const list = siteBuckets.get(key + i + j * 256);
        if (!list) continue;
        for (const s of list) {
          if (Math.abs(s.x - x) >= 36 || Math.abs(s.z - z) >= 36) continue;
          const r = Math.hypot(s.x - x, s.z - z);
          if (r < 36) {
            if (r < 1e-4) return s.y;
            const t = 1 - smooth(clamp((r - 12) / 24, 1));
            const w = (t + 1e-6) / (r * r);
            wSum += w;
            ySum += w * s.y;
            if (r < minR) minR = r;
          }
        }
      }
    if (wSum === 0) return h;
    const padY = ySum / wSum;
    return padY + (h - padY) * smooth(clamp((minR - 12) / 24, 1));
  }
  for (const s of sites) {
    if (s.kind !== 'anchor') continue;
    links.push([s.id, s.id[0] + ((Number(s.id[1]) % 4) + 1), 0]);
  }
  for (const [a, b, mission] of links) {
    const start = byId.get(a),
      end = byId.get(b);
    const dx = end.x - start.x,
      dz = end.z - start.z;
    lanes.push({ a, b, mission, x: start.x, z: start.z - 23, dx, dz, len: Math.hypot(dx, dz) });
  }
  // The district ring misses both the spawn and the clinic entrance.
  for (const [x, z, dx, dz] of [
    [943, 935, 0, 110],
    [943, 948, 16, 0],
    [943, 972, 33, 0],
    [976, 972, 9, 20],
    [987, 1013, 680, 372],
  ]) {
    lanes.push({ x, z, dx, dz, len: Math.hypot(dx, dz), mission: 0 });
  }
  if (layout) lanes.splice(0, links.length, ...authoredLanes(layout));
  const routes = indexLanes(lanes);
  const roadDist = routes.distance;
  const onRoad = (x,z,halfWidth=4) => roadDist(x,z)<halfWidth;
  // Shared crowned road surface height (6 m asphalt + 1 m shoulders each side).
  const roadHeight = (x, z) => {
    const d = roadDist(x, z);
    const h = ground(x, z);
    if (d <= 3) return h + 0.08 - 0.06 * (d / 3) * (d / 3);
    if (d <= 4) return h + 0.02 * (1 - (d - 3));
    return h;
  };
  let seed = 71;
  const rand = () => (seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0) / 4294967296;
  for (const s of sites)
    for (let i = 0; i < 38; i++) {
      const a = rand() * Math.PI * 2,
        r = 15 + rand() * 90;
      const x = s.x + r * Math.cos(a),
        z = s.z + r * Math.sin(a);
      if (
        x < 0 ||
        z < 0 ||
        x > width ||
        z > depth ||
        onRoad(x, z) ||
        sites.some((q) => Math.hypot(q.x - x, q.z - z) < 14) ||
        Math.hypot(x - 940.5, z - 979) < 9 ||
        Math.abs(x - s.x) < 5
      )
        continue;
      const rock = i === 0;
      trees.push({
        x,
        z,
        y: ground(x, z),
        type: rock ? 'rocks' : rand() < 0.6 ? 'pine' : 'birch',
        size: rock ? 0.42 : 0.6 + rand() * 0.55,
        angle: a,
      });
      walls.push({ x, z, w: rock ? 3 : 0.44, d: rock ? 3 : 0.44 });
    }
  // Biome-clustered forest canopy groves (item 020) preserving road and escape clearances.
  for (const [cx, cz, biome, count] of [
    [1170, 1120, 'mixed', 18],
    [2550, 4600, 'pine', 16],
    [1330, 3040, 'karst', 10],
  ]) {
    for (let i = 0; i < count; i++) {
      const a = rand() * Math.PI * 2;
      const r = 10 + rand() * 58;
      const x = cx + r * Math.cos(a);
      const z = cz + r * Math.sin(a);
      if (
        x < 0 ||
        z < 0 ||
        x > width ||
        z > depth ||
        onRoad(x, z, 5.5) ||
        sites.some((q) => Math.hypot(q.x - x, q.z - z) < 14) ||
        trees.some((t) => Math.hypot(t.x - x, t.z - z) < 4.5)
      )
        continue;
      const type = biome === 'pine' ? 'pine' : rand() < (biome === 'karst' ? 0.35 : 0.55) ? 'pine' : 'birch';
      trees.push({ x, z, y: ground(x, z), type, size: 0.68 + rand() * 0.45, angle: a });
      walls.push({ x, z, w: 0.44, d: 0.44 });
    }
  }
  // Leave both sides of the garden line and the attic access clear.
  walls.push({ x: 1680, z: 1398, w: 5, d: 4 });
  for (const [x, z] of [
    [1200, 1120],
    [1420, 1240],
    [1670, 1388],
  ])
    walls.push({ x, z: z - 2.6, w: 4, d: 2.5 });
  walls.push({ x: 976, z: 977, w: 2.2, d: 4.7 });
  for (const [id, , dx, dz, w, d] of placements) {
    const site = byId.get(id);
    if (site) walls.push({ x: site.x + dx, z: site.z + dz, w, d });
  }
  const scenery = [];
  if (layout) for (const item of [...layout.vehicles,...layout.extra_structures]) {
    // The hatchback, utility van and pickup have movable, save-owned models.
    if (['VEH_I1_WestRoad_Hatchback','VEH_H1_UtilityVan_Named','VEH_E1_ServicePickup'].includes(item.id)) continue;
    const x=item.east_m,z=item.north_m;
    const name=item.glb_rel_path.split('/').pop().slice(0,-4);
    if (!item.model && placements.some(([id,type])=>id===item.anchor && name==='p6_art21_'+type)) continue;
    const yaw=item.rot_rad??0;
    const length=item.anchor ? 4.6 : 8, width=item.anchor ? 2 : 8;
    scenery.push({x,z,yaw,length,width,name:item.model??name,id:item.id});
    const c=Math.abs(Math.cos(yaw)),s=Math.abs(Math.sin(yaw));
    walls.push({x,z,w:width*c+length*s,d:length*c+width*s});
  }
  // Append after all entrances so older saves retain their door indices.
  for (const site of sites) {
    if (!site.room || !homes[site.id]) continue;
    const x = site.x, z = site.z - site.d/2 - 3;
    if (roadDist(x,z) < 4 || walls.some(w => Math.abs(w.x-x)<w.w/2+3 && Math.abs(w.z-z)<w.d/2+0.6)) continue;
    const floor = ground(x,z);
    if ([-2.7,2.7].some(dx => Math.abs(ground(x+dx,z)-floor)>0.2)) continue;
    doors.push({x,z,floor,width:1.8,sign:-1,gate:true,open:true});
    for (const side of [-1,1]) walls.push({x:x+side*1.8,z,w:1.8,d:0.12,timber:true});
  }
  const buckets = new Map();
  function indexWall(w) {
    const key = Math.floor(w.x / 32) + 256 * Math.floor(w.z / 32);
    if (!buckets.has(key)) buckets.set(key, []);
    buckets.get(key).push(w);
  }
  walls.forEach(indexWall);
  function doorAt(x,z,r) {
    return doors.find(d => !d.open && Math.abs(d.x-x)<d.width/2+r && Math.abs(d.z-z)<0.06+r);
  }
  function material(x,z) {
    if (doorAt(x,z,0.05) || neighborhood?.isDoorAt?.(x,z,0.05)) return 'timber';
    const key = Math.floor(x/32)+256*Math.floor(z/32);
    for (let i=-1;i<=1;i++) for(let j=-1;j<=1;j++) {
      for(const w of buckets.get(key+i+j*256) ?? []) {
        if (!w.level && Math.abs(x-w.x)<w.w/2+0.05 && Math.abs(z-w.z)<w.d/2+0.05)
          return w.timber ? 'timber' : 'solid';
      }
    }
    return 'solid';
  }
  let neighborhood;
  function blocked(x, z, r = 0.26, upstairs = false) {
    if (neighborhood?.blocked(x,z,r)) return true;
    if (!upstairs && doorAt(x,z,r)) return true;
    if (x < 0 || x > width || z < 0 || z > depth) return true;
    const key = Math.floor(x / 32) + 256 * Math.floor(z / 32);
    for (let j = -1; j <= 1; j++)
      for (let i = -1; i <= 1; i++) {
        if (
          buckets
            .get(key + i + j * 256)
            ?.some(
              (w) =>
                (w.level === undefined || w.level === upstairs) &&
                Math.abs(x - w.x) < w.w / 2 + r &&
                Math.abs(z - w.z) < w.d / 2 + r,
            )
        )
          return true;
      }
    return sites.some(
      (s) => !s.room && Math.abs(x - s.x) < (s.hx ?? 6) + r && Math.abs(z - s.z) < (s.hz ?? 5) + r,
    );
  }
  function move(p, dx, dz, extra = () => false) {
    const deni = byId.get('I01');
    const free = (x, z) => {
      // Enter and leave the stair flight at the landings, never through a side rail.
      if (z > deni.z - 1.35 && z < deni.z + 2.7 && (p.upstairs || p.stairs)) {
        const centre = deni.x + 2.15;
        if (Math.abs(centre - x) < 0.59 !== Math.abs(centre - p.x) < 0.59) return false;
        if (p.upstairs && p.z <= deni.z - 1.35 && Math.abs(centre - x) < 0.59) return false;
      }
      return !blocked(x, z, 0.22, p.upstairs) && !extra(x, z);
    };
    if (free(p.x + dx, p.z)) p.x += dx;
    if (free(p.x, p.z + dz)) p.z += dz;
  }
  for (const f of fragments) {
    const s = byId.get(f.anchor);
    Object.assign(f, { x: s.x, z: s.z - 12, y: s.y });
  }
  return {
    sites, layout, scenery, deck:routes.deck,
    byId,
    water,
    ground,
    elevation,
    roadHeight,
    roadDist,
    blocked,
    doors,
    set neighborhood(value) {
      // Place woodland after houses so pre-existing saves keep their panel indices.
      if (!neighborhood && value?.footprints) {
        const first=walls.length;
        plantGroves({width,depth,ground,water,roadDist,sites,walls,trees,footprints:value.footprints});
        for (let i=first;i<walls.length;i++) indexWall(walls[i]);
      }
      neighborhood=value;
    },
    get neighborhood() { return neighborhood; },
    material,
    move,
    trees,
    walls,
    lanes,
    onRoad,
    fragments,
    width,
    depth,
  };
}

// Camera and ballistics must sample each actor's own landing or stair tread.
export function roomHeight(site, actor) {
  const base = site.y + site.floor;
  if (site.id !== 'I01') return base;
  if (actor.upstairs) return site.y + 3.05;
  const z = actor.z - site.z;
  if (actor.stairs && Math.abs(actor.x - site.x - 2.15) < 0.59 && z >= -1.35 && z <= 2.7)
    return base + (2.73 * (z + 1.35)) / 4.05;
  return base;
}

// North-up valley overview. Follow world coordinates even across district seams.
function drawAtlas(canvas, world, player, target) {
  const ctx = canvas.getContext('2d');
  const scale = canvas.width / world.width;
  const x = east => east * scale;
  const y = north => canvas.height - north * scale;
  ctx.fillStyle = '#0c181bf5';
  ctx.fillRect(0, 0, canvas.width, canvas.height);
  ctx.strokeStyle = '#526866';
  ctx.lineWidth = 1;
  ctx.beginPath();
  for (const lane of world.lanes) {
    ctx.moveTo(x(lane.x), y(lane.z));
    ctx.lineTo(x(lane.x + lane.dx), y(lane.z + lane.dz));
  }
  ctx.stroke();
  ctx.font = 'bold 17px system-ui';
  for (const {id, name, bounds_m: [west, south, east, north]} of world.layout.districts) {
    ctx.strokeStyle = '#879689';
    ctx.strokeRect(x(west), y(north), x(east-west), x(north-south));
    ctx.fillStyle = '#e1dbc2';
    ctx.fillText(id + '  ' + name, x(west)+9, y(north)+22, x(east-west)-18);
  }
  ctx.font = 'bold 13px system-ui';
  for (const site of world.sites) {
    if (site.kind !== 'anchor') continue;
    ctx.fillStyle = '#bbd2c8';
    ctx.fillRect(x(site.x)-3, y(site.z)-3, 6, 6);
    const offset = site.id === 'I1' ? -26 : 6;
    ctx.fillText(site.id, x(site.x)+offset, y(site.z)+4);
  }
  if (target) {
    ctx.strokeStyle = '#ffd783';
    ctx.lineWidth = 3;
    ctx.beginPath();
    ctx.arc(x(target.x), y(target.z), 12, 0, Math.PI*2);
    ctx.stroke();
  }
  ctx.save();
  ctx.translate(x(player.x), y(player.z));
  ctx.rotate(player.yaw);
  ctx.fillStyle = '#62fff1';
  ctx.strokeStyle = '#091517';
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(0,-11);
  ctx.lineTo(8,8);
  ctx.lineTo(0,5);
  ctx.lineTo(-8,8);
  ctx.closePath();
  ctx.fill();
  ctx.stroke();
  ctx.restore();
}

// North-up local road map. Show nearby fragments only inside the atlas hint radius.
function drawMap(canvas, world, p, state, target, fight) {
  const ctx = canvas.getContext('2d');
  if (canvas.dataset.overview) return drawAtlas(canvas, world, p, target);
  const zoom = state.travel.occupied === null ? 1.2 : 0.62;
  const x = (q) => 90 + (q.x - p.x) * zoom,
    y = (q) => 90 - (q.z - p.z) * zoom;
  ctx.fillStyle = '#102328e3';
  ctx.clearRect(0, 0, 180, 180);
  ctx.fillRect(0, 0, 180, 180);
  ctx.lineWidth = 3;
  for (const l of world.lanes) {
    ctx.strokeStyle = l.mission && state.mission && l.mission >= state.mission ? '#594c43' : '#829897';
    ctx.beginPath();
    ctx.moveTo(x(l), y(l));
    ctx.lineTo(x(l) + l.dx * zoom, y(l) - l.dz * zoom);
    ctx.stroke();
  }
  ctx.font = 'bold 12px system-ui';
  for (const s of world.sites) {
    if (Math.abs(x(s) - 90) > 92 || Math.abs(y(s) - 90) > 92) continue;
    ctx.fillStyle = s === target ? '#ffd783' : s.room ? '#afcaba' : '#e8e2cb';
    ctx.fillRect(x(s) - 4, y(s) - 4, 8, 8);
    ctx.fillText(s.id, x(s) + 6, y(s) + 4);
  }
  ctx.fillStyle = '#f8ae5c';
  for (const q of state.travel.parked) ctx.fillRect(x(q) - 3, y(q) - 5, 6, 10);
  for (const f of world.fragments) {
    if (!state.fragments.includes(f.index) && Math.hypot(f.x - p.x, f.z - p.z) <= 8)
      ctx.fillText(f.id, x(f), y(f) - 7);
  }
  if (fight) {
    for (const w of fight.walkers)
      if (w.hp > 0) {
        ctx.fillStyle = w.windup ? 'white' : '#ed7054';
        ctx.fillRect(x(w) - 2, y(w) - 2, 4, 4);
      }
    if (fight.rally && fight.order !== 'Come') {
      ctx.fillStyle = '#80ffdd';
      ctx.fillRect(x(fight.rally)-3, y(fight.rally)-3, 6, 6);
      ctx.fillText('Inez', x(fight.rally)+5, y(fight.rally));
    }
    if (fight.pulse) {
      ctx.strokeStyle = '#ffda83';
      ctx.beginPath();
      ctx.arc(x(fight.noise), y(fight.noise), (180 - fight.pulse) * 0.2, 0, Math.PI * 2);
      ctx.stroke();
    }
  }
  if (state.phase6?.flood_overlay_active) {
    ctx.strokeStyle = 'rgba(72, 165, 220, 0.6)';
    ctx.lineWidth = 3;
    ctx.strokeRect(2, 2, 104, 104);
  }
  if (state.phase9?.volunteer_overlay_unlocked) {
    ctx.fillStyle = '#9be8a8';
    ctx.fillText('Notes', 6, 102);
  }
  if (target) {
    ctx.strokeStyle = '#ffd783';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.arc(x(target), y(target), 6, 0, Math.PI * 2);
    ctx.stroke();
  }
  ctx.fillStyle = 'white';
  ctx.fillText('N', 85, 14);
  ctx.save();
  ctx.translate(90, 90);
  ctx.rotate(p.yaw);
  ctx.beginPath();
  ctx.moveTo(0, -9);
  ctx.lineTo(6, 6);
  ctx.lineTo(0, 3);
  ctx.lineTo(-6, 6);
  ctx.fill();
  ctx.restore();
}

const decisions = {
  M04: ['Clinic lights', 'Market refrigeration'],
  M16: ['Publish names', 'Seal names'],
  M22: ['Admit the cut', 'Private copy with Saye'],
  M27: ['Hand brake', 'Powered switch'],
  M29: ['Give the tag', 'Keep as evidence'],
  M30: ['Keep Saye under observation', 'Hand seal to council'],
  M34: ['Nara', 'Inez'],
  M36: ['Experienced scouts lead', 'Healthy volunteers rear'],
};
const cottage = [
  ['Knock twice', 'Force door'],
  ['Lift ladle', 'Pull drawer'],
  ['Turn radio down', 'Leave radio high'],
  ['Avoid loose tread', 'Let it creak'],
  ['Return meter', 'Borrow meter'],
];

export async function openWalk(canvas, data, report, host) {
  const audio = soundscape();
  const response = await fetch('./pkg/campaign.json');
  if (!response.ok) throw Error('Campaign map missing');
  const world = landscape(data, await response.json());
  const { renderer, exposureAt, fittings, shelter, jobs, stops } = await import('./pkg/valley-render.js');
  const [draw, routes, p4Stops, p4Jobs, p5Stops, p5Jobs, p6Stops, p6Jobs, p7Stops, p7Jobs, p8Stops, p9Stops, p10Stops] = await Promise.all([
    renderer(canvas, world),
    fetch('./pkg/routes.json').then((r) => r.json()),
    fetch('./phase4-stops.json').then((r) => r.json()),
    fetch('./phase4-jobs.json').then((r) => r.json()),
    fetch('./phase5-stops.json').then((r) => r.json()),
    fetch('./phase5-jobs.json').then((r) => r.json()),
    fetch('./phase6-stops.json').then((r) => r.json()),
    fetch('./phase6-jobs.json').then((r) => r.json()),
    fetch('./phase7-stops.json').then((r) => r.json()),
    fetch('./phase7-jobs.json').then((r) => r.json()),
    fetch('./phase8-stops.json').then((r) => r.json()),
    fetch('./phase9-stops.json').then((r) => r.json()),
    fetch('./phase10-stops.json').then((r) => r.json()),
  ]);
  const el = (id) => document.getElementById(id);
  const select = el('walk-site'),
    message = el('walk-message'),
    actions = el('walk-actions');
  const p = { x: 0, z: 0, yaw: 0, pitch: 0, upstairs: false, ads: false };
  const distance = (s) => Math.hypot(s.x - p.x, s.z - p.z);
  const nearest = (list) => list.reduce((a, b) => (distance(a) < distance(b) ? a : b));
  const keys = new Set(),
    held = (key) => Number(keys.has(key));
  const read = () => JSON.parse(host.room().travel_state());
  let state = read(),
    campaign = false,
    dirty = true,
    speed = 0,
    last = 0,
    credit = 0;
  const driving = () => campaign && state.travel.occupied !== null;
  let fight = restoreEncounter(state.travel.opening.encounter),
    paused = false,
    intro = 0,
    crouched = false;
  const stamina = { value: 100, exhausted: false, delayTicks: 0 };
  const posture = { posture: 'stand', capsuleHeightM: STAND_HEIGHT_M, eyeHeightM: STAND_EYE_M };
  const jump = { yM: 0, vyMps: 0, grounded: true, lastImpactSpeedMps: 0, coyoteTicks: 4 };
  const tracking = () => jobs[fight.job]?.tasks[state.travel.opening.jobs[fight.job]];
  const active = () => campaign && ((state.mission >= 1 && state.mission <= 12) || !!tracking());
  const dispatching = () => active() && !state.travel.opening.dispatch_seen;
  const fence = (x, z) => active() && state.mission <= 2 && Math.abs(x - 1690) < 2.22 && Math.abs(z - 1385) < 0.26;
  const solid = (x, z) => fence(x, z) || world.blocked(x, z, 0.05) || parkedAt(x, z, undefined, 0.05);
  solid.material = (x,z) => fence(x,z) || parkedAt(x,z,undefined,0.05) ? 'solid' : world.material(x,z);
  let command = 0, heldFire = false, fieldState = null;
  const armed = () => campaign && !driving() && !dispatching() && !paused && !host.paused() && fight.hp > 0;
  let selected;
  const surfaceAt = (x, z, actor = {x,z}) => {
    for (const s of world.sites) {
      if (s.room && Math.abs(x - s.x) < s.w / 2 && Math.abs(z - s.z) < s.d / 2) {
        return roomHeight(s, actor);
      }
    }
    return world.neighborhood?.floorAt?.(x, z) ?? world.ground(x, z)+(actor.deck??0);
  };
  function fieldStep() {
    if (fight.impacts?.length) {
      fight.impacts=fight.impacts.filter(hit=>fight.ticks-hit.tick<=36);
      dirty=true;
    }
    if (world.herd.some(d=>fight.ticks-(fight.downDeer?.[d.id] ?? d.alert)<62)) dirty=true;
    const impact = stepItems(fight, solid, surfaceAt);
    if (impact) {
      audio.play(impact === 'IC05' ? 'shot' : 'metal');
      dirty = true;
    }
    if (fight.projectile || fight.utilities?.length) dirty = true;
    const request = local.useTick!=null ? 0 : command || (heldFire ? 4 : 0);
    command = 0;
    const cast = fieldState?.winding || request;
    const input = {command: request, aimed: !!p.ads, moving:p.speed>0, sprint:p.speed>5,
      hurt:fight.hurt===42, disabled:driving() || fight.hp<=0};
    const dot = q => Math.cos(Math.atan2(q.x-p.x,q.z-p.z)-p.yaw);
    if (cast===1) {
      let best=19;
      state.travel.parked.forEach((car,i)=>{
        const d=distance(car);
        if (d<best && dot(car)>0 && Math.abs(Math.sin(Math.atan2(car.x-p.x,car.z-p.z)-p.yaw))*d<1.6 &&
            clear(p,car,(x,z)=>world.blocked(x,z,0.05)||parkedAt(x,z,i,0.05))) {
          input.car=[i+1,d,dot(car)];
          best=d;
        }
      });
    }
    if (cast===3) {
      input.walkers=[];
      fight.walkers.forEach((w,i)=>{
        if (w.hp>0 && !(w.resistUntil>fight.ticks) && distance(w)<=5 && clear(p,w,solid))
          input.walkers.push([i+1,distance(w),dot(w)]);
      });
    }
    const prev=fieldState;
    const result=fieldState=JSON.parse(host.room().field_tick(JSON.stringify(input)));
    const gear = 'gear_' + result.weapon_id?.toLowerCase();
    if (result.fired) {
      const aim={...p,yaw:p.yaw+result.spread[0],pitch:p.pitch+result.spread[1]};
      fight.rounds=result.rounds+1;
      message.textContent=combat(fight,aim,'KeyF',solid,false,posture.eyeHeightM+jump.yM,result,surfaceAt,
        (range,arc)=>fieldShot(world,fight,aim,solid,range,arc)) ?? '';
      const q = targetFor(stops,jobs,state.travel.opening,fight);
      if (q?.damage && distance(q) <= result.range &&
          weakPoint(q,fight,result,dot(q)>0.96 && clear(p,q,solid)))
        message.textContent = fieldHint(q,fight);
      audio.play(effects.has(gear + '_attack') ? gear + '_attack' : 'shot');
      if (world.herd.some(d => d.alert === fight.ticks)) audio.play('deer');
    } else if (request===4 && !result.rounds && !result.reload) message.textContent='R · Reload';
    if (result.reload && !prev?.reload) {
      fight.reloadDuration = result.reload_duration || result.reload;
      audio.play(effects.has(gear + '_reload') ? gear + '_reload' : 'reload');
    }
    if (fight.weaponId !== result.weapon_id) {
      fight.weaponId = result.weapon_id;
      fight.weaponName = result.weapon_name;
      fight.swapTick = fight.ticks;
      fight.shot = 0;
      dirty = true;
    }
    Object.assign(fight,{rounds:result.rounds,reserve:result.reserve,reload:result.reload,charge:result.charge});
    // Only read training ranks on Recoil commits, never per-frame.
    const extended = result.power === 3 && JSON.parse(host.room().view()).levels[2] > 0;
    recordCast(local,result,fight,p,state.travel.parked,extended ? 5 : 4);
    if (result.power<0) message.textContent='Power unavailable · check unlock, aim, charge and cooldown';
    if (result.power > 0 && result.power <= 3)
      audio.play(['', 'sfx_resonance_knock', 'sfx_resonance_hush', 'sfx_resonance_recoil'][result.power]);
    if (result.power===1) {
      sound(fight,state.travel.parked[result.targets[0]-1],result.noise,solid);
      message.textContent='Knock · metal struck';
    }
    if (result.power===2) message.textContent='Hush · quiet steps';
    if (result.power===3) {
      sound(fight,p,result.noise,solid);
      for (const id of result.targets) {
        const w=fight.walkers[id-1];
        w.stun=result.stun;
        w.windup=0;
        w.resistUntil=fight.ticks+result.resistance;
      }
      message.textContent='Recoil · staggered '+result.targets.length;
    }
    if (request || result.fired || result.power || result.reload || prev?.reload || fight.shot) dirty=true;
  }
  function flush() {
    fight.deck = p.deck??0;
    fight.openPanels = world.neighborhood.openPanels();
    fight.closedDoors = world.doors.flatMap((d,i)=>d.open ? [] : [i]);
    if (campaign && !host.room().save_encounter(JSON.stringify(fight)))
      throw Error('Encounter save failed');
  }
  function restore(loading = false) {
    if (loading) {
      for (const key of ['useTick','exitTick','reachTick','crashTick','landTick','blast','climb']) delete local[key];
      Object.assign(jump,{yM:0,vyMps:0,grounded:true,coyoteTicks:4});
      delete local.departure;
      selected = null;
      local.utility = null;
      local.shoveTick = undefined;
      local.cast = null;
      local.hush = 0;
      local.winding = 0;
      fieldState = null;
      for (const d of world.herd) delete d.alert;
      fight = restoreEncounter(read().travel.opening.encounter);
      p.deck = fight.deck??0;
      world.neighborhood.restorePanels(fight.openPanels);
      const closed = new Set(Array.isArray(fight.closedDoors) ? fight.closedDoors : []);
      world.doors.forEach((d,i)=>{d.open = !closed.has(i);});
      paused = false;
      intro = 0;
      el('caption').textContent = '';
    }
    heldFire = false;
    command = 0;
    keys.clear();
    speed = 0;
    const previousStorm = state.storm;
    state = read();
    if (campaign && !loading && previousStorm !== state.storm) {
      if (state.storm === 'Rising') audio.play('rain');
      if (state.storm === 'SpillWarning') audio.play('storm');
    }
    if (driving()) {
      local.useTick=null;
      Object.assign(jump,{yM:0,vyMps:0,grounded:true,coyoteTicks:4});
    }
    if (campaign)
      Object.assign(p, state.travel.player, {
        upstairs: state.travel.upstairs,
        pitch: 0,
        stairs: false,
      });
    dirty = true;
  }
  function visit() {
    const site = world.byId.get(select.value);
    Object.assign(p, { deck:0, x: site.x, z: site.z - 16, upstairs: false, stairs: false, yaw: 0, pitch: 0.09 });
    dirty = true;
    canvas.focus({ preventScroll: true });
  }
  for (const site of world.sites) select.add(new Option(site.id + ' · ' + site.name, site.id));
  select.value = 'I01';
  select.onchange = visit;
  el('walk-reset').onclick = visit;
  el('walk-mode').onclick = () => {
    if (driving() && Math.abs(speed) > 0.05) {
      message.textContent = 'Stop the vehicle first';
      return;
    }
    campaign = !campaign;
    el('walk-mode').textContent = campaign ? 'Survey valley' : 'Resume campaign';
    el('walk-checkpoint').hidden = !campaign;
    el('walk-survey').hidden = campaign;
    el('valley-controls').hidden = campaign;
    message.textContent = '';
    restore();
    if (!campaign) visit();
    canvas.focus({ preventScroll: true });
  };
  function button(label, fn) {
    const b = document.createElement('button');
    b.textContent = label;
    b.onclick = () => {
      if (host.paused()) return;
      message.textContent = fn();
      restore();
      host.changed();
      canvas.focus({ preventScroll: true });
    };
    if (active() || (campaign && state.mission >= 13))
      b.onpointerdown = (e) => {
        e.preventDefault();
        b.click();
        b.disabled = true;
      };
    actions.append(b);
    return b;
  }
  function bearing(q) {
    const angle = Math.atan2(q.x - p.x, q.z - p.z) - p.yaw;
    return (
      ['↑', '↗', '→', '↘', '↓', '↙', '←', '↖'][((Math.round((angle * 4) / Math.PI) % 8) + 8) % 8] +
      ' ' +
      Math.round(distance(q)) +
      ' m'
    );
  }
  function parkedAt(x, z, except, r = 0.28) {
    return state.travel.parked.some((q, i) => {
      if (i === except) return false;
      const a = x - q.x,
        b = z - q.z,
        c = Math.cos(q.yaw),
        s = Math.sin(q.yaw);
      return Math.abs(a * c - b * s) < 1.12 + r && Math.abs(a * s + b * c) < 2.4 + r;
    });
  }
  function board(i) {
    const car = state.travel.parked[i];
    if (!clear(p, car, (x,z) => world.blocked(x,z,0.08) || fence(x,z) || parkedAt(x,z,i,0.08)))
      return 'Vehicle access obstructed';
    const result = host.room().board(i);
    if (read().travel.occupied === i) audio.play('door_car');
    return result;
  }
  function exitCar(ejected=false) {
    for (const offset of [Math.PI / 2, -Math.PI / 2, Math.PI]) {
      const d = offset === Math.PI ? 3.2 : 2;
      const x = p.x + d * Math.sin(p.yaw + offset),
        z = p.z + d * Math.cos(p.yaw + offset);
      if (
        !world.blocked(x, z) && !fence(x,z) &&
        clear(p, {x,z}, (a,b) => world.blocked(a,b,0.2) || fence(a,b) || parkedAt(a,b,state.travel.occupied)) &&
        !parkedAt(x, z, state.travel.occupied) &&
        host.room().leave_car(x, z, ejected ? Math.atan2(p.x-x,p.z-z) : p.yaw)
      )
      {
        if (ejected) local.exitTick=renderTicks;
        else {
          local.reachTick=renderTicks;
          audio.play('slam');
        }
        return ejected ? 'Thrown clear' : 'Parked';
      }
    }
    return 'Exit obstructed';
  }
  const local = { air:jump, page: 0, event: null, start: 0 };
  p.local = local;
  function playScene(event) {
    local.event = event;
    local.start = renderTicks;
    const line = districtSubtitle(event, 0);
    return line.speaker + ' · ' + line.text;
  }
  const laterJobs = [...p4Jobs, ...p5Jobs, ...p6Jobs, ...p7Jobs];
  const allJobs = [...jobs, ...laterJobs];
  const campaignJobs = () => jobOptions(state, jobs, [p4Jobs, p5Jobs, p6Jobs, p7Jobs]);
  function controls(near) {
    local.fieldTarget = null;
    actions.replaceChildren();
    const journal = el('walk-route');
    journal.textContent = '';
    if (!active() && !driving() && fittings[near.id] && distance(near) <= 26) {
      const inspect = document.createElement('button');
      inspect.textContent = fittings[near.id][1];
      inspect.onclick = () => {
        local.inspection = { id: near.id, start: renderTicks };
        canvas.focus({ preventScroll: true });
      };
      actions.append(inspect);
    }
    if (!campaign) {
      drawMap(el('walk-map'), world, p, { ...state, travel: { ...state.travel, occupied: null } });
      return;
    }
    const room = host.room(),
      cars = state.travel.parked;
    if (armed() && !dialogueUnsafe() && state.mission && state.mission <= 38) {
      const contact = allJobs.find(job => {
        const outcome = state.side?.[Number(job.id.slice(1))];
        const at = job.tasks[0];
        return (outcome === 'ChoiceA' || outcome === 'ChoiceB' || outcome?.LateTurnIn) &&
          distance(at) <= 1.85 && clear(p, at, solid);
      });
      if (contact && !fight.cues?.length) button('Ask ' + contact.giver, () => {
        contactDialogue(fight, contact.giver, contact.id, 'return');
        return '';
      }).dataset.contact = 'true';
    }
    const car = nearest(cars),
      i = cars.indexOf(car);
    if (!driving() && !p.upstairs) {
      const door = nearest(world.doors);
      const nearby = world.neighborhood.nearest(p);
      const panel = nearby && (distance(door) >= 1.8 || nearby.distance < distance(door)) ? nearby : null;
      if (panel || distance(door)<1.8) {
        const toggle = document.createElement('button');
        toggle.dataset.door='true';
        toggle.textContent=(panel ? panel.label.replace('[E] ', '') : (door.open?'Close ':'Open ')+(door.gate?'gate':'door'))+' [T]';
        toggle.onclick=()=>{
          if (!armed()) return;
          if (panel) {
            const moved=panel.toggle();
            if (moved) { local.reachTick=renderTicks; audio.play('hinge'); }
            message.textContent=moved ? 'Door moved' : 'Step clear of the doorway';
          } else if (door.open && Math.abs(p.z-door.z)<0.4 && Math.abs(p.x-door.x)<door.width/2+0.25) {
            message.textContent='Step clear of the doorway';
          } else {
            door.open=!door.open;
            audio.play(door.gate ? 'chain' : 'hinge');
            local.reachTick=renderTicks;
            message.textContent=(door.gate?'Gate':'Door')+(door.open?' opened':' closed');
          }
          dirty=true;
          canvas.focus();
        };
        actions.append(toggle);
      }
    }
    if (campaign && !driving() && !paused && fight.hp && !fight.hurt && distance(near)<=28 &&
        !fight.walkers.some(w=>w.hp>0 && distance(w)<10)) {
      const rail = state.mission>12 ? ['K2','J1','I2','L2','H1'] : state.mission>6 ? ['K2','J1','I2'] : [];
      const docks = state.mission>9 ? ['L1','L2','L3','L4'] : [];
      for (const network of [rail,docks]) {
        if (!network.includes(near.id)) continue;
        for (const to of network) if (to!==near.id) {
          const name = network===rail ? 'Rail shuttle' : 'Skiff';
          const b=button(name+' · '+to,()=>{
            const pursuit=fight.walkers.some(w=>w.hp>0 && distance(w)<10);
            if (!room.field_transfer(to,pursuit)) return 'Clear the stop before boarding';
            queueMicrotask(()=>host.autosave?.());
            return name+' · '+to;
          });
          b.dataset.transfer='true';
        }
      }
    }
    if (active() && !driving()) {
      delete journal.dataset.slow;
      fieldControls(room, journal);
      if (journal.dataset.slow && actions.querySelector('button:not([data-contact]):not([data-door]):not([data-transfer])'))
        button('Slower tell [Q]',()=>{ fight.arena.slow=true; return 'Next tell slowed'; });
      if (!tracking() && !paused && fight.hp && availableJobs(jobs,state).length)
        journal.textContent += ' · L · side stories';
      // Preserve local exploration after the Line Cottages handoff.
      if (state.mission >= 3 && armed() && !actions.querySelector('button:not([data-contact]):not([data-door]):not([data-transfer])')) {
        const fragment = nearest(world.fragments);
        if (distance(fragment) <= 1.8 && !state.fragments.includes(fragment.index) && clear(p,fragment,solid))
          button(fragment.id + ' · ' + fragment.action, () => room.inspect_site(fragment.id));
        if (near.kind === 'home' && distance(near) <= 3)
          button(state.travel.inspected.includes(near.id) ? 'Review evidence' : 'Inspect household', () =>
            room.inspect_site(near.id));
      }
      // Keep E/Q bound to the current objective when it overlaps the car.
      if (armed() && !p.upstairs && distance(car) <= 3.5 && !actions.querySelector('button:not([data-contact]):not([data-door]):not([data-transfer])'))
        button(state.vehicles[i].key ? 'Start vehicle [E]' : 'Take key [E]', () => board(i));
      return;
    }
    if (campaign && !driving() && state.mission >= 13 && state.mission <= 40 && fight.hp > 0) {
      if (distance(car) <= 3.5) button(state.vehicles[i].key ? 'Start vehicle' : 'Take key', () => board(i)).dataset.travel = 'true';
      const fragment = nearest(world.fragments);
      if (distance(fragment) <= 1.8 && !state.fragments.includes(fragment.index) && clear(p, fragment, solid))
        button(fragment.id + ' · ' + fragment.action, () => room.inspect_site(fragment.id)).dataset.travel = 'true';
    }
    if (campaign && !driving() && state.mission >= 13 && state.mission <= 40 && !fight.hp) {
      journal.textContent = 'Overrun · Regroup or restore journey';
      button('Regroup [E]', () => { fight.hp = 100; fight.hurt = 180; return 'Regrouped'; });
      return;
    }
    function ensureBoss(bossId) {
      fight.p0Bosses ??= {};
      if (!fight.p0Bosses[bossId]) {
        fight.p0Bosses[bossId] = createBossEncounter(bossId, {
          crewBranch: state.choices?.Crew ?? 'A',
          s05Outcome: state.side?.[5] ?? null,
          s06Outcome: state.side?.[6] ?? null,
          s09Outcome: state.side?.[9] ?? null,
          s15Outcome: state.side?.[15] ?? null,
          s23Outcome: state.side?.[23] ?? null,
          s24Outcome: state.side?.[24] ?? null,
          chairBranch: state.choices?.Chair ?? 'A',
          m35Diversion: Boolean(state.phase9?.m39_diversion_used || state.phase9?.m39_diversion_earned),
        });
      }
      return fight.p0Bosses[bossId];
    }
    function ensureTask(stopId) {
      fight.p0Tasks ??= {};
      const saved = fight.p0Tasks[stopId];
      // Legacy saves stored enum names and only two generic errand buttons.
      if (!saved || (stopId === 'personal_errand' && saved.introduced == null)) {
        fight.p0Tasks[stopId] = createTaskState(stopId, {
          scoutBranch: state.choices?.Scout ?? 'A',
          s21Outcome: state.side?.[21] ?? null,
          m35Diversion: Boolean(state.phase9?.m39_diversion_earned),
          completedSteps: state.phase10?.errand_steps_completed,
          dockedLoads: state.phase10?.cable_loads_docked,
          departureBranch: departureCode(state.phase10?.committed_departure) ?? 'THE_LIST',
          voiceBranch: state.choices?.Voice ?? 'A',
          chairBranch: state.choices?.Chair ?? 'A',
        });
      }
      return fight.p0Tasks[stopId];
    }
    function renderBossButtons(room, q, commit) {
      const enc = ensureBoss(q.boss);
      const spec = BOSS_SPECS[q.boss];
      const wp = activeBossWaypoint(enc);
      const tellText = enc.tellLeft > 0 ? Math.ceil(enc.tellLeft / 6) / 10 + ' s' : 'WINDOW OPEN';
      el('evidence').textContent =
        q.boss + ' ' + spec.name + ' · Phase ' + enc.phase + ' · ' + tellText +
        (wp ? ' · ' + wp.id : '') +
        (enc.showDiagram ? ' · ' + spec.diagram : '');
      if (enc.resolution) {
        return commit(enc.resolution !== 'contained', enc.resolution);
      }
      const list = bossEncounterActions(enc);
      for (const act of list.slice(0, 6)) {
        button(act.label, () => {
          const prevPhase = enc.phase;
          const out = performBossAction(enc, act.id);
          if (!out.ok) return 'Action unavailable';
          if (enc.phase > prevPhase) {
            if (q.boss === 'B08' && !enc.interruptionPlayed) {
              choirDialogue(fight, state, enc);
              if (state.side[24] === 'ChoiceB' || state.side[24]?.LateTurnIn === 'B') audio.play('s24_air');
            }
            room.boss_encounter_checkpoint(q.boss, enc.phase, 'phase_' + enc.phase, enc.kitStock, enc.cache, BigInt(fight.ticks));
          }
          if (out.resolution) {
            const msg = commit(out.resolution !== 'contained', out.resolution);
            delete fight.p0Bosses[q.boss];
            return msg;
          }
          dirty = true;
          queueMicrotask(() => host.autosave?.());
          return act.label;
        });
      }
      button('Record missed timing (tell hint)', () => {
        const out = performBossAction(enc, 'missed_timing');
        const hint = JSON.parse(room.boss_fail_hint(q.boss) || '{}');
        if (hint.diagram) el('evidence').textContent = hint.diagram;
        dirty = true;
        return 'Missed timing · attempt ' + (out.failedAttempts ?? hint.attempts ?? 1);
      });
      if (enc.offerSlower && !enc.slower) {
        button('Enable slower tells [Q]', () => {
          enableSlowerTells(enc);
          dirty = true;
          return 'Slower tells enabled';
        });
      }
      return null;
    }
    function renderTaskButtons(room, q, commit) {
      const task = ensureTask(q.id);
      if (task.ready) return commit(Boolean(task.alt), '');
      if (q.id === 'hook_and_two_taps' && !task.started) {
        // Let the previous errand finish before starting the timed memorial.
        if (fight.cues?.length) return;
        task.started = true;
        closingDialogue(fight, state, task, q.line);
      }
      const list = taskActions(task, fight.ticks);
      for (const act of list) {
        button(act.label, () => {
          const next = q.id === 'personal_errand' ? structuredClone(task) : task;
          const out = performTaskAction(next, act.id, fight.ticks);
          if (!out.ok) return 'Wait for safe window or prerequisite';
          if (q.id === 'personal_errand') {
            try {
              if (act.id.startsWith('dock_load_')) {
                const loadId = Number(act.id.slice(-1));
                room.phase10_dock_cable_load(loadId);
                audio.play(loadId === 3 ? 'camp_arrival' : 'dock');
              } else if (act.step) room.phase10_errand_step(act.step);
            } catch (err) {
              return String(err);
            }
            Object.assign(task, next);
            errandDialogue(fight, state, task, act.id);
          }
          if (q.id === 'speaker_order_answers') {
            const answer = spokenLines(q.line)[task.heard.length - 1];
            enqueue(fight, q.id, answer.text, task.heard.at(-1));
          }
          if (act.id === 'hesitate_return') audio.play('return_handle');
          if (act.id === 'advance_cut') fight.cues = fight.cues?.filter(c => c.id !== q.id);
          if (task.ready) {
            const msg = commit(Boolean(task.alt), '');
            delete fight.p0Tasks[q.id];
            return msg;
          }
          dirty = true;
          queueMicrotask(() => host.autosave?.());
          return act.label;
        });
      }
      return null;
    }
    function ensureSideTask(taskId) {
      fight.sideTasks ??= {};
      let t = fight.sideTasks[taskId];
      if (!t) {
        t = createSideTaskState(taskId);
        if (t) fight.sideTasks[taskId] = t;
      }
      return t;
    }
    function renderSideTaskButtons(q, commit) {
      const task = ensureSideTask(q.id);
      if (!task) return null;
      tickSideTask(task, 1);
      if (task.ready) {
        const msg = commit(task.choice === 'B' || task.choice === 'defer');
        delete fight.sideTasks[q.id];
        return msg;
      }
      const nextStep = task.steps[task.stepIndex];
      const stepPrompt = task.stepIndex < task.steps.length - 1
        ? `${formatStepLabel(nextStep)} (${task.stepIndex + 1}/${task.steps.length}) [E]`
        : (q.offer ? 'Help · ' : '') + (q.label ?? formatStepLabel(nextStep)) + ' [E]';
      button(stepPrompt, () => {
        const out = stepSideTask(task, false);
        if (!out.ok) return out.message;
        if (task.ready) {
          const msg = commit(false);
          delete fight.sideTasks[q.id];
          return msg;
        }
        dirty = true;
        queueMicrotask(() => host.autosave?.());
        return out.message;
      });
      if (q.offer || (q.alt && task.stepIndex >= task.steps.length - 1)) {
        button((q.alt ?? 'Come back later') + ' [Q]', () => {
          const out = stepSideTask(task, true);
          if (!out.ok) return out.message;
          if (task.ready) {
            const msg = commit(true);
            delete fight.sideTasks[q.id];
            return msg;
          }
          dirty = true;
          return out.message;
        });
      }
      return null;
    }
    const options = campaignJobs();
    const selectedJob = options.find(o => o.phase === fight.jobPhase && o.index === fight.laterJob);
    if (campaign && !driving() && (selectedJob || (state.mission >= 13 && state.mission <= 28))) {
      const phase = selectedJob?.phase ?? Math.ceil(state.mission / 4);
      const pKey = 'phase' + phase;
      const [pStops, pJobs] = [[p4Stops, p4Jobs], [p5Stops, p5Jobs],
        [p6Stops, p6Jobs], [p7Stops, p7Jobs]][phase - 4];
      const jobIdx = selectedJob?.index;
      const q = phase <= 5 ? phaseTarget(pStops, pJobs, state[pKey], jobIdx)
        : phase67Target(pStops, pJobs, state[pKey], jobIdx, pKey);
      if (q) {
        local.fieldTarget = q;
        const isJob = jobIdx != null && pJobs[jobIdx]?.tasks[state[pKey]?.jobs?.[jobIdx] ?? 0]?.id === q.id;
        if (isJob && q.offer && distance(q) <= 3 && clear(p, q, solid) && !dialogueUnsafe() &&
            !fight.offers?.includes(q.id) && state.side[pJobs[jobIdx].sideId] !== 'Deferred') {
          (fight.offers ??= []).push(q.id);
          enqueue(fight, q.id, q.offer);
          queueMicrotask(() => host.autosave?.());
        }
        journal.textContent =
          (isJob ? pJobs[jobIdx].id + ' · ' + pJobs[jobIdx].title : q.beat + ' · ' + q.anchor) +
          '   ·   ' + bearing(q) + '   ' + (q.offer ?? q.label) +
          (options.length ? ' · L · side stories' : '');
        drawMap(el('walk-map'), world, p, state, q, fight);
        if (distance(q) <= 1.85 && clear(p, q, solid)) {
          const act = (alt, resolution = '') => {
            const method = pKey + (isJob ? '_job' : '_action');
            const ok = room[method](q.id, alt, resolution);
            if (!ok) return 'Move closer';
            if (isJob && (q.end || (alt && q.offer))) delete fight.laterJob;
            const fragment = q.fragment?.toLowerCase();
            if (fragment && !state.fragments.includes(Number(fragment.slice(1)))) audio.play(fragment);
            const job = isJob ? pJobs[jobIdx] : null;
            const cue = job ? jobDialogue(job, q, alt, state.mission > job.targetMission, state.side[job.sideId])
              : alt ? q.altLine : q.line;
            fieldDialogue(fight, state, q, alt, cue);
            queueMicrotask(() => host.autosave?.());
            return cue ? '' : ((alt ? q.altHud : q.hud) ?? q.label);
          };
          if (q.boss) {
            renderBossButtons(room, q, act);
          } else if (isJob && isSideStoryTask(q.id)) {
            renderSideTaskButtons(q, (alt) => act(alt, ''));
          } else if (!isJob && isSustainedTask(q.id)) {
            renderTaskButtons(room, q, act);
          } else {
            button((q.offer ? 'Help · ' : '') + q.label + ' [E]', () => act(false));
            if (q.offer || q.alt) button((q.alt ?? 'Come back later') + ' [Q]', () => act(true));
          }
        }
        return;
      }
    }
    if (campaign && !driving() && state.mission >= 29 && state.mission <= 36) {
      const p8 = state.mission <= 32;
      const pKey = p8 ? 'phase8' : 'phase9';
      const pStops = p8 ? p8Stops : p9Stops;
      const q = phase89Target(pStops, state[pKey], pKey);
      if (q) {
        local.fieldTarget = q;
        journal.textContent = q.beat + ' · ' + q.anchor + '   ·   ' + bearing(q) + '   ' + q.label + (options.length ? ' · L · side stories' : '');
        drawMap(el('walk-map'), world, p, state, q, fight);
        if (distance(q) <= 1.85 && clear(p, q, solid)) {
          const act = (alt, resolution = '') => {
            const ok = p8
              ? room.phase8_action(q.id, alt, resolution)
              : room.phase9_action(q.id, alt);
            if (!ok) return 'Move closer';
            const fragment = q.fragment?.toLowerCase();
            if (fragment && !state.fragments.includes(Number(fragment.slice(1)))) audio.play(fragment);
            const cue = alt ? q.altLine : q.line ?? q.offer;
            fieldDialogue(fight, state, q, alt, cue);
            queueMicrotask(() => host.autosave?.());
            return cue ? '' : ((alt ? q.altHud : q.hud) ?? q.label);
          };
          if (q.boss) {
            renderBossButtons(room, q, act);
          } else if (isSustainedTask(q.id)) {
            renderTaskButtons(room, q, act);
          } else {
            button(q.label + ' [E]', () => act(false));
            if (q.alt) button(q.alt + ' [Q]', () => act(true));
          }
        }
        return;
      }
    }
    if (campaign && !driving() && state.mission >= 37 && state.mission <= 40) {
      const q = phase10Target(p10Stops, state.phase10);
      if (q) {
        local.fieldTarget = q;
        const bossWp = q.boss === 'B08' && fight.p0Bosses?.B08 ? activeBossWaypoint(fight.p0Bosses.B08) : null;
        const target = bossWp ? { ...q, x: bossWp.x, z: bossWp.z } : q;
        journal.textContent = q.beat + ' · ' + (bossWp ? bossWp.id : q.anchor) + '   ·   ' + bearing(target) + '   ' + q.label + (options.length ? ' · L · side stories' : '');
        if (q.id === 'certificate_board_review' || q.id === 'stamp_departure_board')
          el('evidence').textContent = certificateSummary(JSON.parse(room.phase10_certificate_board()));
        if (q.id === 'muster_plan_commit') el('evidence').textContent = musterSummary(JSON.parse(room.phase10_muster_plan()));
        drawMap(el('walk-map'), world, p, state, target, fight);
        if (distance(target) <= 1.85 && clear(p, target, solid)) {
          const act = (alt, resolution = '', branch = null) => {
            const ok = room.phase10_action(q.id, alt, resolution);
            if (!ok) return 'Move closer';
            const cue = alt && q.id !== 'hook_and_two_taps' ? q.altLine : q.line;
            const board = ['certificate_board_review', 'speaker_order_answers'].includes(q.id)
              ? JSON.parse(room.phase10_certificate_board()) : null;
            fieldDialogue(fight, state, q, alt, q.id === 'speaker_order_answers' ? null : cue, board);
            if (q.id === 'read_chalkboard_escort')
              acknowledgeHelpers(fight, state, allJobs);
            if (branch) {
              fight.wave = null;
              fight.walkers = [];
              fight.clearedWaves ??= [];
              enqueue(fight, q.id, scriptLines('vo_m40b_' + branch + '_lev_'), branch);
              audio.play('stamp');
            }
            if (q.id === 'hook_and_two_taps') {
              fight.wave = null;
              fight.walkers = [];
              fight.clearedWaves ??= [];
              if (!alt) enqueue(fight, 'cup_lev', 'Lev · Two taps nearby');
              enqueue(fight, 'cup_inez', 'Inez · Two taps behind the shutter');
            }
            queueMicrotask(() => host.autosave?.());
            return cue ? '' : ((alt ? q.altHud : q.hud) ?? q.label);
          };
          if (q.id === 'stamp_departure_board') {
            const board = JSON.parse(room.phase10_certificate_board());
            const choices = [['THE_LIST', 'The List', 'list'], ['THE_SWAP', 'The Swap', 'swap']];
            if (board.second_bell_unlocked) choices.push(['SECOND_BELL', 'Second Bell', 'cable']);
            const selection = choices.find(([id]) => id === local.departure);
            if (selection) {
              button('Stamp ' + selection[1] + ' [E]', () => {
                room.phase10_select_departure(selection[0]);
                delete local.departure;
                return act(false, '', selection[2]);
              });
              button('Cancel [Q]', () => {
                delete local.departure;
                room.phase10_cancel_departure();
                enqueue(fight, q.id, scriptLines('vo_m40b_lev_1908'));
                return 'Review departures';
              });
            } else {
              for (const [id, label, branch] of choices) button('Review ' + label, () => {
                local.departure = id;
                const line = scriptLines('vo_m40b_' + branch + '_bo_');
                enqueue(fight, q.id, line, branch);
                return '';
              });
            }
            button('Replay seats 1–48', () => {
              if (!fight.cues?.some(c => c.id === 'seat_count')) enqueue(fight, 'seat_count', scriptLines('vo_m40b_seats_'));
              return 'Seat readback';
            });
          } else if (q.boss) {
            renderBossButtons(room, q, (alt, res) => act(alt, res, null));
          } else if (isSustainedTask(q.id)) {
            renderTaskButtons(room, q, (alt, res) => act(alt, res, null));
          } else {
            button(q.label + ' [E]', () => act(false));
            if (q.alt) button(q.alt + ' [Q]', () => act(true));
          }
        }
        return;
      }
    }
    if (!fight.hp) {
      journal.textContent='Overrun · Regroup or restore journey';
      button('Regroup [E]',()=>{ fight.hp=100; fight.hurt=180; return 'Regrouped'; });
      return;
    }
    const row = routes[state.mission - 1],
      beat = state.beat;
    let target;
    if (row) {
      const stops = row.Route.split('–');
      target = world.byId.get(stops[Math.round(((stops.length - 1) * beat) / 3)]);
      journal.textContent =
        row.ID +
        ' · ' +
        row.Mission +
        ' · ' +
        target.id +
        ' ' +
        bearing(target) +
        ' · ' +
        row['Beat ' + 'ABCD'[beat]];
    }
    if (availableJobs(jobs,state).length) journal.textContent += ' · L · side stories';
    drawMap(el('walk-map'), world, p, state, target);
    if (driving() && active()) {
      const q = targetFor(stops,jobs,state.travel.opening,fight);
      journal.textContent = (tracking() ? jobs[fight.job].title : row.Mission) + ' · ' + bearing(q) + ' · ' + q.label;
      drawMap(el('walk-map'),world,p,state,q);
    }
    if (driving()) {
      const v = state.vehicles[state.travel.occupied];
      journal.textContent +=
        ' | ' +
        v.id +
        ' · ' +
        Math.round(speed * 3.6) +
        ' km/h · Fuel ' +
        v.fuel.toFixed(3) +
        ' · Damage ' +
        v.damage.toFixed(0) +
        '% · Heat ' +
        v.heat.toFixed(0) +
        '%';
      if (Math.abs(speed) < 0.05) button('Exit vehicle [E]', exitCar);
      return;
    }
    if (near.id === 'K2' && distance(near) <= 20)
      button('Read next twelve roster cards', () => rollPage(local.page++ % 6));
    const delta = key => state.world_deltas?.entries?.[key]?.Interactable?.state_code ?? 0;
    function switchTo(key, code) {
      const record = { Interactable: { tag: 'Switch', used: true, state_code: code } };
      return room.world_delta_apply(key, JSON.stringify(record));
    }
    if (near.id === 'K4' && distance(near) <= 20)
      button('Set track points', () => {
        const branch = 1 - delta('K4.points');
        if (!switchTo('K4.points', branch)) return 'Points locked';
        return branch ? 'Siding selected' : 'Main line selected';
      });
    if (near.id === 'B3' && distance(near) <= 18)
      button('Play hidden weather reel', () => playScene('B3_reel'));
    if (near.id === 'K4' && distance(near) <= 18)
      button('Stamp practice card', () => {
        const count = (delta('K4.practice') + 1) % 5;
        if (!switchTo('K4.practice', count)) return 'Card unavailable';
        return count ? 'Practice card · ' + count + ' / 5' : playScene('K4_fifth_stamp');
      });
    if (near.id === 'G1' && distance(near) <= 18)
      button('PA · play recorded argument', () => playScene('PA_buy_time'));
    if (near.id === 'L1' && Math.hypot(p.x - near.x, p.z - near.z - 19) < 4)
      button('Row beached skiff', () => playScene('L1_beached_row'));
    journal.textContent += ' | ' + state.vehicles[i].id + ' ' + bearing(car);
    if (distance(car) <= 3.5)
      button(state.vehicles[i].key ? 'Start vehicle [E]' : 'Take key [E]', () => board(i));
    const fragment = nearest(world.fragments);
    if (distance(fragment) <= 1.8 && !state.fragments.includes(fragment.index))
      button(fragment.id + ' · ' + fragment.action, () => room.inspect_site(fragment.id));
    if (near.id === 'I01') {
      const x = p.x - near.x,
        z = p.z - near.z;
      const index = p.upstairs
        ? 4
        : Math.abs(x) < 1.8 && z >= -8 && z < -5
          ? 0
          : Math.abs(x - 2.15) < 1 && Math.abs(z + 1.35) < 1.6
            ? 3
            : Math.abs(x) < 5 && z > -3.1 && z < 6
              ? x > -0.3
                ? 2
                : z < 2.2
                  ? 1
                  : -1
              : -1;
      if (index >= 0 && state.travel.decisions[index] === null) {
        cottage[index].forEach((label, j) =>
          button(label, () => (room.cottage_action(index, j === 0) ? label : 'Move closer')),
        );
      }
    }
    if (near.kind === 'home' && distance(near) <= 3)
      button(state.travel.inspected.includes(near.id) ? 'Review evidence' : 'Inspect household', () =>
        room.inspect_site(near.id),
      );
    if (target && distance(target) <= 26) {
      const choices = beat === 3 && decisions[row.ID];
      (choices || ['Confirm journal objective']).forEach((label, j) =>
        button(label, () =>
          room.confirm_beat(choices ? 'AB'[j] : '')
            ? row.ID + ' · ' + (beat === 3 ? row['Outcome or recovery'] : 'Objective recorded')
            : 'Objective unavailable',
        ),
      );
    }
  }
  function interact(room, q, alt) {
    if (paused || fight.hp <= 0 || distance(q) > 1.85 || !clear(p, q, solid)) return 'Move closer';
    if (fight.caseLost && ['shutter','slide'].includes(q.id)) return 'Recover the medical case first';
    if (q.id === 'pad' && !escortReady(fight, q)) return 'Wait for Inez and the case · 2 Come';
    if (q.id === 'car' && alt && fight.rounds === 30 && fight.reserve === 90)
      return 'Fire at the walker first · F';
    if (q.id === 'slide' && alt && !fight.walkers.slice(0, 3).every((w) => w.hp <= 0 || w.z > 970))
      return 'Draw the walkers north to the parking bay';
    if (q.id === 'band' && alt) return 'Wrong number · Check the cancellation slip';
    // Let players listen to each return and remove the plate while the speaker draws a crowd.
    const prompt = inspectLine(fight, q.id, alt);
    if (prompt) {
      if (q.id === 'west' || q.id === 'east') sound(fight, q, 18, solid);
      audio.play('ring');
      return prompt;
    }
    if (q.id === 'loop') flush();
    if (q.id === 'bridge' && (fight.cartX ?? 0) < q.x-0.4) return 'Walk behind the trolley to push it across';
    if (q.id === 'residents' && (!fight.residents || fight.residents.some(r => distance(r)>4)))
      return 'Bring both residents to the corner · go back if they stopped';
    if (q.id === 'residents' && fight.walkers.some(w => w.hp > 0 && distance(w) < 5))
      return 'Draw the infected away from the residents first';
    const block = checkAction(q,alt,fight);
    if (block) {
      if (q.timing==='pipe') audio.play('metal');
      return block;
    }
    if (q.id==='racks' && !(fight.coachX>=q.x)) return 'Walk behind the coach to roll it east';
    if (q.id==='courier' && !alt && !(fight.courier?.x>=q.x)) return 'Follow the courier to the points';
    const failed = q.id==='courier' ? fight.courier?.spotted===true : fight.danger > 360;
    if (!room.opening_action(q.id, alt, failed)) return 'Check your position';
    local.reachTick=renderTicks;
    exposeLane(q,fight,state.side,solid);
    if (q.noise || (alt && q.altNoise)) sound(fight,q,q.noise ?? q.altNoise,solid);
    if (q.id==='carriage' && alt) fight.crawl=180;
    if (q.id==='coach' && alt) fight.coachX=stops[state.travel.opening.step+1].x;
    if (q.id==='courier') delete fight.courier;
    if (q.id==='span') {
      fight.wave=null;
      fight.walkers=[];
    }
    if (q.id==='token') audio.play('token');
    if (q.id==='courier' && failed && !alt) enqueue(fight,q.id,'Courier spotted · follow the dropped route punch');
    if (q.id === 'residents') delete fight.residents;
    if (q.id === 'freezer' || q.id === 'hinge') {
      sound(fight, q, q.id === 'freezer' ? 48 : 16, solid);
      audio.play(alt ? 'metal' : 'ring');
    }
    if ((q.id === 'car' && !alt) || q.id === 'horn' || (q.id === 'garden' && !alt)) {
      sound(fight, q, q.id === 'horn' ? 80 : 27, solid);
      if (q.id === 'horn' || (q.id === 'car' && !alt)) fight.hornCrowdPos = { x: q.x, z: q.z };
    }
    if (q.id === 'slide' && !alt) {
      fight.smoke = 420;
      audio.play('hiss');
    }
    if (q.id.startsWith('window') && alt) fight.crawl = 105;
    if (q.id === 'west' || q.id === 'east') {
      fight.speaker = '';
      if (q.id === 'west') for (const w of fight.walkers.slice(7)) w.memory = 0;
    }
    if (q.id === 'band') {
      fight.charge = 100;
      fight.bandTick = fight.ticks;
      enqueue(fight, 'R01', 'R01   /   A black chip snaps to your palm. The tray across the room buckles.\nKnock unlocked   ·   V   /   100 charge');
    }
    if (q.id === 'pad') {
      delete fight.order;
      delete fight.rally;
      fight.moving = false;
    }
    const interaction = { horn: 'horn_short', phone: 'field_phone', band: 'r01', case: 'case',
      car: alt ? 'pack' : 'horn_short', garden: alt ? 'pack' : 'horn_short', board: 'board' };
    const arenaSound = { stripe: 'b01_2', impact: 'b01_2', cage: 'b01_3', net: 'b02_3' };
    audio.play((q.boss && arenaSound[q.id]) || interaction[q.id] || 'pack');
    const response =
      q.id === 'shutter' && alt
        ? '\nLev · Tal? I have your case.\nInez · Linen hatch. Left of the sink.'
        : '';
    const spoken = (alt ? q.altLine ?? q.line : q.line) ?? '';
    const hud = (alt ? q.altHud ?? q.hud : q.hud) ?? '';
    const line = (spoken || (hud ? '' : (alt ? q.alt ?? '' : q.label ?? ''))) + response;
    if (line && (!q.fragment || !state.fragments.includes(q.fragment))) enqueue(fight, q.id, line);
    if (hud) enqueueHud(fight, q.id, hud, alt ? 'B' : 'A');
    if (q.fragment && !alt && !state.fragments.includes(q.fragment)) {
      audio.play('r0' + q.fragment);
      if (state.fragments.length===1) enqueue(fight,'Hush','Lev · I can feel my heel touch down. Where did the sound go?');
      if (state.fragments.length===3) enqueue(fight,'Recoil','Lev · Stand back. This one comes out of me.');
    }
    if (q.id === 'badge') enqueue(fight, 'M01', 'MISSION COMPLETE   /   Take a number\nM02   ·   Follow the signal to Deni’s weather board');
    el('caption').textContent = fight.cues[0]?.text ?? '';
    if (q.id === 'shutter' && !alt) audio.play('metal');
    if (q.end || q.boss || ['horn','freezer','crossing','coach','section1','bilge','power'].includes(q.id) || (q.id === 'tin1' && alt)) queueMicrotask(() => host.autosave?.());
    return ['loop','laundry'].includes(q.id) ? (hud || line) : '';
  }
  function jobControls(room, journal, q) {
    const job = jobs[fight.job];
    const late = (state.mission ?? 41) > (job.target ?? [33,33,31,15][fight.job]);
    journal.textContent = job.id + ' · ' + job.title + ' · ' + bearing(q) + ' · ' +
      (q.offer ?? (q.end ? 'Choose the handoff' : q.label)) + ' · L · change route';
    drawMap(el('walk-map'), world, p, state, q, fight);
    if (distance(q) > 1.85 || !clear(p, q, solid) || fight.hurt) return;
    function act(alt) {
      const block=checkAction(q,alt,fight);
      if (block) return block;
      if (paused || fight.hp <= 0 || fight.hurt || distance(q) > 1.85 || !clear(p,q,solid) ||
          !room.phase1_job(q.id, alt)) return 'Move closer';
      const defer = alt && q.offer;
      if (q.offer && !fight.offers?.includes(fight.job)) {
        (fight.offers ??= []).push(fight.job);
        enqueue(fight,job.id,q.offer);
      }
      const line = jobDialogue(job, q, alt, late, state.side[fight.job+1]);
      if (line) enqueue(fight, q.id, line, alt ? 'B' : 'A');
      if (defer || q.end) delete fight.job;
      local.reachTick = renderTicks;
      queueMicrotask(() => host.autosave?.());
      return line ?? q.label;
    }
    if (late && q.end) journal.textContent += ' · Late return · crossing kit and signed card';
    if (isSideStoryTask(q.id)) {
      renderSideTaskButtons(q, (alt) => act(alt));
    } else {
      button((q.offer ? 'Help · ' : '') + q.label + ' [E]', () => act(false));
      if (q.offer || q.alt) button((q.alt ?? 'Come back later') + ' [Q]', () => act(true));
    }
  }
  function dialogueUnsafe() {
    return fight.hurt ||
      ((state.mission>=5 && state.mission<=12 && fight.arena?.left>0 && targetFor(stops,jobs,state.travel.opening,fight)?.id===fight.arena.id) || fight.walkers.some(w=>w.hp>0 && w.windup && distance(w)<6));
  }
  function fieldControls(room, journal) {
    const opening = state.travel.opening,
      q = targetFor(stops, jobs, opening, fight);
    const cap = el('caption'),
      hud = el('readout');
    el('evidence').textContent = dispatching() || !fight.hp ? '' : notes(opening, fight);
    const field = el('field');
    field.style.boxShadow = fight.hurt
      ? 'inset 0 0 75px #bc311ebb'
      : fight.shot
        ? 'inset 0 -15px 32px #ffad43aa'
        : '';
    if (paused) {
      journal.textContent = 'Paused · P to resume';
      return;
    }
    if (dispatching()) {
      const [, label, line] = dispatch.findLast(([sec]) => intro >= sec * 60);
      cap.textContent = line;
      hud.textContent = 'DISPATCH   /   ' + Math.floor(intro / 60) + ' s';
      journal.textContent = label;
      button('Skip dispatch [E]', () => {
        room.finish_dispatch();
        return 'Six days later · West Road';
      });
      return;
    }
    cap.textContent = dialogueUnsafe() ? '' : (fight.cues?.[0]?.text ?? '');
    if (!fight.hp) {
      journal.textContent = 'Overrun · Retry this objective or restore journey';
      button('Regroup [E]', () => {
        loseCase(opening, fight);
        const fresh = encounter();
        Object.assign(fight, {
          hp: 100,
          hurt: 180,
          walkers: fight.clearedWaves ? fight.walkers : fresh.walkers.map((w, i) => (fight.walkers[i].hp <= 0 ? fight.walkers[i] : w)),
        });
        return 'Regrouped';
      });
      return;
    }
    hud.textContent =
      'HP ' +
      fight.hp +
      '   /   ' +
      (fight.reload ? 'RELOADING' : fight.rounds + ' · ' + (fight.reserve === 4294967295 ? '∞' : fight.reserve)) +
      (opening.step >= 7 ? '   /   KNOCK ' + fight.charge : '') +
      (fight.walkers.some((w) => w.windup) ? '   ⚠ REACH · DODGE' : '');
    if (state.mission>=5 && state.mission<=12) {
      const items=opening.inventory.slice(-2);
      el('evidence').textContent=items.join(' · ')+(opening.first_tap_answered?' · First tap answered':'')+(state.storm==='Rising'?' · Storm rising':'');
    } else if (state.mission>=13) {
      const notesOut=[];
      if (state.phase6?.route_instruction) notesOut.push(state.phase6.route_instruction);
      if (state.storm==='SpillWarning') notesOut.push('Storm: Spill warning');
      else if (state.storm==='Rising') notesOut.push('Storm rising');
      if (state.phase5?.radio_with_kim) notesOut.push('Radio with Kim');
      if (notesOut.length) el('evidence').textContent=notesOut.join(' · ');
    }
    if (q.boss || q.timing) {
      el('evidence').textContent = fieldHint(q,fight);
      if (fight.arena?.id===q.id && fight.arena.misses>=3 && !fight.arena.slow)
        journal.dataset.slow = q.id;
    }
    if (tracking()) return jobControls(room, journal, q);
    const row = routes[state.mission - 1];
    journal.textContent =
      row.ID +
      'ABCD'[state.beat] +
      '  /  ' +
      row.Mission +
      '   ·   ' +
      bearing(q) +
      '   ' +
      q.label +
      (opening.stranded ? ' · Deni stranded' : '');
    if (fight.caseLost && [3,4].includes(opening.step)) {
      const desk = stops[2];
      journal.textContent = 'M01A   /   Recover the medical case   ·   ' + bearing(desk);
      drawMap(el('walk-map'), world, p, state, desk, fight);
      if (distance(desk) <= 1.85 && clear(p, desk, solid))
        button('Recover case [E]', () => {
          if (!recoverCase(fight, distance(desk), clear(p, desk, solid))) return 'Move closer';
          audio.play('pack');
          return 'Medical case recovered';
        });
      return;
    }
    if (opening.step >= 6 && opening.step <= 8)
      journal.textContent += ' · Inez [' + (fight.order ?? 'Come') + ']  1 Wait  2 Come  3 Cover door  4 Return';
    if (q.id==='racks' && !(fight.coachX>=q.x))
      journal.textContent+=' · Push from '+bearing({x:fight.coachX??stops[opening.step-1].x,z:q.z});
    if (q.id==='courier' && fight.courier)
      journal.textContent+=' · '+(fight.courier.spotted?'Dropped punch':'Keep 2 m back')+' '+bearing(fight.courier);
    if (q.id === 'bridge') journal.textContent += ' · Push east behind cart ' +
      bearing({x:fight.cartX ?? stops[opening.step-1].x, z:q.z});
    if (q.id === 'residents' && fight.residents)
      journal.textContent += ' · Rear resident ' + bearing(fight.residents[1]);
    if (opening.step === 16)
      journal.textContent +=
        fight.danger > 360 ? ' · Ladder lost' : ' · Ladder risk ' + Math.round(fight.danger / 3.6) + '%';
    if (q.copy) {
      journal.textContent += ' · Pharmacy copy ' + bearing(q.copy);
      if (distance(q.copy) <= 1.85 && clear(p, q.copy, solid)) {
        button('Match intake 09 on the pharmacy copy [E]', () =>
          interact(room, { ...q, ...q.copy }, false));
        return;
      }
    }
    if (q.via) {
      journal.textContent += ' · '+q.alt+' '+bearing(q.via);
      if (distance(q.via)<=1.85 && clear(p,q.via,solid)) {
        button(q.alt+' [E]',()=>interact(room,{...q,...q.via},true));
        return;
      }
    }
    if (q.pharmacy) {
      journal.textContent += ' · Pharmacy ' + bearing(q.pharmacy);
      if (distance(q.pharmacy) <= 1.85 && clear(p, q.pharmacy, solid)) {
        button(q.alt + ' [E]', () => interact(room, { ...q, ...q.pharmacy }, true));
        return;
      }
    }
    drawMap(el('walk-map'), world, p, state, q, fight);
    if (distance(q) <= 1.85 && clear(p, q, solid)) {
      if (q.id === 'badge' && fight.lines !== 3) {
        button((fight.lines & 1 ? 'Replay' : 'Listen to') + ' line 2 [E]', () =>
          interact(room, q, false),
        );
        button((fight.lines & 2 ? 'Replay' : 'Listen to') + ' line 3 [Q]', () =>
          interact(room, q, true),
        );
        return;
      }
      if ((q.id === 'west' || q.id === 'east') && fight.speaker === q.id) {
        button('Unbolt ' + q.id + ' route plate [E]', () => interact(room, q, false));
        return;
      }
      button(q.label + ' [E]', () => interact(room, q, false));
      if (q.alt && !q.pharmacy && !q.via) button(q.alt + ' [Q]', () => interact(room, q, true));
    }
  }

  const DEFAULT_KEYBINDS = { interact: 'KeyE', alternate: 'KeyQ', mute: 'KeyM', pause: 'KeyP', map: 'KeyN' };
  const loadKeybinds = () => {
    try {
      const saved = JSON.parse(globalThis.localStorage?.getItem('second-bell-keybinds') || '{}');
      return { ...DEFAULT_KEYBINDS, ...(saved && typeof saved === 'object' ? saved : {}) };
    } catch { return { ...DEFAULT_KEYBINDS }; }
  };
  const remapCode = (code) => {
    const binds = loadKeybinds();
    for (const [action, bound] of Object.entries(binds)) {
      if (bound === code) return DEFAULT_KEYBINDS[action] ?? code;
    }
    for (const [action, def] of Object.entries(DEFAULT_KEYBINDS)) {
      if (def === code && binds[action] !== def) return '';
    }
    return code;
  };
  canvas.onkeydown = (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    e.stopPropagation();
    const mappedCode = remapCode(e.code);
    if (mappedCode === 'KeyL' && armed() && !e.repeat) {
      const options = campaignJobs();
      const current = options.findIndex(o => o.phase === 1 ? o.index === fight.job :
        o.phase === fight.jobPhase && o.index === fight.laterJob);
      const next = options[current + 1];
      fight.job = next?.phase === 1 ? next.index : null;
      fight.jobPhase = next?.phase;
      fight.laterJob = next?.phase > 1 ? next.index : null;
      dirty = true;
      return;
    }
    if (mappedCode === 'KeyN' && !e.repeat && !dispatching()) {
      const map = el('walk-map');
      const overview = !map.dataset.overview;
      map.dataset.overview = overview ? 'yes' : '';
      map.width = overview ? 800 : 180;
      map.height = overview ? 600 : 180;
      map.style.width = overview ? 'min(60%, 720px)' : 'min(26%, 160px)';
      map.setAttribute('aria-label', overview ? 'Karst Valley districts A to L' : 'North-up road map');
      dirty = true;
      return;
    }
    if (campaign && mappedCode==='KeyG' && !e.repeat && !paused && !host.paused() && !dispatching() && fight.hp>0) {
      if (driving() && Math.abs(speed)>0.05) return;
      const cars=state.travel.parked;
      message.textContent=driving()?exitCar():board(cars.indexOf(nearest(cars)));
      stop();
      restore();
      return;
    }
    if (armed() && !e.repeat && ['KeyU','KeyI','KeyO'].includes(mappedCode)) {
      const feedback=beginUse(mappedCode,local,renderTicks,fight,stamina,host.room());
      if (feedback) message.textContent=feedback;
      return;
    }
    if (local.useTick!=null && ['KeyX','KeyZ','Space'].includes(mappedCode)) return;
    if (armed() && !e.repeat && ['KeyX','KeyZ'].includes(mappedCode)) {
      if (mappedCode === 'KeyX' || !selected) selected = selectUtility(host.room(), selected?.ic_id);
      if (!selected) message.textContent = 'No throwable supplies';
      else if (mappedCode === 'KeyZ') {
        message.textContent = releaseItem(host.room(), fight, p, selected.ic_id, solid,
          surfaceAt(p.x,p.z,p) + posture.eyeHeightM + jump.yM - 0.15);
        if (!fight.projectile) selected = selectUtility(host.room());
        else {
          const id = selected.ic_id;
          const row = JSON.parse(host.room().inv_view()).register.find(item=>item.ic_id===id);
          selected = row?.carried ? row : selectUtility(host.room());
        }
        flush();
        host.changed();
      }
      local.utility = selected?.ic_id;
      dirty = true;
      return;
    }
    if (mappedCode==='KeyT' && !e.repeat) return actions.querySelector('[data-door]')?.click();
    const cmd = {KeyV:1,KeyH:2,KeyB:3,KeyF:4,KeyR:5,KeyY:6}[mappedCode];
    if (cmd && campaign) {
      e.preventDefault();
      if (!e.repeat && armed()) command=cmd;
      return;
    }
    if (active() && !paused && !host.paused() && !e.repeat && fight.hp > 0 &&
        /^Digit[1-4]$/.test(mappedCode) && issue(fight, orders[Number(mappedCode.slice(-1))-1], state.travel.opening.step)) {
      e.preventDefault();
      flush();
      return;
    }
    if (campaign && !active() && !driving() && mappedCode==='Space' && armed() && !e.repeat) {
      e.preventDefault();
      if (combat(fight,p,'Space',solid,true,posture.eyeHeightM+jump.yM)) local.shoveTick = fight.ticks;
      return;
    }
    if (campaign && (!active() || driving()) && mappedCode === 'KeyM' && !e.repeat) {
      message.textContent = audio.toggle() ? 'Muted' : 'Sound on';
      return;
    }
    if (active() && !driving() && ['KeyE', 'KeyQ', 'Space', 'KeyP', 'KeyM'].includes(mappedCode)) {
      e.preventDefault();
      if (e.repeat || host.paused()) return;
      if (mappedCode === 'KeyM') {
        message.textContent = audio.toggle() ? 'Muted' : 'Sound on';
        return;
      }
      if (mappedCode === 'KeyP') {
        paused = !paused;
        if (paused && document.pointerLockElement === canvas) document.exitPointerLock();
        stop();
        return;
      }
      if (paused) return;
      if (mappedCode === 'KeyE' || mappedCode === 'KeyQ') {
        const choices = actions.querySelectorAll('button:not([data-contact]):not([data-door]):not([data-transfer])');
        const primary = choices[0] ?? actions.querySelector('[data-door], [data-contact]');
        (mappedCode === 'KeyQ' ? choices[1] : primary)?.click();
      } else if (!dispatching()) {
        const feedback = combat(fight, p, mappedCode, solid, state.fragments.includes(1), posture.eyeHeightM + jump.yM);
        if (mappedCode === 'Space' && feedback) local.shoveTick = fight.ticks;
        message.textContent = feedback ?? '';
        if (fight.shot === 6) audio.play('shot');
        else if (fight.reload === 96) audio.play('reload');
        else if (fight.cooldown === 48) audio.play('metal');
      }
      return;
    }
    if (campaign && !driving() && state.mission >= 13 && state.mission <= 40 && !paused && !host.paused() && ['KeyE', 'KeyQ'].includes(mappedCode)) {
      if (!e.repeat) {
        const choices = actions.querySelectorAll('button:not([data-contact]):not([data-door]):not([data-transfer]):not([data-travel])');
        (mappedCode === 'KeyQ' ? choices[1] : choices[0] ?? actions.querySelector('[data-travel], [data-door], [data-contact]'))?.click();
      }
      return;
    }
    if (mappedCode === 'KeyE') {
      const choices=actions.querySelectorAll('button:not([data-contact]):not([data-door]):not([data-transfer])');
      if (!e.repeat && choices.length===1) choices[0].click();
      else if (!e.repeat && !choices.length) actions.querySelector('[data-door]')?.click();
      return;
    }
    if (e.code === 'KeyC' && !e.repeat && !driving()) {
      crouched = !crouched;
      dirty = true;
      return;
    }
    if (
      ![
        'KeyW',
        'KeyA',
        'KeyS',
        'KeyD',
        'ArrowUp',
        'ArrowDown',
        'ArrowLeft',
        'ArrowRight',
        'ShiftLeft',
        'ShiftRight',
        'Space',
        'KeyJ',
      ].includes(e.code)
    )
      return;
    e.preventDefault();
    keys.add(e.code);
  };
  canvas.onkeyup = (e) => keys.delete(e.code);
  function stop() {
    heldFire = false;
    command = 0;
    keys.clear();
    p.ads = false;
    speed = 0;
    dirty = true;
  }
  canvas.onblur = () => {
    dragOnly = false;
    stop();
    if (document.pointerLockElement === canvas) document.exitPointerLock();
  };
  window.addEventListener('blur', stop);
  canvas.oncontextmenu = (e) => e.preventDefault();
  // Browsers can temporarily deny recapture just after Escape.
  let dragOnly = false;
  function useDrag() {
    dragOnly = true;
    message.textContent = 'Drag to look · F to fire';
  }
  document.addEventListener('pointerlockerror', useDrag);
  document.addEventListener('pointerlockchange', () => {
    if (document.pointerLockElement !== canvas) stop();
  });
  canvas.onpointerdown = (e) => {
    canvas.focus();
    if (document.pointerLockElement !== canvas) canvas.setPointerCapture(e.pointerId);
  };
  // Mouse events report each button change even while another button is down.
  canvas.onmousedown = (e) => {
    if (campaign && !paused && !host.paused() && e.button === 0 &&
        document.pointerLockElement !== canvas && canvas.requestPointerLock && !dragOnly) {
      // The click that captures the cursor must not spend ammunition.
      try {
        canvas.requestPointerLock()?.catch(useDrag);
      } catch {
        useDrag();
      }
      return;
    }
    if (!armed()) return;
    if (e.button === 0) { heldFire=true; command=4; }
    if (e.button === 2) p.ads = true;
    dirty=true;
  };
  canvas.onmouseup = (e) => {
    if (e.button === 0) heldFire=false;
    if (e.button === 2) {p.ads = false; dirty=true;}
  };
  canvas.onpointerup = canvas.onpointercancel = canvas.onlostpointercapture = () => {
    heldFire=false;
    p.ads = false;
  };
  canvas.onmousemove = (e) => {
    if (document.pointerLockElement === canvas) look(e);
  };
  canvas.onpointermove = (e) => {
    if (document.pointerLockElement !== canvas && canvas.hasPointerCapture(e.pointerId)) look(e);
  };
  function look(e) {
    if (paused || host.paused() || dispatching() || driving()) return;
    const sens = 0.005 * (p.ads ? ADS_SENSITIVITY_SCALE : 1);
    p.yaw += e.movementX * sens;
    p.pitch = Math.max(-1.3, Math.min(1.3, p.pitch - e.movementY * sens));
    if (campaign) host.room().travel_move(p.x, p.z, p.yaw, p.upstairs, false, 0);
    dirty = true;
  }
  const deni = world.byId.get('I01');
  function step() {
    const forward = Math.sign(held('KeyW') + held('ArrowUp') - held('KeyS') - held('ArrowDown'));
    const side = held('KeyD') - held('KeyA'),
      turn = held('ArrowRight') - held('ArrowLeft');
    let impact = 0;
    if (driving()) {
      const i = state.travel.occupied,
        limit = state.vehicles[i].max / 3.6;
      const paved = world.roadDist(p.x,p.z,true)<4;
      const brake = held('Space') || forward * speed < 0;
      const desired = brake ? 0 : forward * (forward < 0 ? 4 : limit) * (paved ? 1 : 0.72);
      const rate = brake ? (paved ? 9 : 6) : forward ? 3.8 : 2.5;
      speed += Math.sign(desired - speed) * Math.min(rate / 60, Math.abs(desired - speed));
      const yaw = p.yaw + (Math.sign(side + turn) * Math.max(-1.3, Math.min(1.3, speed * 0.21))) / 60;
      const sin = Math.sin(yaw),
        cos = Math.cos(yaw);
      const x = p.x + (sin * speed) / 60,
        z = p.z + (cos * speed) / 60;
      const hit = [-1.32, 0, 1.32].some((offset) => {
        const a = x + offset * sin,
          b = z + offset * cos;
        return world.water.depth(a, b) > 0.45 || world.blocked(a, b, 1.1) || parkedAt(a, b, i, 1.1);
      });
      if (hit) {
        impact = Math.abs(speed) * 3.6;
        speed = 0;
      } else Object.assign(p, { x, z, yaw });
    } else {
      p.yaw += turn * 0.035;
      const moving = forward !== 0 || side !== 0;
      const wantSprint = (held('ShiftLeft') || held('ShiftRight')) && moving && !crouched && !(active() && fight.crawl);
      if (campaign) {
        stepStamina(stamina, wantSprint, p.stairs && host.ranks()[6]>=1 ? .85 : 1);
      }
      const injury = active() ? computeInjuryFeedback(severityFromHp(fight.hp, 100)) : { speedScale: 1.0 };
      const allowSprint = wantSprint && (!campaign || !stamina.exhausted);
      const baseSpeed = active() && fight.crawl
        ? 1.3
        : crouched
          ? 1.9
          : allowSprint
            ? 7.8
            : 3.0;
      const depth = world.water.depth(p.x, p.z);
      const effSpeed = Math.min(baseSpeed * injury.speedScale, depth > 1.15 ? 1.6 : depth > 0.45 ? 2 : 8);
      const stride = effSpeed / 60 / Math.max(1, Math.hypot(forward, side));
      p.speed = moving ? effSpeed : 0;
      const sin = Math.sin(p.yaw),
        cos = Math.cos(p.yaw);
      const previousZ = p.z - deni.z;
      world.move(
        p,
        (forward * sin + side * cos) * stride,
        (forward * cos - side * sin) * stride,
        (x, z) => fence(x, z) || parkedAt(x, z),
      );
      const dx = Math.abs(p.x - deni.x - 2.15),
        dz = p.z - deni.z;
      if (dx < 0.59 && dz >= 2.7 && dz < 3 && previousZ < 2.7) p.upstairs = true;
      if (dx >= 0.59 || dz < -1.35 || dz >= 2.7) p.stairs = false;
      else if (previousZ < -1.35 || previousZ >= 2.7 || p.stairs) {
        p.stairs = true;
        p.upstairs = false;
      }
    }
    p.deck=world.deck(p.x,p.z,p.deck);
    if (campaign) {
      try {
        host.room().travel_move(p.x, p.z, p.yaw, p.upstairs, speed < 0, impact);
        if (impact>0) {
          const i=state.travel.occupied;
          const damage=state.vehicles[i].damage;
          state=read();
          if (impact<=8 && !(damage<100 && state.vehicles[i].damage>=100)) { dirty=true; return; }
          local.crashTick=renderTicks;
          const {blast,eject,shock}=crashResponse(impact,state.vehicles[i].max,damage,state.vehicles[i].damage);
          local.shock=shock;
          local.blast={tick:renderTicks,x:p.x,z:p.z,y:world.roadHeight(p.x,p.z)+p.deck,
            yaw:p.yaw,blast};
          audio.play(blast?'shot':'metal');
          if (eject) {
            message.textContent=exitCar(true);
            restore();
          }
        }
      } catch (error) {
        message.textContent = String(error);
        restore();
      }
    }
    dirty = true;
  }
  let take = 0;
  function footstep(radius) {
    sound(fight, p, radius, solid);
    if (!jump.grounded || driving() || world.water.depth(p.x,p.z) > 0.1) return;
    const inside = shelter(world.sites, p.x, p.z);
    const surface = inside ? 'tile' : world.roadDist(p.x,p.z)<3 ? 'asphalt' : 'gravel';
    audio.playEvent(stepEffect(surface, take++), crouched ? 0.12 : p.speed > 3 ? 0.36 : 0.24, { event: 'footstep' });
  }
  let wasDispatching = false;
  let renderTicks = 0, lastDraw = 0, lastHeight;
  function frame(now) {
    local.campaign = campaign;
    const frameMs = now - last;
    const elapsed = Math.min(100, frameMs);
    last = now;
    if (!host.paused()) {
      credit += elapsed * 0.06;
      const oldX = p.x,
        oldZ = p.z;
      while (credit >= 1) {
        credit--;
        if (!active() || !paused) {
          renderTicks++;
        }
        if (campaign && state.mission > 8 && state.mission < 40 && !host.paused() && !paused && !fight.dispatcherHeard) {
          const pad = world.byId.get('I2');
          quietPad(fight, pad && armed() && !dialogueUnsafe() && !fight.cues?.length &&
            !fight.shot && !fight.reload && Math.abs(p.speed ?? 0) < 0.05 && distance(pad) < 3);
        }
        if (armed() && !fight.hurt) {
          for (const i of state.mission && state.mission <= 38 ? availableJobs(jobs,state) : []) {
            const task = jobs[i].tasks[0];
            if ((tracking() && i!==fight.job) || state.travel.opening.jobs[i] || fight.offers?.includes(i) ||
                distance(task)>3 || !clear(p,task,solid) ||
                fight.walkers.some(w=>w.hp>0 && distance(w)<7)) continue;
            (fight.offers ??= []).push(i);
            enqueue(fight, jobs[i].id,task.offer);
            break;
          }
        }
        if (active()) {
          if (paused) continue;
          dirty = true;
          if (fight.hp <= 0) { local.useTick=null; continue; }
          if (dispatching()) {
            intro++;
            const effect = dispatchEffects.get(intro / 60);
            if (effect) audio.play(effect);
            if (intro >= 4080) {
              host.room().finish_dispatch();
              state = read();
            }
            continue;
          }
          if (!driving() && state.mission >= 3) districtWave(fight,state,p,world,solid);
          fieldStep();
          if (driving()) {
            fight.ticks++;
            if (fight.cooldown) fight.cooldown--;
            if (fight.shot) fight.shot--;
          }
          const environment = exposureAt(world, p, renderTicks / 60, posture.eyeHeightM + jump.yM,
            fight.smoke > 0 ? stops[4] : null, false);
          const footfall = p.speed > 0 && fight.ticks % 30 === 0;
          const radius = updateLev(audio, fight.ticks, {
            ...environment, speed: p.speed, crouched, exhausted: stamina.exhausted, hurt: fight.hurt,
            hush: fieldState.hush,
          });
          if (footfall && radius) footstep(radius);
          if (!driving()) tick(fight, { ...p, crouched, moving:p.speed>0, quiet:fieldState.hush>0,
            deep:world.water.depth(p.x,p.z)>0.45 }, world, solid, state.travel.opening.step, true);
          if (fight.walkers.some((w) => w.windup === 48)) audio.play('growl');
          if (fight.hurt === 42) audio.play('grit');
          const opening = state.travel.opening;
          if (!driving()) {
            const q = targetFor(stops,jobs,opening,fight);
            fight.submerged=world.water.depth(p.x,p.z)>1.6 ? (fight.submerged??0)+1 : 0;
            if (fight.submerged>=180 && host.room().recover_crossing()) {
              fight.submerged=0;
              if (state.side[7]==='ChoiceB' && !fight.lineUsed) fight.lineUsed=true;
              else if (state.mission>=10) fight.hp=Math.max(1,fight.hp-15);
              restore();
              message.textContent='Back at the ladder · cargo retained';
            }
            const previousArena = fight.arena?.id;
            const result = arenaStep(q,fight,distance(q),state.side);
            if (q?.boss && previousArena !== q.id && fight.arena?.id === q.id) {
              if (q.id === 'stripe' || q.id === 'impact') audio.play('b01_1');
              if (q.id === 'port' || q.id === 'starboard') audio.play('b02_1');
            }
            if (result && q.boss === 'B02') audio.play('b02_2');
            if (result) {
              message.textContent=result;
              if (q.boss==='B02' && host.room().recover_crossing()) restore();
            }
          }
          if (!driving() && !tracking()) {
            const current = stops[opening.step]?.id;
            if (current === 'racks') advanceCoach(fight,p,stops[opening.step-1],stops[opening.step]);
            if (current === 'courier') shadowCourier(fight,p,stops[opening.step]);
            if (current === 'bridge') advanceCart(fight,p,stops[opening.step-1],stops[opening.step]);
            if (current === 'residents') escortResidents(fight,p,stops[opening.step-1],world,solid);
          }
          follow(fight, opening.step, p, stops[8], world, solid);
          if (!dialogueUnsafe()) advancePeople(fight, castPositions(fight, opening, ladder), (a,b) => clear(a,b,solid));
        } else {
          if (campaign) {
            if (fight.cues?.length) dirty = true;
            if (fight.cues?.length && fight.hp > 0 && !dialogueUnsafe()) {
              const cue = fight.cues[0];
              if (!cue.cursor && ['cup_lev', 'cup_inez'].includes(cue.id)) audio.play(cue.id);
              advancePeople(fight, [], () => false);
            }
            if (fight.hp<=0) { local.useTick=null; continue; }
            if (!driving() && !state.phase10?.manifest) districtWave(fight,state,p,world,solid);
            fieldStep();
            if (driving()) {
              fight.ticks++;
              if (fight.shot) fight.shot--;
              if (fight.cooldown) fight.cooldown--;
            } else {
              if (p.speed>0 && !fieldState.hush && fight.ticks%30===0)
                footstep(p.speed>3?18:crouched?3:7);
              tick(fight,{...p,crouched,moving:p.speed>0,quiet:fieldState.hush>0,
                deep:world.water.depth(p.x,p.z)>0.45},world,solid,-1,true);
              if (fight.p0Tasks) {
                for (const task of Object.values(fight.p0Tasks)) {
                  if (task.id === 'hook_and_two_taps') {
                    if (!task.started || dialogueUnsafe()) continue;
                    // Keep the tap/wait choice accessible until the player responds.
                    if (task.elapsedTicks >= 56 * 60 && !task.ready) continue;
                    stepTask(task, fight.ticks);
                    closingDialogue(fight, state, task, p10Stops.at(-1).line);
                  } else stepTask(task, fight.ticks);
                }
              }
              if (fight.p0Bosses) {
                for (const enc of Object.values(fight.p0Bosses)) {
                  const res = stepBossEncounter(enc, false);
                  if (res?.event === 'window_open' && res.audio && !enc.accessibility?.muted) {
                    const phase = enc.id.toLowerCase() + '_' + enc.phase;
                    if (effects.has(phase)) audio.play(phase, 0.45, 'action', { event: 'window_open', branch: enc.id });
                  }
                }
              }
              if(fight.wave || fight.hurt || fight.p0Tasks || fight.p0Bosses) dirty=true;
            }
          }
          audio.updateExposure(exposureAt(world, p, renderTicks / 60,
            posture.eyeHeightM + jump.yM, null, driving()));
        }
        if (local.useTick!=null) {
          dirty=true;
          const feedback=advanceUse(local,renderTicks,fight,stamina,host.room(),armed());
          if (feedback) {
            message.textContent=feedback;
            flush();
            host.changed();
          }
        }
        local.climb=(local.climb ?? 0)*.82;
        if (keys.size || speed || !jump.grounded) {
          const previousFloor=driving()?null:surfaceAt(p.x,p.z,p);
          step();
          if (!driving()) {
            const rise=previousFloor==null ? 0 : surfaceAt(p.x,p.z,p)-previousFloor;
            if (rise<-.22 || !jump.grounded) jump.yM=Math.max(0,jump.yM-rise);
            if (jump.grounded && (p.stairs || rise>.035))
              local.climb=Math.sin(renderTicks*.26)*Math.min(1,Math.abs(rise)*28);
            stepJump(jump, held('KeyJ') > 0 && !(active() && fight.crawl), 0);
            if (jump.lastImpactSpeedMps>0) {
              local.landTick=renderTicks;
              const soft=campaign && host.ranks()[6]>=2 && world.water.depth(p.x,p.z)<=0;
              local.impact=jump.lastImpactSpeedMps*(soft ? .75 : 1);
              audio.play('gravel-0',Math.min(.6,local.impact*.055));
            }
          }
        } else {
          p.speed = 0;

          if (campaign) stepStamina(stamina, false, 1.0);
        }
        if (!driving()) {
          const wantPosture = active() && fight.crawl ? 'crawl' : crouched ? 'crouch' : 'stand';
          const prevEye = posture.eyeHeightM;
          stepPosture(posture, wantPosture, 2.2);
          if (Math.abs(posture.eyeHeightM - prevEye) > 1e-4) dirty = true;
        }
      }
      if (local.event) {
        const age = renderTicks - local.start;
        const event = local.event === 'PA_buy_time' && age >= 720
          ? age < 960 ? 'PA_reply_1' : 'PA_reply_2' : local.event;
        const offset = event === 'PA_reply_1' ? 720 : event === 'PA_reply_2' ? 960 : 0;
        const line = districtSubtitle(event, age - offset);
        if (line) message.textContent = line.speaker + ' · ' + line.text;
        else {
          local.event = null;
          message.textContent = '';
        }
      }
      if (dirty) {
        if (campaign && (!active() || driving())) state = read();
        el('field').hidden = !campaign || driving();
        if (!active()) { el('evidence').textContent=''; el('readout').textContent=campaign ? 'HP '+fight.hp+(fight.wave?' · '+fight.walkers.filter(w=>w.hp>0).length+' infected':'') : ''; el('caption').textContent=campaign && fight.hp > 0 && !dialogueUnsafe() ? fight.cues?.[0]?.text ?? '' : ''; }
        el('walk-map').hidden = dispatching();
        const near = nearest(world.sites);
        local.bed = districtBed(near, distance(near));
        const x = p.x - near.x,
          z = p.z - near.z;
        const inside = near.room && Math.abs(x) < near.w / 2 && Math.abs(z) < near.d / 2;
        const ground = inside
          ? roomHeight(near, p)
          : driving()
            ? world.roadHeight(p.x, p.z)
            : world.neighborhood.floorAt(p.x,p.z) ?? world.ground(p.x, p.z);
        lastDraw = renderTicks;
        lastHeight = ground + (p.deck??0) + posture.eyeHeightM + jump.yM;
        draw(
          p,
          lastHeight,
          campaign ? state : { ...state, travel: { ...state.travel, occupied: null } },
          campaign && !driving() ? fight : null,
          intro,
          renderTicks / 60,
          campaign && !driving() ? getLastCombatEffect(fight) : null,
          frameMs,
        );
        el('walk-status').hidden = dispatching();
        const closest=nearest(state.travel.parked);
        const vehicle=state.vehicles[state.travel.parked.indexOf(closest)];
        el('walk-status').textContent = [
          near.id,
          near.name.replace(/^BLDG_[A-Z]\d+_/, '').replaceAll('_', ' '),
          Math.round(distance(near)) + ' m',
          Math.round(ground) + ' m ASL',
          Math.round(((((p.yaw * 180) / Math.PI) % 360) + 360) % 360) + '°',
          inside && near.detail,
          campaign && !driving() && fight.armor>0 && fight.armor+' armor',
          campaign && !driving() && local.useTick!=null && local.item.name+' '+Math.floor((renderTicks-local.useTick)*100/58)+'%',
          campaign && !driving() && fight.weaponName && fight.weaponName + ' · Y Swap',
          campaign && !driving() && selected && 'X · ' + utilities[selected.ic_id] + ' ×' + selected.carried + ' · Z Throw',
          campaign && !driving() && host.ranks()[5]>=1 && distance(closest)<=5 &&
            vehicle.id+' · Fuel '+vehicle.fuel.toFixed(2)+' · Damage '+vehicle.damage.toFixed(0)+'%',
          campaign && !driving() && distance(closest)<=3.5 && !p.upstairs && (vehicle.key ? 'G · Start vehicle' : 'G · Take key'),
          campaign && !driving() && !active() && (fight.reload?'Reloading':fight.rounds+' / '+(fight.reserve === 4294967295 ? '∞' : fight.reserve)),
          campaign && !driving() && state.fragments.length > 0 && fieldState &&
            'Charge '+fight.charge+' · '+['V Knock','H Hush','B Recoil'].filter((_,i)=>state.fragments.length>=[1,2,4][i])
              .map((name,i)=>name+(fieldState.wait[i]?' '+Math.ceil(fieldState.wait[i]/60)+'s':'')).join(' · '),
        ]
          .filter(Boolean)
          .join(' · ');
        if (!active()) report(p.x, p.z, p.x - oldX, p.z - oldZ);
        controls(near);
        dirty = false;
      } else if (!active() && lastHeight !== undefined && renderTicks - lastDraw >= 3) {
        // Weather animates while idle without reporting a movement or advancing gameplay.
        lastDraw = renderTicks;
        const view = campaign ? state : { ...state, travel: { ...state.travel, occupied: null } };
        draw(p,lastHeight,view,campaign && !driving()?fight:null,intro,renderTicks/60,getLastCombatEffect(fight));
      }
    }
    if (wasDispatching && !dispatching()) {
      for (const name of dispatchEffects.values()) audio.stop(name);
    }
    wasDispatching = dispatching();
    audio.ambience(!campaign || paused || host.paused() || fight.hp <= 0 ? null :
      dispatching() ? 'booth_air' : shelter(world.sites, p.x, p.z) || driving() ? 'room' : local.bed ?? 'wind');
    audio.voice(campaign && !paused && !host.paused() && !dialogueUnsafe() && fight.hp > 0
      ? dispatching() ? dispatchVoice(intro) : fight.cues?.[0] : null,
      paused || host.paused() ? 'paused' : fight.hp <= 0 ? 'death' : dialogueUnsafe() ? 'danger' : 'complete');
    requestAnimationFrame(frame);
  }
  visit();
  requestAnimationFrame(frame);
  return {
    restore,
    flush,
    toggleMute: () => audio.toggle(),
    benchOpened() {
      if (campaign && state.mission && state.mission <= 24 && state.mission % 2 === 0 &&
          fight.benchDialogueMission !== state.mission) {
        fight.benchDialogueMission = state.mission;
        audio.play('bench');
        enqueue(fight, 'bench', 'Deni · Pencil marks on the left. Chips on the right.');
      }
    },
    reposition(x, z) {
      if (!campaign) {
        Object.assign(p, { x, z, upstairs: false });
        dirty = true;
      }
    },
  };
}
