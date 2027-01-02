// Deterministic event-to-effect routing for Second Bell Story Mode.
// Covers all 616 manifest effects plus the 2 B03 cane surface tap supplements
// (`cane_tap_wood`, `cane_tap_tile`) without mutating the frozen 1,461-row snapshot.
import { effects } from './recordings.js';

export const INFECTED_TYPES = Object.freeze([
  'walker', 'runner', 'breaker', 'brute', 'wader',
  'listener', 'sleeper', 'clinger', 'bell_carrier', 'shadow',
]);
export const INFECTED_ACTIONS = Object.freeze(['idle', 'alert', 'attack', 'impact', 'fall']);

export const WEAPON_IDS = Object.freeze([
  'ar30', 's8', 'p15', 'service', 'coil', 'bow', 'flare', 't6', 'r18', 'k4', 's3', 'f2',
]);
export const WEAPON_EVENTS = Object.freeze(['attack', 'cycle', 'empty', 'reload', 'seat', 'room', 'valley']);

export const STEP_SURFACES = Object.freeze([
  'asphalt', 'gravel', 'soil', 'mud', 'wood', 'metal', 'water', 'glass', 'tile',
]);

export const VEHICLE_KINDS = Object.freeze(['van', 'pickup']);
export const VEHICLE_STATES = Object.freeze(['start', 'idle', 'run', 'pull', 'coast', 'off']);

export const UI_ACTIONS = Object.freeze([
  'move', 'confirm', 'back', 'block', 'save', 'warning', 'hint', 'unlock', 'trade', 'map', 'empty',
]);

export const SUPPLEMENTARY_EFFECTS = Object.freeze({
  b03_cane_wood: 'cane_tap_wood',
  b03_cane_tile: 'cane_tap_tile',
});

