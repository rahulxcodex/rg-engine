import init, {Clinic, MissionHost} from './pkg/second_bell.js';
import {aimPoint, street} from './street.js';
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
  ['knock','Select Knock','1'], ['hush','Select Hush','2'], ['gutter','Inspect gutter','g'], ['sprint','Sprint','s'], ['recoil','Select Recoil','3'], ['inspect','Inspect metal','i'], ['walk','Walk','w'],
  ['medkit','Medkit','m'], ['plate','Armor plate','p'], ['wrap','Wrap','b']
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
  el(['fire','reload','activate'].includes(name)?'quick':'controls').append(button,' ');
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
  if (e.repeat || e.target.matches('input,select,textarea,[contenteditable]') || e.ctrlKey || e.metaKey || e.altKey) return;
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
const benefits = [
  ['18 m reach','270 tick cooldown'],['420 ticks quiet','25 charge'],['5 m reach','25 m crack'],
  ['Speaker radius','Crowd preview','Delay relay 5 s','Pair horns'],
  ['Walk while wrapping','Ally callouts','Extra kit','Heal 10 on rescue'],
  ['Inspect at 5 m','Extra scrap','Camp fitting','Field repair'],
  ['15% less climb drain','Quiet dry landing','Shallow carry','Free shove after brace']
];
for (const select of levels) select.onchange = () => refit(false);
function refit(confirm) {
  el('benefits').textContent = levels.flatMap((s,i)=>benefits[i].slice(0,Number(s.value))).join(' · ');
  try {
    el('balance').textContent = room.bench(Uint8Array.from(levels,s => Number(s.value)),confirm);
  } catch (e) { el('balance').textContent = String(e); }
}
bench.ontoggle = () => {
  pending = ''; aiming = false;
  if (bench.open) { view().levels.forEach((n,i)=>levels[i].value=n); refit(false); }
};
el('compare').onclick = () => refit(false);
el('apply').onclick = () => { refit(true); refreshInventory(); };
let original = null;
for (const [action,label] of Object.entries({
  dispatch:'Inspect horns',delay:'Delay one horn',pair:'Pair horns',
  field:'Rescue ally',workshop:'Inspect and dismantle',footwork:'Climb, land and brace'
})) {
  const button = document.createElement('button');
  button.textContent = label;
  button.onclick = () => {
    if (!original || paused()) return;
    el('drill-result').textContent = room.training_drill(action);
    refreshInventory();
  };
  el('drills').append(button);
}
el('practice').onclick = () => {
  if (saving) return;
  if (original) { room.free(); room = original; original = null; }
  else {
    original = room; room = Clinic.start();
    room.systems_action('training','');
    if (!el('hunt').checked) {
      for(let i=2;i<=9;i++) room.systems_action('frag_collect',String(i));
    }
  }
  el('hunt').disabled = Boolean(original);
  el('training').hidden = !original;
  el('drill-result').textContent = '';
  taps='';
  el('save').disabled = el('load').disabled = Boolean(original);
  el('practice').textContent = original ? 'Return to your room' : 'Try all ranks in a separate practice room';
  view().levels.forEach((n,i)=>levels[i].value=n);
  refit(false); refreshInventory(); drawSystems(); showAddress(true); draw();
  el('fit-result').textContent = '';
  cue(original ? 'Practice · saves disabled' : 'Returned');
};
const road = el('road');
road.onclick = e => { if (!paused()) room.aim(...aimPoint(road,e)); };
el('metal').onclick = () => { if (!paused()) room.aim(...view().car); };
let target = 0;
el('target').onclick = () => {
  const visible = view().walkers;
  if (!paused() && visible.length) room.aim(...visible[target++ % visible.length][0]);
};
el('defend').onclick = () => { target=0; command('defend'); };
for (const [id,name] of JSON.parse(room.inv_view()).weapons) el('armory').add(new Option(name,id));
for (const id of ['equip','reader-on','reader-off']) el(id).onclick = () => {
  if (saving) return;
  const action = id==='equip' ? 'equip:'+el('armory').value : id.replace('-',':');
  el('fit-result').textContent = room.inv_action(action);
  refreshInventory(); draw();
};

