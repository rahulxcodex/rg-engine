import "./style.css";
import {
  createIcons,
  Volume2,
  VolumeX,
  Maximize,
  Play,
  ChevronsRight,
  Backpack,
  BookOpen,
  Settings,
  Trophy,
  MapPin,
  Biohazard,
  Skull,
  Timer,
  Pause,
  Shield,
  Plus,
  X,
} from "lucide";
import { Game } from "./game.js";
const $ = (id) => document.getElementById(id);
const icons = {
  Volume2,
  VolumeX,
  Maximize,
  Play,
  ChevronsRight,
  Backpack,
  BookOpen,
  Settings,
  Trophy,
  MapPin,
  Biohazard,
  Skull,
  Timer,
  Pause,
  Shield,
  Plus,
  X,
};
const dialog = document.querySelector("dialog");
const options = {
  audio: true,
  weapons: 85,
  threats: 100,
  world: 70,
  interface: 80,
  captions: false,
  compress: false,
  reducedFlash: false,
  reducedMotion: false,
  markers: false,
  cycle: false,
  primary: 0,
  spawn: 0,
  finish: 0,
  quality: "Auto",
  sensitivity: 100,
  best: 0,
};
try {
  Object.assign(options, JSON.parse(localStorage.getItem("rg-deadzone")));
} catch {}
let game,
  loading,
  screen = "home";
function save() {
  try {
    localStorage.setItem("rg-deadzone", JSON.stringify(options));
  } catch {}
  $("best").textContent = options.best ? options.best + " KILLS" : "—";
  $("audio").innerHTML =
    '<i data-lucide="' + (options.audio ? "volume-2" : "volume-x") + '"></i>';
  $("audio").setAttribute("aria-pressed", options.audio);
  createIcons({ icons });
}
save();
$("audio").onclick = () => {
  options.audio = !options.audio;
  save();
};
$("full").onclick = async () => {
  try {
    if (document.fullscreenElement) await document.exitFullscreen();
    else await document.documentElement.requestFullscreen();
  } catch {
    panel(
      "Display",
      "Fullscreen unavailable",
      "<p>Open the game in its own browser tab to use fullscreen.</p>",
    );
  }
};
const dust = document.createElement("canvas");
dust.width = 670;
dust.height = 320;
const ctx = dust.getContext("2d");
ctx.fillRect(0, 0, 670, 320);
for (let i = 0; i < 9800; i++)
  ctx.clearRect(
    Math.random() * 670,
    Math.random() * 320,
    Math.random() ** 5 * 6 + 0.2,
    Math.random() ** 4 * 3 + 1,
  );
document.querySelector("h1").style.maskImage = "url(" + dust.toDataURL() + ")";
for (let i = 0; i < 52; i++) {
  const el = document.createElement("i");
  el.style.cssText =
    "left:" +
    Math.random() * 100 +
    "%;top:" +
    Math.random() * 120 +
    "%;animation-delay:-" +
    Math.random() * 9 +
    "s";
  $("embers").append(el);
}

