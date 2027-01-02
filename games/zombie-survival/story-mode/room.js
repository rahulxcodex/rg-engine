import { titleScreen } from './title.js';
import init, {Clinic, MissionHost} from './pkg/second_bell.js';
await init();
const story = !new URLSearchParams(location.search).has('practice');
document.body.classList.toggle('story',story);
let room = story ? Clinic.new_story() : Clinic.start(), generation = 0, pending = '', aiming = false, saving = false;
const el = id => document.getElementById(id);
const cue = text => { el('cue').textContent = text };
const sysCue = text => { el('sys-cue').textContent = text };
const view = () => JSON.parse(room.view());
const sysView = () => JSON.parse(room.systems_view());
let ranks = view().levels;
const bench = el('bench');
if (story) el('walk-checkpoint').after(bench);
const survival = el('survival');
const menu = document.createElement('dialog');
const paused = () => menu.open || survival.open || bench.open || document.hidden || saving;
el('survival-open').onclick = () => {
  document.exitPointerLock?.();
  survival.showModal();
  const game = document.createElement('iframe');
  game.title = 'Deadzone · West Road';
  game.src = './pkg/Deadzone.html';
  survival.append(game);
  game.focus();
};
// Escape releases Deadzone's pointer lock and pauses the run. Only Return ends it.
survival.oncancel = event => event.preventDefault();
el('survival-close').onclick = () => survival.close();
survival.onclose = () => {
  survival.querySelector('iframe')?.remove();
  el('walk-view').focus();
};
const actions = [
  ['activate','Activate','v'], ['next','Next','x'], ['confirm','Confirm','c'],
  ['cancel','Cancel','Escape'], ['horn','Horn','h'], ['door','Toggle door','d'],
  ['fire','Fire','f'], ['reload','Reload','r'], ['swap','Swap weapon','q'],
  ['knock','Select Knock','1'], ['hush','Select Hush','2'], ['gutter','Inspect gutter','g'], ['sprint','Sprint','s']
];
function command(name) {
  if (paused()) return;
  if (name === 'activate' && el('preview').checked) {
    aiming = true;
    cue('Preview · ' + view().shape + ' · Confirm or cancel');
    return;
  }
  if (name === 'confirm' && !aiming) return;
  if (name === 'cancel') cue('Cancelled');
  aiming = false;
  if (!pending || name === 'cancel') pending = name === 'confirm' ? 'activate' : name;
}
for (const action of actions) {
  const [name,label,key] = action;
  const button = document.createElement('button');
  button.textContent = label;
  button.onclick = () => command(name);
  el('controls').append(button,' ');
  const field = document.createElement('label');
  const input = document.createElement('input');
  input.value = key; input.size = 6; input.readOnly = true;
  input.onkeydown = e => {
    if (e.key === 'Tab') return;
    e.preventDefault();
    if (!actions.some(a => a[2] === e.key)) input.value = action[2] = e.key;
  };
  field.append(label + ' ',input);
  el('keys').append(field);
}
window.addEventListener('keydown', e => {
  if (story || e.repeat || e.target.matches('input,select') || e.ctrlKey || e.metaKey || e.altKey) return;
  const action = actions.find(a => a[2] === e.key);
  if (action) { e.preventDefault(); command(action[0]); }
});
window.addEventListener('blur', () => { aiming = false; pending = 'cancel'; });
const insignia = {
  Knock: 'M3 12h4l3-8 4 16 3-8h4 M18 5q6 7 0 14',
  Hush: 'M3 10q9-10 18 0 M6 13q6-6 12 0 M9 16q3-3 6 0 M4 21L20 3',
  Recoil: 'M3 5l7 7-7 7 M11 5l7 7-7 7 M21 4v16',
  Dispatch: 'M7 21l5-13 5 13 M9 17h6 M7 4q-5 5 0 10 M17 4q5 5 0 10 M10 6q-3 3 0 6 M14 6q3 3 0 6',
  'Field care': 'M9 3h6v6h6v6h-6v6H9v-6H3V9h6z',
  Workshop: 'M14 4a5 5 0 0 0-5 7L3 17a3 3 0 0 0 4 4l7-7a6 6 0 0 0 7-7l-4 4-4-4 3-3z',
  Footwork: 'M4 4h7l1 6 4 4 5 1v5H3v-6l1-3z M3 17h18 M9 9h3 M9 12h5',
};
function rankIcon(name) {
  const svg = document.createElementNS('http://www.w3.org/2000/svg','svg');
  svg.setAttribute('viewBox','0 0 24 24');
  svg.setAttribute('aria-hidden','true');
  const path = document.createElementNS(svg.namespaceURI,'path');
  path.setAttribute('d',insignia[name]);
  path.setAttribute('pathLength','1');
  svg.append(path);
  return svg;
}
const levels = ['Knock','Hush','Recoil','Dispatch','Field care','Workshop','Footwork'].map((name,i) => {
  const label = document.createElement('label'), select = document.createElement('select');
  for(let n=0;n<=(i<3?2:4);n++) select.add(new Option(String(n),String(n)));
  const track = document.createElement('span');
  track.className = 'rank-track';
  track.setAttribute('aria-hidden','true');
  for (let j=1; j<select.options.length; j++) track.append(document.createElement('i'));
  label.append(rankIcon(name),name+' ',select,track); el('levels').append(label);
  return select;
});
function showRanks(before, after) {
  const reduced = document.body.classList.contains('reduced-motion') || matchMedia('(prefers-reduced-motion: reduce)').matches;
  levels.forEach((select,i) => {
    if (!reduced && before[i] !== after[i]) {
      const icon = select.parentElement.querySelector('path');
      icon.animate([{strokeDashoffset:1},{strokeDashoffset:0}],{
        duration:460, easing:'ease-out', direction:after[i]>before[i]?'normal':'reverse',
      });
    }
    const pips = select.nextElementSibling.children;
    for (let j=0; j<pips.length; j++) {
      const pip = pips[j];
      const filled = j < after[i];
      pip.classList.toggle('earned',filled);
      if ((j < before[i]) === filled || reduced) continue;
      const order = filled ? j-before[i] : before[i]-1-j;
      pip.animate([
        {transform:'scale(.55)', opacity:.35},
        {transform:'scale(1.25)', background:'#fff1ce'},
        {transform:'scale(1)', opacity:1},
      ], {duration:360, delay:order*85, easing:'ease-out', fill:'backwards'});
    }
  });
}
function refit(confirm) {
  try {
    const before = view().levels;
    el('balance').textContent = room.bench(Uint8Array.from(levels,s => Number(s.value)),confirm);
    if (confirm) { ranks=view().levels; showRanks(before,ranks); }
  } catch (e) { el('balance').textContent = String(e); }
}
bench.ontoggle = () => {
  pending = ''; aiming = false;
  if (bench.open) { walk?.benchOpened(); const ranks = view().levels; showRanks(ranks,ranks); ranks.forEach((n,i)=>levels[i].value=n); refit(false); }
  else if (story && !menu.open) el('walk-view').focus({ preventScroll: true });
};
el('compare').onclick = () => refit(false);
el('apply').onclick = () => refit(true);