function sysBtn(parent, label, action, arg = '') {
  const b = document.createElement('button');
  b.textContent = label;
  b.onclick = () => { if (paused()) return; if (action==='tt_replay') taps=''; sysCue(room.systems_action(action, arg)); drawSystems(); };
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
  b.onclick = () => { if (paused()) return; sysCue(room.systems_action(action, distSel.value)); drawSystems(); };
  el('secrets-controls').append(b, ' ');
}
sysDistBtn('Trigger PA', 'pa_trigger');
sysDistBtn('Solve/collect secret', 'secret_solve');
sysDistBtn('Inspect reward card', 'reward_card');
sysDistBtn('Step egg', 'egg_step');
sysBtn(el('secrets-controls'), 'Next visit', 'next_visit', '');
sysBtn(el('secrets-controls'), 'Power -> story bell', 'pa_bell_reject', '');

let taps = '';
for (const [name,symbol] of [['Short','.'],['Long','-'],['Clear',''],['Submit','submit']]) {
  const b = document.createElement('button');
  b.textContent = name;
  b.onclick = () => {
    if (paused()) return;
    if (symbol === 'submit') { sysCue(room.systems_action('tt_submit',taps)); taps=''; }
    else taps = symbol ? (taps+symbol).slice(0,5) : '';
    drawSystems();
  };
  el('tt-controls').append(b);
}
sysBtn(el('tt-controls'), 'Replay', 'tt_replay');
sysBtn(el('sl-controls'), 'Replay', 'sl_replay');
sysBtn(el('ft-controls'), 'Toggle Gate 0', 'ft_gate', '0');
sysBtn(el('ft-controls'), 'Toggle Gate 1', 'ft_gate', '1');
sysBtn(el('ft-controls'), 'Advance one float', 'ft_step');
sysBtn(el('ft-controls'), 'Replay', 'ft_replay');