// Explicit domain mapping for every single non-parameterized effect in manifest.tsv.
// Each entry maps an effect ID -> { bus, event, loop }.
export const NAMED_EFFECT_ROUTES = Object.freeze({
  // Clinic, M05, M39-M40
  cup_slide: { bus: 'action', event: 'cup_slide', loop: false },
  cup_three: { bus: 'action', event: 'cup_three', loop: false },
  cup_hook: { bus: 'action', event: 'cup_hook', loop: false },
  pipe_dinner: { bus: 'action', event: 'pipe_dinner', loop: false },
  first_call: { bus: 'action', event: 'first_call', loop: false },
  far_signal: { bus: 'action', event: 'far_signal', loop: false },
  s24_crank: { bus: 'action', event: 's24_crank', loop: false },
  relay: { bus: 'action', event: 'relay', loop: false },
  horn_idle: { bus: 'ambience', event: 'horn_idle', loop: true },
  reel_stop: { bus: 'action', event: 'reel_stop', loop: false },
  tape_air: { bus: 'ambience', event: 'tape_air', loop: false },
  splice: { bus: 'action', event: 'splice', loop: false },
  record_key: { bus: 'action', event: 'record_key', loop: false },
  body_impact: { bus: 'action', event: 'body_impact', loop: false },

  // R01-R09 & reader
  locker: { bus: 'action', event: 'fragment_tell', loop: false },
  rail: { bus: 'action', event: 'fragment_tell', loop: false },
  tile_reader: { bus: 'action', event: 'fragment_tell', loop: false },
  rainline_pointer: { bus: 'action', event: 'fragment_tell', loop: false },
  snowglass_leaf: { bus: 'action', event: 'fragment_tell', loop: false },
  kiln_catch: { bus: 'action', event: 'fragment_tell', loop: false },
  charge: { bus: 'action', event: 'resonance_charge', loop: false },
  hush_out: { bus: 'action', event: 'resonance_hush_end', loop: false },

  // Weather, district state, crowd, and environment layers
  clear: { bus: 'ambience', event: 'weather_state', loop: true },
  overcast: { bus: 'ambience', event: 'weather_state', loop: true },
  dusk: { bus: 'ambience', event: 'weather_state', loop: true },
  blackout: { bus: 'ambience', event: 'weather_state', loop: true },
  ward: { bus: 'ambience', event: 'weather_state', loop: true },
  winter: { bus: 'ambience', event: 'weather_state', loop: true },
  market_people: { bus: 'ambience', event: 'crowd_bed', loop: true },
  winter_people: { bus: 'ambience', event: 'crowd_bed', loop: true },
  assembly: { bus: 'ambience', event: 'crowd_bed', loop: true },
  celebrate: { bus: 'ambience', event: 'crowd_event', loop: false },
  forest_minute: { bus: 'ambience', event: 's20_recording', loop: false },
  bird_mark: { bus: 'ambience', event: 's20_evidence', loop: false },
  false_horn: { bus: 'action', event: 'm35_horn_false', loop: false },
  rain_tin: { bus: 'ambience', event: 'weather_rain', loop: true },
  gutter_run: { bus: 'ambience', event: 'weather_rain', loop: false },
  whitewater: { bus: 'ambience', event: 'water_bed', loop: true },
  pool: { bus: 'ambience', event: 'water_bed', loop: true },
  deep: { bus: 'ambience', event: 'water_bed', loop: true },

  // Common infected tells
  walker: { bus: 'action', event: 'infected_tell', loop: false },
  runner: { bus: 'action', event: 'infected_tell', loop: false },
  breaker: { bus: 'action', event: 'infected_tell', loop: false },
  brute: { bus: 'action', event: 'infected_tell', loop: false },
  wader: { bus: 'action', event: 'infected_tell', loop: false },
  listener: { bus: 'action', event: 'infected_tell', loop: false },
  sleeper: { bus: 'action', event: 'infected_tell', loop: false },
  clinger: { bus: 'action', event: 'infected_tell', loop: false },
  bell_carrier: { bus: 'action', event: 'infected_tell', loop: false },
  strap_cut: { bus: 'action', event: 'bell_carrier_sever', loop: false },
  shadow: { bus: 'action', event: 'infected_tell', loop: false },

  // Lev physical tells
  shove: { bus: 'action', event: 'melee_shove', loop: false },
  brace: { bus: 'action', event: 'cover_brace', loop: false },
  pa_inhale: { bus: 'action', event: 'm39_cut_inhale', loop: false },

  // Gear, cloth, and traversal
  sleeve: { bus: 'action', event: 'gear_foley', loop: false },
  shell: { bus: 'action', event: 'gear_foley', loop: false },
  quilt: { bus: 'action', event: 'gear_foley', loop: false },
  glove: { bus: 'action', event: 'gear_foley', loop: false },
  quiet: { bus: 'action', event: 'stealth_move', loop: false },
  wading: { bus: 'action', event: 'water_move', loop: false },
  ladder: { bus: 'action', event: 'traversal', loop: false },
  vault: { bus: 'action', event: 'traversal', loop: false },
  swim: { bus: 'action', event: 'water_move', loop: false },
  tread: { bus: 'ambience', event: 'water_move', loop: true },
  submerge: { bus: 'action', event: 'water_move', loop: false },
  rope: { bus: 'action', event: 'traversal', loop: false },
  oar: { bus: 'action', event: 'skiff_travel', loop: false },
  pontoon: { bus: 'action', event: 'pontoon_crossing', loop: false },
  skiff: { bus: 'ambience', event: 'skiff_travel', loop: true },

  // Use and contact
  sling: { bus: 'action', event: 'weapon_handling', loop: false },
  draw: { bus: 'action', event: 'weapon_handling', loop: false },
  lower: { bus: 'action', event: 'weapon_handling', loop: false },
  optic: { bus: 'action', event: 'weapon_handling', loop: false },
  brace_contact: { bus: 'action', event: 'cover_brace', loop: false },
  pry: { bus: 'action', event: 'tool_use', loop: false },
  hatchet: { bus: 'action', event: 'tool_use', loop: false },
  hook: { bus: 'action', event: 'tool_use', loop: false },
  swing: { bus: 'action', event: 'melee_swing', loop: false },
  hit_cloth: { bus: 'action', event: 'impact', loop: false },
  hit_plate: { bus: 'action', event: 'impact', loop: false },
  hit_wall: { bus: 'action', event: 'impact', loop: false },
  hit_glass: { bus: 'action', event: 'impact', loop: false },
  kit: { bus: 'action', event: 'consumable', loop: false },
  wrap: { bus: 'action', event: 'consumable', loop: false },
  plate: { bus: 'action', event: 'consumable', loop: false },
  antiseptic: { bus: 'action', event: 'consumable', loop: false },
  food: { bus: 'action', event: 'consumable', loop: false },
  drink: { bus: 'action', event: 'consumable', loop: false },
  heat: { bus: 'action', event: 'consumable', loop: false },
  coffee: { bus: 'action', event: 'consumable', loop: false },
  boost: { bus: 'action', event: 'consumable', loop: false },
  filter: { bus: 'action', event: 'consumable', loop: false },
  throw: { bus: 'action', event: 'throwable', loop: false },
  frag: { bus: 'action', event: 'throwable', loop: false },
  smoke: { bus: 'action', event: 'throwable', loop: false },
  stun: { bus: 'action', event: 'throwable', loop: false },
  tin_bounce: { bus: 'action', event: 'distraction', loop: false },
  tin_rattle: { bus: 'action', event: 'distraction', loop: false },
  bottle: { bus: 'action', event: 'distraction', loop: false },
  chalk: { bus: 'action', event: 'marking', loop: false },
  flare_stick: { bus: 'action', event: 'marking', loop: false },
  paint: { bus: 'action', event: 'marking', loop: false },
  trade: { bus: 'ui', event: 'trade', loop: false },
  pickup: { bus: 'action', event: 'pickup', loop: false },
  repair: { bus: 'action', event: 'repair', loop: false },
  shell_drop: { bus: 'action', event: 'weapon_handling', loop: false },

  // Rail, dam, and road
  horn_hold: { bus: 'action', event: 'vehicle_horn', loop: true },
  pin: { bus: 'action', event: 'vehicle_part', loop: false },
  visor: { bus: 'action', event: 'vehicle_part', loop: false },
  glovebox: { bus: 'action', event: 'vehicle_part', loop: false },
  flat: { bus: 'action', event: 'vehicle_part', loop: false },
  wiper: { bus: 'action', event: 'vehicle_part', loop: false },
  hazard: { bus: 'action', event: 'vehicle_part', loop: false },
  lights: { bus: 'action', event: 'vehicle_part', loop: false },
  battery: { bus: 'action', event: 'vehicle_part', loop: false },
  fuel: { bus: 'action', event: 'vehicle_part', loop: false },
  trunk: { bus: 'action', event: 'vehicle_part', loop: false },
  tire: { bus: 'action', event: 'vehicle_part', loop: false },
  push: { bus: 'action', event: 'vehicle_move', loop: false },
  brake: { bus: 'action', event: 'vehicle_move', loop: false },
  reverse: { bus: 'action', event: 'vehicle_move', loop: true },
  road: { bus: 'ambience', event: 'vehicle_surface', loop: true },
  track: { bus: 'ambience', event: 'vehicle_surface', loop: true },
  rut: { bus: 'ambience', event: 'vehicle_surface', loop: true },
  splash: { bus: 'action', event: 'vehicle_surface', loop: false },
  chassis: { bus: 'action', event: 'vehicle_move', loop: false },
  rail_cart: { bus: 'ambience', event: 'rail_machinery', loop: true },
  train_stop: { bus: 'action', event: 'rail_machinery', loop: false },
  couple: { bus: 'action', event: 'rail_machinery', loop: false },
  points: { bus: 'action', event: 'rail_machinery', loop: false },
  brake_hand: { bus: 'action', event: 'rail_machinery', loop: false },
  motor: { bus: 'action', event: 'dam_machinery', loop: false },
  basket: { bus: 'ambience', event: 'cable_machinery', loop: true },
  pump: { bus: 'action', event: 'dam_machinery', loop: false },
  sluice: { bus: 'action', event: 'dam_machinery', loop: false },
  valve: { bus: 'action', event: 'dam_machinery', loop: false },
  lift_cage: { bus: 'ambience', event: 'mine_machinery', loop: true },
  crane: { bus: 'action', event: 'foundry_machinery', loop: false },

  // Buildings and wildlife
  kick: { bus: 'action', event: 'door_action', loop: false },
  key: { bus: 'action', event: 'door_action', loop: false },
  hatch: { bus: 'action', event: 'door_action', loop: false },
  cupboard: { bus: 'action', event: 'prop_action', loop: false },
  drawer: { bus: 'action', event: 'prop_action', loop: false },
  curtain: { bus: 'action', event: 'prop_action', loop: false },
  tap: { bus: 'action', event: 'prop_action', loop: false },
  stove: { bus: 'action', event: 'prop_action', loop: false },
  pane: { bus: 'action', event: 'prop_action', loop: false },
  chair: { bus: 'action', event: 'prop_action', loop: false },
  cart: { bus: 'action', event: 'prop_action', loop: true },
  crate: { bus: 'action', event: 'prop_action', loop: false },
  cot: { bus: 'action', event: 'prop_action', loop: false },
  fuse: { bus: 'action', event: 'prop_action', loop: false },
  lamp: { bus: 'action', event: 'prop_action', loop: false },
  fan: { bus: 'ambience', event: 'prop_action', loop: true },
  steam: { bus: 'action', event: 'prop_action', loop: false },
  feedback: { bus: 'action', event: 'pa_feedback', loop: true },
  phone_one: { bus: 'action', event: 'telephone_ring', loop: false },
  alarm: { bus: 'action', event: 'house_alarm', loop: false },
  dog: { bus: 'action', event: 'wildlife', loop: false },
  crow: { bus: 'action', event: 'wildlife', loop: false },
  eel: { bus: 'action', event: 'wildlife', loop: false },
  trout: { bus: 'action', event: 'wildlife', loop: false },
  whistle: { bus: 'action', event: 'wildlife', loop: false },
  locker_hook: { bus: 'action', event: 'prop_action', loop: false },
  mirrors: { bus: 'action', event: 'prop_action', loop: false },
  trolley: { bus: 'action', event: 'prop_action', loop: false },
  stair: { bus: 'action', event: 'prop_action', loop: false },
  stake: { bus: 'action', event: 'prop_action', loop: false },
  seat: { bus: 'action', event: 'prop_action', loop: false },
  patch: { bus: 'action', event: 'prop_action', loop: false },
  printer: { bus: 'action', event: 'prop_action', loop: false },
  drum: { bus: 'action', event: 'prop_action', loop: false },
  loaf: { bus: 'action', event: 'prop_action', loop: false },
  carousel: { bus: 'action', event: 'prop_action', loop: false },
  tide: { bus: 'action', event: 'water_event', loop: false },
  broken_bell: { bus: 'action', event: 'signal_event', loop: false },
  chalk_board: { bus: 'action', event: 'prop_action', loop: false },
  book: { bus: 'action', event: 'prop_action', loop: false },
  kettle: { bus: 'action', event: 'prop_action', loop: false },
  lamp_hang: { bus: 'action', event: 'prop_action', loop: false },
  clip: { bus: 'action', event: 'prop_action', loop: false },
  plug: { bus: 'action', event: 'prop_action', loop: false },
  semaphore: { bus: 'action', event: 'signal_event', loop: false },
  flag: { bus: 'action', event: 'signal_event', loop: false },
  weight: { bus: 'action', event: 'prop_action', loop: false },
  needle: { bus: 'action', event: 'prop_action', loop: false },

  // Jobs, PA, and interface props
  pa_clear: { bus: 'action', event: 'pa_signal', loop: false },
  pa_cross: { bus: 'action', event: 'pa_signal', loop: false },
  pa_argument: { bus: 'action', event: 'pa_signal', loop: false },
  pa_cool: { bus: 'action', event: 'pa_signal', loop: false },
  cup_short: { bus: 'action', event: 'cup_signal', loop: false },
  cup_long: { bus: 'action', event: 'cup_signal', loop: false },
  elbow: { bus: 'action', event: 'side_prop', loop: false },
  float: { bus: 'action', event: 'side_prop', loop: false },
  jar: { bus: 'action', event: 'side_prop', loop: false },
  net: { bus: 'action', event: 'side_prop', loop: false },
  touch_seal: { bus: 'action', event: 'side_prop', loop: false },
  coil_unwrap: { bus: 'action', event: 'side_prop', loop: false },
  envelope: { bus: 'action', event: 'side_prop', loop: false },
  vent: { bus: 'action', event: 'side_prop', loop: false },
  aid: { bus: 'action', event: 'side_prop', loop: false },
  rub: { bus: 'action', event: 'side_prop', loop: false },
  stick: { bus: 'action', event: 'side_prop', loop: false },
  boot: { bus: 'action', event: 'side_prop', loop: false },
  windbreak: { bus: 'action', event: 'side_prop', loop: false },
  toolbox: { bus: 'action', event: 'side_prop', loop: false },
  luggage: { bus: 'action', event: 'side_prop', loop: false },

  // Dispatch booth (M01)
  booth_air: { bus: 'ambience', event: 'dispatch_booth', loop: true },
  tally: { bus: 'action', event: 'dispatch_booth', loop: false },
  clock: { bus: 'action', event: 'dispatch_booth', loop: false },
  hand: { bus: 'action', event: 'dispatch_booth', loop: false },
  quarry: { bus: 'action', event: 'dispatch_booth', loop: false },
  roof: { bus: 'action', event: 'dispatch_booth', loop: false },
  drop: { bus: 'action', event: 'dispatch_booth', loop: false },
  cuff: { bus: 'action', event: 'dispatch_booth', loop: false },
  jack: { bus: 'action', event: 'dispatch_booth', loop: false },
  handle: { bus: 'action', event: 'dispatch_booth', loop: false },
  phones: { bus: 'action', event: 'dispatch_booth', loop: false },
  lift: { bus: 'action', event: 'dispatch_booth', loop: false },

  // Clinic & M39-M40 direct triggers
  cup_lev: { bus: 'action', event: 'cup_signal', loop: false },
  cup_inez: { bus: 'action', event: 'cup_signal', loop: false },
  ana_pipe: { bus: 'action', event: 'pipe_signal', loop: false },
  camp_arrival: { bus: 'action', event: 'camp_arrival', loop: false },
  s24_air: { bus: 'ambience', event: 's24_blank_air', loop: false },

  // Fragments R01-R09
  r01: { bus: 'action', event: 'fragment_found', loop: false },
  r02: { bus: 'action', event: 'fragment_found', loop: false },
  r03: { bus: 'action', event: 'fragment_found', loop: false },
  r04: { bus: 'action', event: 'fragment_found', loop: false },
  r05: { bus: 'action', event: 'fragment_found', loop: false },
  r06: { bus: 'action', event: 'fragment_found', loop: false },
  r07: { bus: 'action', event: 'fragment_found', loop: false },
  r08: { bus: 'action', event: 'fragment_found', loop: false },
  r09: { bus: 'action', event: 'fragment_found', loop: false },

  // District ambience beds & weather
  amb_civic_steps: { bus: 'ambience', event: 'ambience_crossfade', loop: true },
  amb_west_road_clinic: { bus: 'ambience', event: 'ambience_crossfade', loop: true },
  amb_ration_rail_yard: { bus: 'ambience', event: 'ambience_crossfade', loop: true },
  amb_reed_port_lake: { bus: 'ambience', event: 'ambience_crossfade', loop: true },
  amb_chalk_crown_mine: { bus: 'ambience', event: 'ambience_crossfade', loop: true },
  amb_east_works_crosswire: { bus: 'ambience', event: 'ambience_crossfade', loop: true },
  amb_pine_radio_studio: { bus: 'ambience', event: 'ambience_crossfade', loop: true },
  amb_dam_crest: { bus: 'ambience', event: 'ambience_crossfade', loop: true },
  rain: { bus: 'ambience', event: 'weather_rain', loop: true },
  wind: { bus: 'ambience', event: 'weather_wind', loop: true },
  storm: { bus: 'ambience', event: 'weather_storm', loop: true },

  // Exertion & exposure
  breath_brisk: { bus: 'action', event: 'exertion', loop: false },
  breath_exhausted: { bus: 'action', event: 'exertion', loop: false },
  pain_breath: { bus: 'action', event: 'exertion', loop: false },
  cold: { bus: 'action', event: 'exposure', loop: false },
  cough: { bus: 'action', event: 'exposure', loop: false },
  dive: { bus: 'action', event: 'water_move', loop: false },
  surface: { bus: 'action', event: 'water_move', loop: false },
  climb: { bus: 'action', event: 'traversal', loop: false },

  // Direct field interactions
  pack: { bus: 'action', event: 'interaction', loop: false },
  pad: { bus: 'action', event: 'interaction', loop: false },
  bench: { bus: 'action', event: 'interaction', loop: false },
  horn_short: { bus: 'action', event: 'vehicle_horn', loop: false },
  door_car: { bus: 'action', event: 'vehicle_part', loop: false },
  slam: { bus: 'action', event: 'vehicle_part', loop: false },
  coach: { bus: 'action', event: 'rail_machinery', loop: false },
  dock: { bus: 'action', event: 'cable_machinery', loop: false },
  return_handle: { bus: 'action', event: 'cable_machinery', loop: false },
  hinge: { bus: 'action', event: 'door_action', loop: false },
  chain: { bus: 'action', event: 'door_action', loop: false },
  case: { bus: 'action', event: 'interaction', loop: false },
  board: { bus: 'action', event: 'interaction', loop: false },
  freezer: { bus: 'action', event: 'prop_action', loop: false },
  field_phone: { bus: 'action', event: 'telephone_ring', loop: false },
  radio: { bus: 'action', event: 'radio_signal', loop: false },
  deer: { bus: 'action', event: 'wildlife', loop: false },
  token: { bus: 'action', event: 'interaction', loop: false },
  stamp: { bus: 'action', event: 'interaction', loop: false },
  stripe: { bus: 'action', event: 'boss_tell', loop: false },

  // Boss phase window cues B01-B10
  b01_1: { bus: 'action', event: 'boss_phase', loop: false },
  b01_2: { bus: 'action', event: 'boss_phase', loop: false },
  b01_3: { bus: 'action', event: 'boss_phase', loop: false },
  b02_1: { bus: 'action', event: 'boss_phase', loop: false },
  b02_2: { bus: 'action', event: 'boss_phase', loop: false },
  b02_3: { bus: 'action', event: 'boss_phase', loop: false },
  b03_1: { bus: 'action', event: 'boss_phase', loop: false },
  b03_2: { bus: 'action', event: 'boss_phase', loop: false },
  b03_3: { bus: 'action', event: 'boss_phase', loop: false },
  b04_1: { bus: 'action', event: 'boss_phase', loop: false },
  b04_2: { bus: 'action', event: 'boss_phase', loop: false },
  b04_3: { bus: 'action', event: 'boss_phase', loop: false },
  b05_1: { bus: 'action', event: 'boss_phase', loop: false },
  b05_2: { bus: 'action', event: 'boss_phase', loop: false },
  b05_3: { bus: 'action', event: 'boss_phase', loop: false },
  b06_1: { bus: 'action', event: 'boss_phase', loop: false },
  b06_2: { bus: 'action', event: 'boss_phase', loop: false },
  b06_3: { bus: 'action', event: 'boss_phase', loop: false },
  b07_1: { bus: 'action', event: 'boss_phase', loop: false },
  b07_2: { bus: 'action', event: 'boss_phase', loop: false },
  b07_3: { bus: 'action', event: 'boss_phase', loop: false },
  b08_1: { bus: 'action', event: 'boss_phase', loop: false },
  b08_2: { bus: 'action', event: 'boss_phase', loop: false },
  b08_3: { bus: 'action', event: 'boss_phase', loop: false },
  b09_1: { bus: 'action', event: 'boss_phase', loop: false },
  b09_2: { bus: 'action', event: 'boss_phase', loop: false },
  b09_3: { bus: 'action', event: 'boss_phase', loop: false },
  b10_1: { bus: 'action', event: 'boss_phase', loop: false },
  b10_2: { bus: 'action', event: 'boss_phase', loop: false },
  b10_3: { bus: 'action', event: 'boss_phase', loop: false },

  // Score-style gameplay & resonance signals
  sfx_resonance_knock: { bus: 'action', event: 'resonance_power', loop: false },
  sfx_resonance_hush: { bus: 'action', event: 'resonance_power', loop: false },
  sfx_resonance_recoil: { bus: 'action', event: 'resonance_power', loop: false },
  sfx_discovery_fragment: { bus: 'score', event: 'fragment_found', loop: false },
  sfx_second_bell_double: { bus: 'score', event: 'second_bell_signal', loop: false },
  sfx_refuge_objective_done: { bus: 'score', event: 'refuge_complete', loop: false },
});