function sysBtn(parent, label, action, arg = '') {
  const b = document.createElement('button');
  b.textContent = label;
  b.onclick = () => { sysCue(room.systems_action(action, arg)); drawSystems(); };
  parent.append(b, ' ');
}

// Wire Phase 3 interactive controls once.
for (const [lbl, a, arg] of [
  ['Overcast', 'weather_look', 'overcast'], ['Dusk', 'weather_look', 'dusk'],
  ['Blackout', 'weather_look', 'blackout'], ['Cold morning', 'weather_look', 'cold'],
  ['Toggle rain', 'weather_rain'], ['Vent F3 steam', 'water_vent_f3'],
  ['M11 lock', 'water_m11'], ['Step E4 pump', 'water_e4_step'],
  ['Drain C3 pool', 'water_c3_drain'], ['M24 spill warning', 'water_m24'],
  ['Spill release', 'water_spill_release'], ['M39 still lamps', 'water_m39']
]) sysBtn(el('water-controls'), lbl, a, arg || '');

for (const [lbl, a] of [
  ['Horn (spook deer)', 'wild_horn'], ['Noise (crows)', 'wild_noise'],
  ['Cup rhythm (ignore)', 'wild_cup_rhythm'], ['Settle crows', 'wild_settle_crows'],
  ['E3 distant bark', 'wild_e3_bark'], ['M35 start', 'wild_m35'],
  ['S15 dog w/ Kim', 'wild_s15'], ['Toggle skiff', 'wild_skiff']
]) sysBtn(el('wildlife-controls'), lbl, a);