function panel(tag, title, content, closable = true) {
  document.querySelector("article").innerHTML =
    "<small>" + tag + "</small><h2>" + title + "</h2>" + content;
  $("close").hidden = !closable;
  dialog.showModal();
}
function button(id, text, primary = false) {
  return (
    '<button id="' +
    id +
    '" class="' +
    (primary ? "primary" : "") +
    '">' +
    text +
    "</button>"
  );
}
function choice(label, id, items, value) {
  return (
    "<label>" +
    label +
    '<select id="' +
    id +
    '">' +
    items
      .map(
        (item, i) =>
          "<option " +
          (i === value ? "selected" : "") +
          ">" +
          item +
          "</option>",
      )
      .join("") +
    "</select></label>"
  );
}
$("kit").onclick = () => {
  panel(
    "Pre-deployment",
    "Loadout",
    choice(
      "Spawn",
      "spawn",
      ["South approach", "West road", "East road"],
      options.spawn,
    ) +
      choice(
        "Primary",
        "primary",
        ["AR-30 · Carbine", "S8 · Shotgun"],
        options.primary,
      ) +
      choice(
        "Finish",
        "finish",
        ["Sandstone", "Oxide red", "Arctic blue"],
        options.finish,
      ) +
      "<p>Carry a sidearm, two medkits, one plate, one energy boost, two frags, a smoke and a stun. Find a weapon case to unlock both primaries.</p>" +
      button("apply", "Equip", true),
  );
  $("apply").onclick = () => {
    options.spawn = $("spawn").selectedIndex;
    options.primary = $("primary").selectedIndex;
    options.finish = $("finish").selectedIndex;
    save();
    closePanel();
  };
};
const levels = {
  weapons: "Weapons",
  threats: "Infected",
  world: "Surroundings",
  interface: "Interface",
};
const toggles = {
  captions: "Threat captions",
  compress: "Reduced dynamic range",
  reducedFlash: "Reduced flashes",
  reducedMotion: "Reduced motion",
  markers: "Loot markers",
  cycle: "Daylight cycle",
};
function settings() {
  const modes = ["Auto", "High", "Low"];
  panel(
    "System",
    "Settings",
    choice("Graphics", "quality", modes, modes.indexOf(options.quality)) +
      '<label>Look speed<input id="sensitivity" type="range" min="30" max="200" value="' +
      options.sensitivity +
      '"></label><label>Sound<input type="checkbox" id="sfx" ' +
      (options.audio ? "checked" : "") +
      "></label>" +
      Object.entries(levels)
        .map(
          ([id, label]) =>
            `<label>${label}<input type="range" id="${id}" value="${options[id]}" min="0" max="100"></label>`,
        )
        .join("") +
      Object.entries(toggles)
        .map(
          ([id, label]) =>
            `<label>${label}<input type="checkbox" id="${id}" ${options[id] ? "checked" : ""}></label>`,
        )
        .join("") +
      button("apply", "Apply", true),
  );
  $("apply").onclick = () => {
    options.quality = $("quality").value;
    options.sensitivity = +$("sensitivity").value;
    options.audio = $("sfx").checked;
    for (const id of Object.keys(levels)) options[id] = +$(id).value;
    for (const id of Object.keys(toggles)) options[id] = $(id).checked;
    save();
    game?.resize();
    closePanel();
  };
}
$("settings").onclick = settings;
function manual() {
  panel(
    "Sector 07",
    "Field manual",
    `<p>Survive five waves. Hold the central helipad for five seconds to evacuate, or stay for harder waves. North is up on the radar. Orange dots mark infected. White dots mark loot. Follow the green dot to evacuate.</p>
  <p>Watch for fast runners and armored brutes. Aim for the head. Smoke breaks pursuit. Stuns freeze enemies. A backpack doubles supply limits.</p>
  <p><kbd>WASD</kbd> Move · <kbd>Shift</kbd> Sprint · <kbd>Space</kbd> Jump<br>
  <kbd>Mouse</kbd> Look · <kbd>Left / Right</kbd> Fire / Aim<br>
  <kbd>1 / 2 / 3</kbd> Rifle / Shotgun / Sidearm<br>
  <kbd>R</kbd> Reload · <kbd>E</kbd> Collect · <kbd>Esc</kbd> Pause<br>
  <kbd>H / P / B</kbd> Medkit / Plate / Boost<br>
  <kbd>G / Q / F</kbd> Frag / Smoke / Stun</p>
  <p>Touch screens use the left stick to move and a swipe to look. Tap supplies to use them. Play in landscape for more space.</p>`,
  );
}
$("manual").onclick = manual;
function closePanel() {
  dialog.close();
  if (screen === "paused") pauseMenu();
}
$("close").onclick = closePanel;
dialog.oncancel = (e) => {
  e.preventDefault();
  if (!$("close").hidden) closePanel();
};
function pauseMenu() {
  panel(
    "Karst Valley",
    "Paused",
    button("resume", "Resume", true) +
      button("help", "Field manual") +
      button("configure", "Settings") +
      button("exit", "End run"),
    false,
  );
  $("resume").onclick = () => start(false);
  $("help").onclick = manual;
  $("configure").onclick = settings;
  $("exit").onclick = () => finish(false);
}
function pause() {
  if (screen !== "playing") return;
  screen = "paused";
  game.stop();
  pauseMenu();
}
$("pause").onclick = pause;
function finish(won) {
  screen = "result";
  game.stop();
  const r = game.run;
  options.best = Math.max(options.best, r.kills());
  save();
  panel(
    "After action",
    won ? "Evacuated" : r.health() ? "Run ended" : "Overrun",
    "<p>Wave " +
      r.wave() +
      " · " +
      r.kills() +
      " kills · " +
      $("timer").textContent +
      "</p>" +
      button("again", "Play again", true) +
      button("exit", "Main menu"),
    false,
  );
  $("again").onclick = () => start(true);
  $("exit").onclick = () => {
    dialog.close();
    screen = "home";
    $("home").hidden = false;
    $("hud").hidden = true;
  };
}
async function start(reset) {
  dialog.close();
  if (!game) {
    const btn = $("deploy"),
      label = btn.innerHTML;
    btn.disabled = true;
    btn.textContent = "Loading valley…";
    screen = "loading";
    try {
      loading = new Game(options, pause, finish);
      loading.unlockAudio();
      await loading.init();
      game = loading;
      if (typeof REVIEW !== "undefined" && REVIEW) window.review = game;
    } catch (error) {
      console.error(error);
      if (document.pointerLockElement) document.exitPointerLock();
      screen = "home";
      panel(
        "Startup",
        "Could not start",
        "<p>Check that WebGL 2 is enabled in Chrome, then reload this page.</p>" +
          button("retry", "Reload", true),
      );
      $("retry").onclick = () => location.reload();
      return;
    } finally {
      btn.disabled = false;
      btn.innerHTML = label;
    }
  }
  screen = "playing";
  $("home").hidden = true;
  $("hud").hidden = false;
  game.start(reset);
}
$("deploy").onclick = () => start(true);