export function infectedEffect(archetype, action, variant = 1) {
  if (!INFECTED_TYPES.includes(archetype) || !INFECTED_ACTIONS.includes(action)) return null;
  const idx = ((Math.abs(Math.floor(variant)) % 3) + 1);
  const id = `inf_${archetype}_${action}_${idx}`;
  return effects.has(id) ? id : null;
}

export function weaponEffect(weapon, event) {
  if (!WEAPON_IDS.includes(weapon) || !WEAPON_EVENTS.includes(event)) return null;
  const id = `gear_${weapon}_${event}`;
  return effects.has(id) ? id : null;
}

export function stepEffect(surface, variant = 0) {
  const key = STEP_SURFACES.includes(surface) ? surface : 'asphalt';
  const idx = (Math.abs(Math.floor(variant)) % 5) + 1;
  const id = `step_${key}_${idx}`;
  return effects.has(id) ? id : null;
}

export function vehicleEffect(kind, state) {
  if (!VEHICLE_KINDS.includes(kind) || !VEHICLE_STATES.includes(state)) return null;
  const id = `${kind}_${state}`;
  return effects.has(id) ? id : null;
}

export function uiEffect(action) {
  if (!UI_ACTIONS.includes(action)) return null;
  const id = `ui_${action}`;
  return effects.has(id) ? id : null;
}