for (const [lbl, a, arg] of [
  ['Take key', 'car_key'], ['Door', 'car_door'], ['Hood', 'car_hood'],
  ['Hazards', 'car_hazards'], ['Wipers', 'car_wipers'], ['Reverse lamps', 'car_reverse'],
  ['Flat left', 'car_flat', 'left'], ['Flat right', 'car_flat', 'right'], ['Repair flat', 'car_repair_flat'],
  ['Visor photo', 'car_visor'], ['Glovebox', 'car_glovebox'],
  ['Headlights', 'car_headlights'], ['Swap battery', 'car_battery'], ['Start car', 'car_start'],
  ['Pry hatch', 'car_pry'], ['Break glass', 'car_glass'], ['Drive 1 km mud', 'car_drive'],
  ['Collide 40 km/h', 'car_collision'], ['Roll downhill', 'car_roll'], ['Recover turnout', 'car_recover']
]) sysBtn(el('fleet-controls'), lbl, a, arg || '');

for (let i = 1; i <= 9; i++) sysBtn(el('fragment-controls'), `R0${i}`, 'frag_collect', String(i));

const distSel = document.createElement('select');
distSel.id = 'sys-district';
for (const d of ['A','B','C','D','E','F','G','H','I','J','K','L']) distSel.add(new Option(`District ${d}`, d));
distSel.value = 'I';
distSel.onchange = () => drawSystems();
const nodeSel = document.createElement('select');
nodeSel.id = 'sys-pa-node';
for (const n of ['1','2','3','4']) nodeSel.add(new Option(`Node ${n}`, n));
nodeSel.value = '1';
nodeSel.onchange = () => drawSystems();
el('secrets-controls').append(distSel, ' ', nodeSel, ' ');
function sysDistBtn(label, action, useNode = false) {
  const b = document.createElement('button');
  b.textContent = label;
  b.onclick = () => {
    const arg = useNode ? `${distSel.value}${nodeSel.value}` : distSel.value;
    sysCue(room.systems_action(action, arg));
    drawSystems();
  };
  el('secrets-controls').append(b, ' ');
}
sysDistBtn('Trigger PA', 'pa_trigger', true);
sysDistBtn('Solve/collect secret', 'secret_solve');
sysDistBtn('Inspect reward card', 'reward_card');
sysDistBtn('Step egg', 'egg_step');
sysBtn(el('secrets-controls'), 'Next visit', 'next_visit', '');
sysBtn(el('secrets-controls'), 'Power -> story bell', 'pa_bell_reject', '');

sysBtn(el('tt-controls'), 'Match round', 'tt_match');
sysBtn(el('tt-controls'), 'Miss round', 'tt_miss');
sysBtn(el('tt-controls'), 'Toggle symbol mode', 'tt_symbol_mode');
const ttInput = document.createElement('input');
ttInput.id = 'tt-custom';
ttInput.placeholder = 'S,L,S';
ttInput.size = 10;
el('tt-controls').append(ttInput, ' ');
const ttSend = document.createElement('button');
ttSend.textContent = 'Submit taps';
ttSend.onclick = () => { sysCue(room.systems_action('tt_custom', ttInput.value)); drawSystems(); };
el('tt-controls').append(ttSend, ' ');
sysBtn(el('tt-controls'), 'Replay', 'tt_replay');
sysBtn(el('sl-controls'), 'Replay', 'sl_replay');
sysBtn(el('ft-controls'), 'Toggle Gate 0', 'ft_gate', '0');
sysBtn(el('ft-controls'), 'Toggle Gate 1', 'ft_gate', '1');
sysBtn(el('ft-controls'), 'Toggle untimed', 'ft_untimed');
sysBtn(el('ft-controls'), 'Run cycle', 'ft_run');
sysBtn(el('ft-controls'), 'Replay', 'ft_replay');

