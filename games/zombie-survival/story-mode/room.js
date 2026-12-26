import init, {Clinic} from './pkg/second_bell.js';
await init();
let room = Clinic.start(), generation = 0, pending = '', aiming = false, saving = false;
const el = id => document.getElementById(id);
const cue = text => { el('cue').textContent = text };
const sysCue = text => { el('sys-cue').textContent = text };
const view = () => JSON.parse(room.view());
const sysView = () => JSON.parse(room.systems_view());
const bench = el('bench');
const paused = () => bench.open || document.hidden || saving;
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
  if (e.repeat || e.target.matches('input,select') || e.ctrlKey || e.metaKey || e.altKey) return;
  const action = actions.find(a => a[2] === e.key);
  if (action) { e.preventDefault(); command(action[0]); }
});
window.addEventListener('blur', () => { aiming = false; pending = 'cancel'; });
const levels = ['Knock','Hush','Recoil','Dispatch','Field care','Workshop','Footwork'].map((name,i) => {
  const label = document.createElement('label'), select = document.createElement('select');
  for(let n=0;n<=(i<3?2:4);n++) select.add(new Option(String(n),String(n)));
  label.append(name+' ',select); el('levels').append(label);
  return select;
});
function refit(confirm) {
  try {
    el('balance').textContent = room.bench(Uint8Array.from(levels,s => Number(s.value)),confirm);
  } catch (e) { el('balance').textContent = String(e); }
}
bench.ontoggle = () => {
  pending = ''; aiming = false;
  if (bench.open) { view().levels.forEach((n,i)=>levels[i].value=n); refit(false); }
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
  ['Drain C3 pool', 'water_c3_drain'], ['M24 spill warning', 'water_m24'], ['M39 still lamps', 'water_m39']
]) sysBtn(el('water-controls'), lbl, a, arg || '');

for (const [lbl, a] of [
  ['Horn (spook deer)', 'wild_horn'], ['Noise (crows)', 'wild_noise'],
  ['Cup rhythm (ignore)', 'wild_cup_rhythm'], ['S15 dog w/ Kim', 'wild_s15'], ['Toggle skiff', 'wild_skiff']
]) sysBtn(el('wildlife-controls'), lbl, a);

for (const [lbl, a] of [
  ['Take key', 'car_key'], ['Visor photo', 'car_visor'], ['Glovebox', 'car_glovebox'],
  ['Headlights', 'car_headlights'], ['Swap battery', 'car_battery'], ['Start car', 'car_start'],
  ['Pry hatch', 'car_pry'], ['Break glass', 'car_glass'], ['Drive 1 km mud', 'car_drive'],
  ['Collide 40 km/h', 'car_collision'], ['Roll downhill', 'car_roll'], ['Recover turnout', 'car_recover']
]) sysBtn(el('fleet-controls'), lbl, a);

for (let i = 1; i <= 9; i++) sysBtn(el('fragment-controls'), `R0${i}`, 'frag_collect', String(i));

const distSel = document.createElement('select');
distSel.id = 'sys-district';
for (const d of ['A','B','C','D','E','F','G','H','I','J','K','L']) distSel.add(new Option(`District ${d}`, d));
distSel.value = 'I';
el('secrets-controls').append(distSel, ' ');
function sysDistBtn(label, action) {
  const b = document.createElement('button');
  b.textContent = label;
  b.onclick = () => { sysCue(room.systems_action(action, distSel.value)); drawSystems(); };
  el('secrets-controls').append(b, ' ');
}
sysDistBtn('Trigger PA', 'pa_trigger');
sysDistBtn('Solve/collect secret', 'secret_solve');
sysDistBtn('Inspect reward card', 'reward_card');
sysDistBtn('Step egg', 'egg_step');
sysBtn(el('secrets-controls'), 'Next visit', 'next_visit', '');
sysBtn(el('secrets-controls'), 'Power -> story bell', 'pa_bell_reject', '');

sysBtn(el('tt-controls'), 'Match round', 'tt_match');
sysBtn(el('tt-controls'), 'Miss round', 'tt_miss');
sysBtn(el('tt-controls'), 'Replay', 'tt_replay');
sysBtn(el('sl-controls'), 'Replay', 'sl_replay');
sysBtn(el('ft-controls'), 'Toggle Gate 0', 'ft_gate', '0');
sysBtn(el('ft-controls'), 'Toggle Gate 1', 'ft_gate', '1');
sysBtn(el('ft-controls'), 'Run cycle', 'ft_run');
sysBtn(el('ft-controls'), 'Replay', 'ft_replay');