function drawSystems() {
  const s = sysView();
  const round = s.minigames.two_taps;
  el('sequence').textContent = round.outcome == null ? 'Repeat '+round.target+' · Your taps '+taps : (round.outcome?'Cup decorated':'Two misses · replay');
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
  if (board.dataset.state === JSON.stringify(s.minigames.short_line.board)) return;
  board.dataset.state = JSON.stringify(s.minigames.short_line.board);
  board.innerHTML = '';
  for (let r = 0; r < 3; r++) {
    for (let c = 0; c < 3; c++) {
      const b = document.createElement('button');
      const tile = s.minigames.short_line.board[r][c];
      b.textContent = {NE:'└',ES:'┌',SW:'┐',WN:'┘'}[tile];
      b.setAttribute('aria-label', 'Row '+(r+1)+' column '+(c+1)+' '+tile);
      b.onclick = () => { if (paused()) return; sysCue(room.systems_action('sl_turn', `${r},${c}`)); drawSystems(); };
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
  if (saving || original) return;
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
      room.free(); room = restored; taps=''; pending = ''; aiming = false; bench.open = false;
      drawSystems(); refreshInventory(); showAddress(true); draw();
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
  street(road,v);
  el('defend').disabled = v.defense && v.hp>0 && v.remaining>0;
  el('defend').textContent = v.defense ? 'Restart defense' : 'Start defense';
  el('street').textContent = (v.closed ? 'Door closed · ' :
    'Parked car · ' + v.car[0] + ' m   /   ') + v.walkers.map(([p,g])=>p[0]+' m · '+g).join('   /   ');
  el('weapon').textContent = v.weapon + ' · ' + v.magazine + ' / ' + (v.reserve ?? '∞') +
    (v.reloading ? ' · Reloading' : '');
  el('power').textContent = v.name + ' · ' + v.cost + ' charge';
  el('state').textContent = v.charge+' available · '+v.held+' held · '+(v.treat || v.reason || 'Ready')+
    ' · '+(v.cooldown/60).toFixed(1)+' s cooldown · '+(v.hush/60).toFixed(1)+' s quiet'+
    ' · Shield '+v.shield+(v.bleeding?' · Bleeding':'')+(v.marked?' · Metal marked':'')+(v.notch?' · Recovery primed':'')+(v.bob?' · Walk bob ×'+v.bob:'');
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
if (el('valley-controls')) {
  for (const [label, de, dn] of [['North +250m',0,0.25],['South -250m',0,-0.25],['East +250m',0.25,0],['West -250m',-0.25,0]]) {
    const b = document.createElement('button');
    b.textContent = label;
    b.onclick = () => { vEast = Math.min(8, Math.max(0, vEast + de)); vNorth = Math.min(6, Math.max(0, vNorth + dn)); vVx = de * 12; vVy = dn * 12; renderValley(); };
    el('valley-controls').append(b, ' ');
  }
  renderValley();
}
let addressKey = '';
function showAddress(force=false) {
  const a = JSON.parse(room.address_view());
  const key = JSON.stringify(a);
  if (!force && key === addressKey) return;
  addressKey = key;
  const panel = el('local');
  panel.replaceChildren();
  const line = text => { const p = document.createElement('p'); p.textContent = text; panel.append(p); };
  function add(label,action,arg='') {
    const b = document.createElement('button');
    b.textContent = label;
    b.onclick = () => {
      if (paused()) return;
      el('visit-result').textContent = room.visit(action,arg);
      showAddress(true); drawSystems(); refreshInventory();
    };
    panel.append(b);
  }
  vEast = a.east; vNorth = a.north; renderValley();
  line(a.id+' · '+a.name+' · '+Math.floor(a.time/60)+' min walked · '+a.action);
  for(const id of a.exits) add('Walk to '+id,'walk',id);
  if(a.shard) {
    line('R0'+a.shard.id+' · '+(a.shard.empty?'Empty recess':a.shard.clue));
    if(!a.shard.empty) {
      add(a.shard.action,'inspect');
      if(a.shard.hint) line(a.shard.hint);
    }
  }
  for(const h of a.homes) {
    line(h.id+' · '+h.name+' — '+h.evidence+' '+h.interaction);
    if(h.empty) line('Kitchen searched');
    else add('Search '+h.id,'search',h.id);
    if(h.id==='I01') {
      for(const [arg,label] of Object.entries({knock:'Knock twice',force:'Force door',lift:'Lift ladle',pull:'Pull drawer',lower:'Lower radio',decoy:'Leave radio high',avoid:'Avoid tread',creak:'Creak stair',return:'Return meter',borrow:'Borrow meter'})) add(label,'cottage',arg);
      line((a.cottage.door_needs_repair?'Broken latch':'Latch intact')+' · '+(a.cottage.handwritten_iou?'Meter borrowed':'Meter in case'));
    }
  }
}
showAddress();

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
      if (paused()) return;
      el('inv-cue').textContent = room.inv_action(cmd);
      refreshInventory();
    };
    el('inv-actions').append(b, ' ');
  }
  refreshInventory();
}
let systemsTime = 0, last = performance.now(), credit = 0;
function frame(now) {
  gamepad();
  if (!paused()) {
    credit += Math.min(now-last,250)*60;
    while (credit>=1000) {
      const message = room.step(pending);
      if (pending === 'horn' || pending === 'gutter') drawSystems();
      pending = ''; credit -= 1000;
      if (message) cue(message);
    }
    draw();
  }
  if (!paused() && now - systemsTime >= 500) {
    systemsTime = now; showAddress();
    if (document.querySelector('#atlas3 details[open]')) drawSystems();
    if (el('register-list').parentElement.open) refreshInventory();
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