function drawSystems() {
  const s = sysView();
  const assetNames = (s.terrain.assets || []).join(',');
  const grass = s.terrain.grass ? ` · Grass(r=${s.terrain.grass.bend_radius_m}m, nearOnly=${s.terrain.grass.bend_near_feet_only})` : '';
  el('sys-terrain').textContent = `Datum L2=${s.terrain.datum_m} m · Gauge=${s.terrain.rail_gauge_m} m · Steep links=${s.terrain.steep_links_needing_viaduct}${grass} · Assets=[${assetNames}] | ` +
    s.terrain.districts.map(d => `${d.district}:${d.low_m}-${d.high_m}m`).join(' ');
  const sitesSummary = (s.water.site_statuses || []).map(st => `${st.label}:${st.caption}[bypass=${st.dry_bypass_available},ladder=${st.ladder_safe_at_current_level}]`).join(' ; ');
  el('sys-water').textContent = `${s.water.look} · rain=${s.water.rain} · spill=${s.water.spill_stage} · F3vent=${s.water.f3_vented} · Llow=${s.water.l_tide_low} · E4=${s.water.e4_stage}/3 · C3drain=${s.water.c3_pool_drained} · LakeFilled=${s.water.lake_vela_filled} · Dlamps=${s.water.d_lamps_on}` + (sitesSummary ? ` | ${sitesSummary}` : '');
  el('sys-wildlife').textContent = `Dog=${s.wildlife.dog_stage} · DeerCleared=${s.wildlife.deer_cleared} · Crows=${s.wildlife.crows_airborne}/3 · Eel=${s.wildlife.eel_stage} · TroutLoops=${s.wildlife.trout_loops} darting=${s.wildlife.trout_darting}`;
  el('sys-fleet').textContent = `Fleet=${s.fleet.count} (${s.fleet.drivables} drivable) · key=${s.fleet.has_key} · batt=${s.fleet.battery} · door=${s.fleet.door_open} hood=${s.fleet.hood_open} lights=${s.fleet.headlights_on} haz=${s.fleet.hazards_on} wipers=${s.fleet.wipers_on} rev=${s.fleet.reverse_lamps_on} flat=${s.fleet.flat_tire_side || '-'} secured=${s.fleet.cargo_secured} odo=${(s.fleet.odometer_km || 0).toFixed(1)}km · fuel=${s.fleet.fuel.toFixed(1)} · dmg=${s.fleet.damage.toFixed(0)}% · heat=${s.fleet.heat.toFixed(0)}% · explosion=${s.fleet.explosion}`;
  el('sys-fragments').textContent = `Facets=${s.fragments.facets}/${s.fragments.max_facets} · Knock=${s.fragments.knock} · ` +
    s.fragments.sites.map(f => `${f.id}:${f.collected ? 'EMPTY' : 'READY'}`).join(' ');
  const paKey = (distSel.value || 'I') + (nodeSel.value || '1');
  const pa = s.secrets.pa_status?.[paKey] || { warm: s.secrets.i1_warm, cooling_ticks: s.secrets.i1_cooling_ticks, dest: s.secrets.i1_last_crowd_dest };
  const dSecret = s.secrets.secret_states?.[distSel.value || 'I'] || 'Untouched';
  el('sys-secrets').textContent = `PA nodes=${s.secrets.pa_nodes} · ${paKey} warm=${pa.warm} (${pa.cooling_ticks}t, dest=${pa.dest || '-'}, wired=${pa.wired_to || '-'}) · ${distSel.value} secret=${dSecret} · secrets=${s.secrets.secrets_solved} solved/${s.secrets.secrets_collected} collected · eggs=${s.secrets.eggs_solved}/12 · TaviBoot=${s.secrets.tavi_turned_boot_backward}`;
  el('sys-games').textContent = `TwoTaps=${s.minigames.two_taps.wins}W/${s.minigames.two_taps.misses}M sym=${s.minigames.two_taps.symbol_mode} target=${(s.minigames.two_taps.target || []).join(',')} cup=${s.minigames.two_taps.cup_decorated} (${s.minigames.two_taps.reaction}) | ShortLine=${s.minigames.short_line.moves}m ${s.minigames.short_line.outcome || 'playing'} first=${s.minigames.short_line.player_goes_first} stamped=${s.minigames.short_line.stamped} | FloatTest=${s.minigames.float_test.matched}/3 untimed=${s.minigames.float_test.untimed_mode} step=${s.minigames.float_test.step} gates=${JSON.stringify(s.minigames.float_test.gates)} skiff=${s.minigames.float_test.skiff_name || 'unnamed'}`;
  const board = el('sl-board');
  board.innerHTML = '';
  for (let r = 0; r < 3; r++) {
    for (let c = 0; c < 3; c++) {
      const b = document.createElement('button');
      b.textContent = s.minigames.short_line.board[r][c];
      b.onclick = () => { sysCue(room.systems_action('sl_turn', `${r},${c}`)); drawSystems(); };
      board.append(b);
    }
  }
}

