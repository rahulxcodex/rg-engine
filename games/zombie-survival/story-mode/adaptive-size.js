import { MobileResolution } from '../web/resolution.mjs';

// Keep the 2:1 camera and preset ceiling. Ignore intentionally throttled idle draws.
export function adaptiveSize(width, resize) {
  const resolution = new MobileResolution();
  return (frameMs) => {
    const old = resolution.level;
    resolution.observe(frameMs, true);
    if (old === resolution.level) return;
    const height = Math.round(width * [1, 5/6, 2/3, 8/15][resolution.level] / 2);
    resize(height * 2, height);
  };
}
