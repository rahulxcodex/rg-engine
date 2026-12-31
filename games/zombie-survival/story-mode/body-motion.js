const clamp = (x) => Math.min(1, Math.max(0, x));
function ease(t) {
  const x = clamp(t);
  return x * x * (3 - 2 * x);
}
function pulse(age, peak, end) {
  return ease(age / peak) - ease((age - peak) / (end - peak));
}

// Simulation ticks, independent of skipped frames, pause and graphics preset.
export function bodyMotion(local, tick) {
  const air = local?.air;
  const lift = clamp((air?.vyMps ?? 0) / 5.4);
  const drop = clamp(-(air?.vyMps ?? 0) / 7);
  const land = tick - (local?.landTick ?? -100);
  const weight = clamp((local?.impact ?? 0) / 6);
  const dip = weight * (pulse(land, 5, 16) - 0.18 * pulse(land - 10, 7, 16));
  const climb = local?.climb ?? 0;
  const reach = pulse(tick - (local?.reachTick ?? -100), 8, 25);
  const use = pulse(tick - (local?.useTick ?? -100), 17, 58);
  const crash = pulse(tick - (local?.crashTick ?? -100), 3, 24) * (local?.shock ?? 0);
  const tumble = pulse(tick - (local?.exitTick ?? -100), 9, 41);
  return {
    y: -0.095 * dip - 0.12 * crash - 0.34 * tumble,
    pitch: -0.043 * dip - 0.075 * crash - 0.14 * tumble,
    roll: 0.018 * climb + 0.11 * tumble + 0.034 * crash,
    lower:
      0.065 * lift +
      0.045 * drop +
      0.075 * dip +
      0.035 * Math.abs(climb) +
      0.12 * reach +
      0.24 * use +
      0.19 * tumble,
    tilt: 0.17 * lift - 0.16 * drop + 0.13 * dip + 0.14 * climb + 0.34 * reach + 0.5 * use + 0.42 * tumble,
    reach,
    use,
  };
}

// Fleet top speeds range from 42 to 50 km/h. Light bumps must never eject the driver.
export function crashResponse(speed, limit, before, after) {
  const blast = before < 100 && after >= 100;
  return { blast, eject: blast || speed >= 0.85 * limit, shock: clamp(speed / limit) };
}