// One transaction compares the reader's generation and replaces both copies.
function storage(bytes, album) {
  return new Promise((resolve,reject) => {
    const open = indexedDB.open('second-bell.clinic',1);
    open.onupgradeneeded = () => open.result.createObjectStore('slots');
    open.onerror = () => reject(open.error);
    open.onsuccess = () => {
      const db = open.result, tx = db.transaction('slots',bytes?'readwrite':'readonly');
      const slots = tx.objectStore('slots'), get = slots.get(story ? 2 : 1);
      let result;
      get.onsuccess = () => {
        result = get.result ?? {generation:0};
        if (!bytes) return;
        if (generation !== result.generation) { tx.abort(); return; }
        result = {generation:generation+1,current:bytes,previous:result.current};
        slots.put(result,story ? 2 : 1);
        // A journey overwrite or M38 replay must never erase another ending.
        if (story && album) slots.put(album, 'ending/' + album.branch);
      };
      tx.oncomplete = () => {db.close();resolve(result)};
      tx.onabort = () => {db.close();reject(tx.error ?? 'Another tab saved. Restore before writing.')};
    };
  });
}
async function checkpoint(write) {
  if (saving) return;
  saving = true;
  try {
    if(write)walk?.flush();
    const album = write && story ? JSON.parse(room.phase10_ending_album()) : null;
    const data = await storage(write ? room.save() : null, album);
    if (!data.current) throw 'No checkpoint yet';
    let restored, recovered = false;
    try { restored = Clinic.load(data.current); }
    catch(e) {
      if (write || !data.previous) throw e;
      restored = Clinic.load(data.previous); recovered = true;
    }
    if (!write) {
      room.free(); room = restored; ranks=view().levels; pending = ''; aiming = false; bench.open = false;
      drawSystems();
      walk?.restore(true);
    } else restored.free();
    generation = data.generation;
    updateReturnButton();
    cue(write ? 'Saved' : recovered ? 'Recovered previous checkpoint' : 'Restored');
  } catch(e) { cue((write?'Unsaved · ':'') + String(e)); if(story)el('walk-message').textContent=el('cue').textContent; }
  finally { saving = false; }
}
const returnButton = document.createElement('button');
returnButton.textContent = 'Return to M38';
returnButton.hidden = true;
function updateReturnButton() {
  returnButton.hidden = !story || !room.phase10_protected_return();
}
returnButton.onclick = () => {
  if (saving || !confirm('Return to the muster plan? Unsaved progress will be lost.')) return;
  try {
    const restored = Clinic.load(room.phase10_protected_return());
    room.free();
    room = restored;
    ranks = view().levels;
    pending = '';
    aiming = false;
    bench.open = false;
    drawSystems();
    walk.restore(true);
    updateReturnButton();
    el('walk-message').textContent = 'Returned to the M38 muster plan';
  } catch (error) {
    el('walk-message').textContent = String(error);
  }
};
if (story) {
  const albums = document.createElement('button');
  albums.textContent = 'Ending albums';
  albums.onclick = () => {
    const open = indexedDB.open('second-bell.clinic', 1);
    open.onupgradeneeded = () => open.result.createObjectStore('slots');
    open.onerror = () => cue('Cannot open the ending albums');
    open.onsuccess = () => {
      const db = open.result;
      const entries = db.transaction('slots').objectStore('slots')
        .getAll(IDBKeyRange.bound('ending/', 'ending/\uffff'));
      entries.onsuccess = () => {
        const summaries = entries.result.map(album => {
          const m = album.manifest;
          const title = { TheList: 'The List', TheSwap: 'The Swap', SecondBell: 'Second Bell' }[album.branch];
          return [title, 'Train · ' + m.train_ids.join(', '), 'Ridge · ' + (m.ridge_ids.join(', ') || 'empty'),
            ...m.cable_loads.map((load, i) => 'Load ' + (i + 1) + ' · ' + load.join(', ')),
            'Late helpers · ' + (album.late_helpers_read.join(', ') || 'none')].join('\n');
        });
        alert(summaries.join('\n\n') || 'Finish a departure to add its album.');
      };
      db.close();
    };
  };
  el('walk-checkpoint').append(returnButton, albums);
}
el('save').onclick = () => checkpoint(true);
el('load').onclick = () => checkpoint(false);
function draw() {
  const v = view();
  el('street').textContent = v.closed ? 'Door closed' :
    'Parked car · ' + v.car[0] + ' m   /   ' + v.walkers.map(([p,g])=>p[0]+' m · '+g).join('   /   ');
  el('weapon').textContent = v.weapon + ' · ' + v.magazine + ' / ' + (v.reserve ?? '∞') +
    (v.reloading ? ' · Reloading' : '');
  el('power').textContent = v.name + ' · ' + v.cost + ' charge';
  el('state').textContent = v.charge+' available · '+v.held+' held · '+(v.reason || 'Ready')+
    ' · '+(v.cooldown/60).toFixed(1)+' s cooldown · '+(v.hush/60).toFixed(1)+' s quiet';
}
let held = new Set();
function gamepad() {
  const pad = navigator.getGamepads?.()[0];
  const down = new Set();
  for (const [button, name] of [[5,'activate'],[15,'next'],[0,'confirm'],[1,'cancel']]) {
    if (!pad?.buttons[button]?.pressed) continue;
    down.add(button);
    if (!held.has(button)) command(name);
  }
  held = down;
}
drawSystems();
let vEast = 0.944, vNorth = 0.964, vVx = 3.0, vVy = 0.0;
function renderValley() {
  if (!el('valley-grid')) return;
  const v = JSON.parse(room.valley_view(vEast, vNorth, vVx, vVy));
  const liveSet = new Set(v.live_sectors.map(([c, r]) => c + ',' + r));
  const prevSet = new Set(v.preview_sectors.map(([c, r]) => c + ',' + r));
  const lines = ['District ' + v.district + ' · ' + v.district_name + ' · (' + v.east_km.toFixed(3) + ' E, ' + v.north_km.toFixed(3) + ' N) km · Live ' + v.live_sectors.length + ' (' + v.live_area_km2.toFixed(3) + ' km²) + Preview ' + v.preview_sectors.length];
  if (v.sector) {
    const [sc, sr] = v.sector;
    for (let r = sr + 2; r >= sr - 2; r--) {
      let row = '';
      for (let c = sc - 2; c <= sc + 2; c++) {
        const key = c + ',' + r;
        row += (c === sc && r === sr) ? '[L]' : liveSet.has(key) ? '[#]' : prevSet.has(key) ? '[+]' : ' . ';
      }
      lines.push(row);
    }
  }
  el('valley-grid').textContent = lines.join('\n');
  el('valley-details').textContent = 'Landmarks: ' + v.landmarks.map(l => l.id + ' (' + l.distance_m + ' m' + (l.refuge ? ', refuge' : '') + ')').join(', ') +
    ' | Homes: ' + v.homes.map(h => h.id + ' ' + h.household + ' (' + h.condition + ', ' + h.distance_m + ' m)').join(', ');
}
let walk;
el('walk-open').onclick = async function() {
  this.disabled = true;
  this.textContent = 'Loading valley models…';
  try {
    const {openWalk} = await import('./valley.js');
    el('walk').hidden = false;
    el('walk-message').textContent = 'Loading local models and textures…';
    walk = await openWalk(el('walk-view'), JSON.parse(room.valley_scene()), (x,z,dx,dz) => {
      vEast = x/1000;
      vNorth = z/1000;
      vVx = Math.sign(dx)*3;
      vVy = Math.sign(dz)*3;
      renderValley();
    }, {room:()=>room, ranks:()=>ranks, paused, changed:drawSystems, autosave:()=>checkpoint(true)});
    for (const [id,write] of [['walk-save',true],['walk-load',false]]) {
      el(id).onclick = async () => {
        await checkpoint(write);
        el('walk-message').textContent = el('cue').textContent;
        if (!menu.open && !bench.open) el('walk-view').focus({ preventScroll: true });
      };
    }
    el('walk-message').textContent = '';
    this.hidden = true;
    if(story) el('walk-mode').click();
  } catch (error) {
    console.error(error);
    el('walk').hidden = true;
    this.textContent = 'Retry 3D · '+error.message;
    this.disabled = false;
  }
};
if (el('valley-controls')) {
  for (const [label, de, dn] of [['North +250m',0,0.25],['South -250m',0,-0.25],['East +250m',0.25,0],['West -250m',-0.25,0]]) {
    const b = document.createElement('button');
    b.textContent = label;
    b.onclick = () => { vEast = Math.min(8, Math.max(0, vEast + de)); vNorth = Math.min(6, Math.max(0, vNorth + dn)); vVx = de * 12; vVy = dn * 12; walk?.reposition(vEast*1000,vNorth*1000); renderValley(); };
    el('valley-controls').append(b, ' ');
  }
  renderValley();
}
const invActions = [
  ['pickup:IC08','Pick up Pack (IC08)'],['pickup:IC21','+Cloth'],['pickup:IC20','+Scrap'],['pickup:IC22','+Resin'],
  ['store:IC02','Store Medkit'],['withdraw:IC02','Withdraw Medkit'],
  ['use_interrupt:IC02','Medkit (Hurt Interrupt)'],['throw_cancel:IC05','Frag (Cancel)'],['throw_wall:IC05','Frag (Wall Block)'],
  ['craft:wrap','Craft Wrap'],['craft:repair','Repair Tool'],
  ['tickets:12','+12 Side-Story Tickets'],['buy:plate','Buy Plate (10)'],['sell:plate','Sell Plate (5)'],
  ['fit:IC40','Fit Low Optic'],['fit:IC43','Fit Sling'],['wear:IC46','Wear Rain Shell'],['wear:IC50','Wear Mechanic Gloves'],
  ['equip:rainline_r18','Equip Rainline R18'],['tool:swing','Tool Swing'],['tool:charge','Tool Charge'],['tool:miss','Tool Miss']
];
function refreshInventory() {
  if (!el('inv-summary')) return;
  const inv = JSON.parse(room.inv_view());
  el('inv-summary').textContent = inv.subject_count + ' subjects · ' + inv.total_mass_kg.toFixed(2) + ' kg · ' +
    inv.depot_tickets + ' tickets · Pack: ' + (inv.olive_pack ? 'On' : 'Off') +
    ' · Tool: ' + inv.tool + ' (' + inv.tool_condition + '%)';
  const rows = inv.register.map(r => r.ic_id + ' ' + r.name + ' [' + r.carried + '/' + r.cap + (r.chest ? ', chest ' + r.chest : '') + '] · ' + r.mass_kg + ' kg · ' + r.slot);
  el('register-list').textContent = rows.join('  |  ');
}
if (el('inv-actions')) {
  for (const [cmd, label] of invActions) {
    const b = document.createElement('button');
    b.textContent = label;
    b.onclick = () => {
      el('inv-cue').textContent = room.inv_action(cmd);
      refreshInventory();
    };
    el('inv-actions').append(b, ' ');
  }
  refreshInventory();
}
let last = performance.now(), credit = 0;
function frame(now) {
  if(story)return;
  gamepad();
  if (!paused()) {
    credit += (now-last)*60;
    while (credit>=1000) {
      const cmd = pending;
      const message = room.step(cmd);
      pending = ''; credit -= 1000;
      if (message) cue(message);
      if (cmd === 'horn') drawSystems();
    }
    draw();
  }
  last = now;
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);

