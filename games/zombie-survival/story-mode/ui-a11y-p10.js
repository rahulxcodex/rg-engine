/**
 * Phase 10 · Player interface and accessibility helpers (`125`–`136`).
 */

export function applyDeadzone(value, deadzone = 0.15) {
  const dz = Math.max(0, Math.min(0.5, deadzone));
  const abs = Math.abs(value);
  if (abs <= dz) return 0;
  return Math.min(1, (abs - dz) / (1 - dz)) * Math.sign(value);
}

export function relativeLuminance([r, g, b]) {
  const chan = (c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * chan(r) + 0.7152 * chan(g) + 0.0722 * chan(b);
}

export function contrastRatio(fg, bg) {
  const l1 = relativeLuminance(fg);
  const l2 = relativeLuminance(bg);
  return (Math.max(l1, l2) + 0.05) / (Math.min(l1, l2) + 0.05);
}

export function worldToMap(vp, xM, zM) {
  return {
    x: (xM - vp.centerXM) * vp.zoomPxPerM + vp.widthPx * 0.5,
    y: (vp.centerZM - zM) * vp.zoomPxPerM + vp.heightPx * 0.5,
  };
}

export function mapToWorld(vp, sx, sy) {
  return {
    x: (sx - vp.widthPx * 0.5) / vp.zoomPxPerM + vp.centerXM,
    z: vp.centerZM - (sy - vp.heightPx * 0.5) / vp.zoomPxPerM,
  };
}

export function damageQuadrant(playerYawRad, dx, dz) {
  const angle = Math.atan2(dx, dz) - playerYawRad;
  const deg = (Math.atan2(Math.sin(angle), Math.cos(angle)) * 180) / Math.PI;
  if (deg >= -45 && deg <= 45) return 'front';
  if (deg > 45 && deg < 135) return 'right';
  if (deg > -135 && deg < -45) return 'left';
  return 'back';
}

export function fitsWithExpansion(baseChars, maxSlotChars) {
  return Math.ceil(baseChars * 1.3) <= maxSlotChars;
}

export const RELEASE_VIEWPORTS = Object.freeze([
  Object.freeze({ width: 1280, height: 720, scale: 100 }),
  Object.freeze({ width: 1280, height: 720, scale: 150 }),
  Object.freeze({ width: 1920, height: 1080, scale: 100 }),
  Object.freeze({ width: 1920, height: 1080, scale: 150 }),
  Object.freeze({ width: 2560, height: 1080, scale: 100 }),
  Object.freeze({ width: 2560, height: 1080, scale: 150 }),
]);