function drawSystems() {
  const s = sysView();
  el('sys-terrain').textContent = `Datum L2=${s.terrain.datum_m} m · Gauge=${s.terrain.rail_gauge_m} m · Steep links=${s.terrain.steep_links_needing_viaduct} | ` +
    s.terrain.districts.map(d => `${d.district}:${d.low_m}-${d.high_m}m`).join(' ');
  el('sys-water').textContent = `${s.water.look} · rain=${s.water.rain} · spill=${s.water.spill_stage} · F3vent=${s.water.f3_vented} · Llow=${s.water.l_tide_low} · E4=${s.water.e4_stage}/3 · C3drain=${s.water.c3_pool_drained} · LakeFilled=${s.water.lake_vela_filled} · Dlamps=${s.water.d_lamps_on}`;
  el('sys-wildlife').textContent = `Dog=${s.wildlife.dog_stage} · DeerCleared=${s.wildlife.deer_cleared} · Crows=${s.wildlife.crows_airborne}/3 · Eel=${s.wildlife.eel_stage} · TroutLoops=${s.wildlife.trout_loops} darting=${s.wildlife.trout_darting}`;
  el('sys-fleet').textContent = `Fleet=${s.fleet.count} (${s.fleet.drivables} drivable) · key=${s.fleet.has_key} · batt=${s.fleet.battery} · fuel=${s.fleet.fuel.toFixed(1)} · dmg=${s.fleet.damage.toFixed(0)}% · heat=${s.fleet.heat.toFixed(0)}% · explosion=${s.fleet.explosion}`;
  el('sys-fragments').textContent = `Facets=${s.fragments.facets}/${s.fragments.max_facets} · Knock=${s.fragments.knock} · ` +
    s.fragments.sites.map(f => `${f.id}:${f.collected ? 'EMPTY' : 'READY'}`).join(' ');
  el('sys-secrets').textContent = `PA nodes=${s.secrets.pa_nodes} · I1 warm=${s.secrets.i1_warm} (${s.secrets.i1_cooling_ticks}t, dest=${s.secrets.i1_last_crowd_dest || '-'}) · secrets=${s.secrets.secrets_solved} solved/${s.secrets.secrets_collected} collected · eggs=${s.secrets.eggs_solved}/12 · TaviBoot=${s.secrets.tavi_turned_boot_backward}`;
  el('sys-games').textContent = `TwoTaps=${s.minigames.two_taps.wins}W/${s.minigames.two_taps.misses}M cup=${s.minigames.two_taps.cup_decorated} (${s.minigames.two_taps.reaction}) | ShortLine=${s.minigames.short_line.moves}m ${s.minigames.short_line.outcome || 'playing'} first=${s.minigames.short_line.player_goes_first} stamped=${s.minigames.short_line.stamped} | FloatTest=${s.minigames.float_test.matched}/3 step=${s.minigames.float_test.step} gates=${JSON.stringify(s.minigames.float_test.gates)} skiff=${s.minigames.float_test.skiff_name || 'unnamed'}`;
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
function storage(bytes) {
  return new Promise((resolve,reject) => {
    const open = indexedDB.open('second-bell.clinic',1);
    open.onupgradeneeded = () => open.result.createObjectStore('slots');
    open.onerror = () => reject(open.error);
    open.onsuccess = () => {
      const db = open.result, tx = db.transaction('slots',bytes?'readwrite':'readonly');
      const slots = tx.objectStore('slots'), get = slots.get(1);
      let result;
      get.onsuccess = () => {
        result = get.result ?? {generation:0};
        if (!bytes) return;
        if (generation !== result.generation) { tx.abort(); return; }
        result = {generation:generation+1,current:bytes,previous:result.current};
        slots.put(result,1);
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
    const data = await storage(write ? room.save() : null);
    if (!data.current) throw 'No checkpoint yet';
    let restored, recovered = false;
    try { restored = Clinic.load(data.current); }
    catch(e) {
      if (write || !data.previous) throw e;
      restored = Clinic.load(data.previous); recovered = true;
    }
    if (!write) {
      room.free(); room = restored; pending = ''; aiming = false; bench.open = false;
      drawSystems();
    } else restored.free();
    generation = data.generation;
    cue(write ? 'Saved' : recovered ? 'Recovered previous checkpoint' : 'Restored');
  } catch(e) { cue((write?'Unsaved · ':'') + String(e)); }
  finally { saving = false; }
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
let last = performance.now(), credit = 0;
function frame(now) {
  gamepad();
  if (!paused()) {
    credit += (now-last)*60;
    while (credit>=1000) {
      const message = room.step(pending);
      pending = ''; credit -= 1000;
      if (message) cue(message);
    }
    draw();
  }
  last = now;
  requestAnimationFrame(frame);
}
requestAnimationFrame(frame);