export function s11CupEffect(cupIndex) {
  const n = Math.floor(cupIndex);
  if (n < 1 || n > 6) return null;
  const id = `s11_cup_${n}`;
  return effects.has(id) ? id : null;
}

export function b03CaneEffect(surface = 'wood') {
  return surface === 'tile' ? SUPPLEMENTARY_EFFECTS.b03_cane_tile : SUPPLEMENTARY_EFFECTS.b03_cane_wood;
}

export function routeEffect(id) {
  if (NAMED_EFFECT_ROUTES[id]) return { id, ...NAMED_EFFECT_ROUTES[id] };
  if (/^inf_/.test(id) && effects.has(id)) return { id, bus: 'action', event: 'infected_vocal', loop: false };
  if (/^gear_/.test(id) && effects.has(id)) return { id, bus: 'action', event: 'weapon_foley', loop: false };
  if (/^step_/.test(id) && effects.has(id)) return { id, bus: 'action', event: 'footstep', loop: false };
  if (/^(van|pickup)_/.test(id) && effects.has(id)) return { id, bus: 'action', event: 'vehicle_engine', loop: /_(idle|run|pull|coast)$/.test(id) };
  if (/^ui_/.test(id) && effects.has(id)) return { id, bus: 'ui', event: 'ui_feedback', loop: false };
  if (/^s11_cup_[1-6]$/.test(id) && effects.has(id)) return { id, bus: 'action', event: 's11_cup_ring', loop: false };
  if (id === 'cane_tap_wood' || id === 'cane_tap_tile') return { id, bus: 'action', event: 'b03_cane_tap', loop: false };
  return null;
}

export function allRoutedEffectIds() {
  const ids = new Set(Object.keys(NAMED_EFFECT_ROUTES));
  for (const t of INFECTED_TYPES) for (const a of INFECTED_ACTIONS) for (const v of [1, 2, 3]) ids.add(infectedEffect(t, a, v));
  for (const w of WEAPON_IDS) for (const e of WEAPON_EVENTS) ids.add(weaponEffect(w, e));
  for (const s of STEP_SURFACES) for (const v of [0, 1, 2, 3, 4]) ids.add(stepEffect(s, v));
  for (const k of VEHICLE_KINDS) for (const st of VEHICLE_STATES) ids.add(vehicleEffect(k, st));
  for (const u of UI_ACTIONS) ids.add(uiEffect(u));
  for (let i = 1; i <= 6; i++) ids.add(s11CupEffect(i));
  for (const id of Object.values(SUPPLEMENTARY_EFFECTS)) ids.add(id);
  ids.delete(null);
  return [...ids];
}