let activeMission = null;
function showMission(host) {
  if (activeMission) activeMission.free();
  activeMission = host;
  const v = JSON.parse(host.view());
  el('mission-status').textContent = `Loaded ${v.mission} · ${v.title} (beat ${v.beat_index})`;
}
el('load-code').onclick = () => {
  try {
    showMission(MissionHost.load_registered(el('mission-code').value.trim()));
  } catch (e) {
    el('mission-status').textContent = String(e);
  }
};
el('load-json').onclick = () => {
  try {
    showMission(MissionHost.load(el('mission-json').value, ''));
  } catch (e) {
    el('mission-status').textContent = String(e);
  }
};

const DEFAULT_FIELD_KEYS = { interact: 'KeyE', alternate: 'KeyQ', mute: 'KeyM', pause: 'KeyP', map: 'KeyN' };
function applyDisplayPrefs() {
  document.body.classList.toggle('large-captions', localStorage.getItem('second-bell-large-captions') === '1');
  document.body.classList.toggle('reduced-motion', localStorage.getItem('second-bell-reduced-motion') === '1');
}
function loadFieldKeys() {
  try {
    const parsed = JSON.parse(localStorage.getItem('second-bell-keybinds') || '{}');
    return { ...DEFAULT_FIELD_KEYS, ...(parsed && typeof parsed === 'object' ? parsed : {}) };
  } catch { return { ...DEFAULT_FIELD_KEYS }; }
}
function buildA11yPanel() {
  const panel = document.createElement('div');
  panel.id = 'a11y-panel';
  const capLabel = document.createElement('label');
  const capBox = document.createElement('input');
  capBox.type = 'checkbox';
  capBox.id = 'opt-large-captions';
  capBox.checked = localStorage.getItem('second-bell-large-captions') === '1';
  capBox.onchange = () => { localStorage.setItem('second-bell-large-captions', capBox.checked ? '1' : '0'); applyDisplayPrefs(); };
  capLabel.append(capBox, ' Enlarged captions');

  const motionLabel = document.createElement('label');
  const motionBox = document.createElement('input');
  motionBox.type = 'checkbox';
  motionBox.id = 'opt-reduced-motion';
  motionBox.checked = localStorage.getItem('second-bell-reduced-motion') === '1';
  motionBox.onchange = () => { localStorage.setItem('second-bell-reduced-motion', motionBox.checked ? '1' : '0'); applyDisplayPrefs(); };
  motionLabel.append(motionBox, ' Reduced motion');

  const muteBtn = document.createElement('button');
  muteBtn.type = 'button';
  muteBtn.id = 'opt-mute';
  muteBtn.textContent = 'Toggle mute';
  muteBtn.onclick = () => {
    if (!walk?.toggleMute) {
      el('walk-message').textContent = 'Loading audio…';
      return;
    }
    const isMuted = walk.toggleMute();
    muteBtn.textContent = isMuted ? 'Unmute audio' : 'Mute audio';
    el('walk-message').textContent = isMuted ? 'Muted' : 'Sound on';
  };

  const keyGrid = document.createElement('div');
  keyGrid.className = 'key-grid';
  const binds = loadFieldKeys();
  const inputs = [];
  for (const [act, label] of [['interact', 'Interact'], ['alternate', 'Alternate'], ['mute', 'Mute'], ['pause', 'Pause'], ['map', 'Map']]) {
    const lbl = document.createElement('label');
    const inp = document.createElement('input');
    inp.readOnly = true;
    inp.id = 'bind-' + act;
    inp.value = binds[act];
    inp.onkeydown = (ev) => {
      if (ev.key === 'Tab') return;
      ev.preventDefault();
      if (ev.code === 'Escape') return;
      const cur = loadFieldKeys();
      if (Object.entries(cur).some(([k, v]) => k !== act && v === ev.code)) return;
      cur[act] = ev.code;
      localStorage.setItem('second-bell-keybinds', JSON.stringify(cur));
      inp.value = ev.code;
    };
    inputs.push([act, inp]);
    lbl.append(label + ' ', inp);
    keyGrid.append(lbl);
  }
  const resetKeys = document.createElement('button');
  resetKeys.type = 'button';
  resetKeys.textContent = 'Reset keys';
  resetKeys.onclick = () => {
    localStorage.removeItem('second-bell-keybinds');
    for (const [act, inp] of inputs) inp.value = DEFAULT_FIELD_KEYS[act];
  };
  panel.append(capLabel, motionLabel, muteBtn, keyGrid, resetKeys);
  return panel;
}
applyDisplayPrefs();

