import init, {Clinic} from './pkg/second_bell.js';
await init();
let room = Clinic.start(), generation = 0, pending = '', aiming = false, saving = false;
const el = id => document.getElementById(id);
const cue = text => { el('cue').textContent = text };
const view = () => JSON.parse(room.view());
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