if (story && location.protocol === 'karst:') {
  document.body.classList.add('desktop');
  menu.id='pause-menu';
  menu.innerHTML='<small>SECOND BELL　 /　 STORY MODE</small><h2>Paused</h2><button>Resume</button>';
  document.body.append(menu);
  menu.querySelector('button').onclick=()=>menu.close();
  menu.append(buildA11yPanel(),el('walk-checkpoint'),el('survival-open'),bench,el('walk-help'),el('cue'));
  const quit=document.createElement('button');
  quit.textContent='Quit to desktop';
  quit.onclick=()=>window.close();
  menu.append(quit);
  menu.onclose=()=>{ bench.open=false; el('walk-view').focus(); };
  window.addEventListener('keydown',event=>{
    const pauseKey = loadFieldKeys().pause;
    if (!walk || survival.open || event.repeat || !['Escape', pauseKey].includes(event.code)) return;
    event.preventDefault();
    event.stopPropagation();
    if (menu.open) menu.close();
    else menu.showModal();
  },true);
  titleScreen(async (resume) => {
    const open = el('walk-open');
    await open.onclick();
    if (resume && walk) await el('walk-load').onclick();
    el('walk-view').focus();
  });
} else if (story) {
  const toggle = document.createElement('button');
  toggle.id = 'a11y-toggle';
  toggle.type = 'button';
  toggle.textContent = 'Display & Input';
  const dlg = document.createElement('dialog');
  dlg.id = 'a11y-dialog';
  dlg.innerHTML = '<h2>Display &amp; Input</h2>';
  const closeBtn = document.createElement('button');
  closeBtn.type = 'button';
  closeBtn.textContent = 'Close';
  closeBtn.onclick = () => dlg.close();
  dlg.append(buildA11yPanel(), closeBtn);
  dlg.onclose = () => el('walk-view')?.focus();
  toggle.onclick = () => dlg.showModal();
  document.body.append(toggle, dlg);
  el('walk-open').click();
}
