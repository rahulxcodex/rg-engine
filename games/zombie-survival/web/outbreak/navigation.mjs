import { floor } from "./route.mjs";
// One-metre flow field shared by the entire horde. Direct steering takes
// over where the player's position is visible from the agent.
export const LIMIT = 80;
const width = LIMIT * 2 + 1;
const index = (x, z) => Math.round(x) + LIMIT + (Math.round(z) + LIMIT) * width;
const offsets = [1, -1, width, -width];
export class Navigation {
  obstacles = [];
  grid = Array.from({ length: width * width }, () => []);
  cost = new Int32Array(width * width);
  queue = new Int32Array(width * width);
  add(x, z, w, d, top, bottom = 0, surface = "concrete") {
    const rect = {
      x0: x - w / 2,
      x1: x + w / 2,
      z0: z - d / 2,
      z1: z + d / 2,
      top,
      bottom,
      surface,
    };
    this.obstacles.push(rect);
    for (
      let i = Math.max(-LIMIT, Math.floor(rect.x0 - 1));
      i <= Math.min(LIMIT, rect.x1 + 1);
      i++
    ) {
      for (
        let k = Math.max(-LIMIT, Math.floor(rect.z0 - 1));
        k <= Math.min(LIMIT, rect.z1 + 1);
        k++
      )
        this.grid[index(i, k)].push(rect);
    }
  }
  free(x, z, r = 0.36, y = 0) {
    if (Math.abs(x) > LIMIT - r || Math.abs(z) > LIMIT - r) return false;
    return !this.grid[index(x, z)].some(
      (b) =>
        y < b.top &&
        y + 1.76 > b.bottom &&
        x > b.x0 - r &&
        x < b.x1 + r &&
        z > b.z0 - r &&
        z < b.z1 + r,
    );
  }
  move(p, dx, dz) {
    if (this.free(p.x + dx, p.z)) p.x += dx;
    if (this.free(p.x, p.z + dz)) p.z += dz;
  }
  bake() {
    this.base = Int32Array.from(this.grid, (_, i) =>
      this.free((i % width) - LIMIT, Math.floor(i / width) - LIMIT, 0.43)
        ? -1
        : -2,
    );
  }
  update(p) {
    let root = index(p.x, p.z);
    if (this.base[root] === -2) {
      const neighbor = offsets.find((d) => this.base[root + d] === -1);
      if (neighbor) root += neighbor;
    }
    if (this.root === root) return;
    this.root = root;
    this.cost.set(this.base);
    this.cost[root] = 0;
    this.queue[0] = root;
    let end = 1;
    for (let start = 0; start < end; start++) {
      const here = this.queue[start];
      for (const d of offsets) {
        const i = here + d;
        if (this.cost[i] === -1) {
          this.cost[i] = this.cost[here] + 1;
          this.queue[end++] = i;
        }
      }
    }
  }
  reachable(x, z) {
    return this.free(x, z, 0.5) && this.cost[index(x, z)] >= 0;
  }
  steer(p, target) {
    const id = index(p.x, p.z);
    let best = id;
    for (const d of offsets) {
      const i = id + d;
      if (
        this.cost[i] >= 0 &&
        (this.cost[best] < 0 || this.cost[i] < this.cost[best])
      )
        best = i;
    }
    if (best === id) return target;
    return { x: (best % width) - LIMIT, z: Math.floor(best / width) - LIMIT };
  }
  // Distance along a unit direction to the first solid surface.
  contact(p, v, max, radius = 0) {
    const hit = {};
    let t = this.trace(p, v, max, radius, hit);
    if (v.y < 0 && p.y >= radius) {
      const ground = (radius - p.y) / v.y;
      if (ground < t) {
        t = ground;
        hit.normal = { x: 0, y: 1, z: 0 };
        hit.surface = floor({ x: p.x + t * v.x, z: p.z + t * v.z });
      }
    }
    if (t >= max) return null;
    return {
      ...hit,
      t,
      point: { x: p.x + t * v.x, y: p.y + t * v.y, z: p.z + t * v.z },
    };
  }
  trace(p, v, max, radius = 0, hit = null) {
    const invX = 1 / (v.x || 1e-10),
      invY = 1 / (v.y || 1e-10),
      invZ = 1 / (v.z || 1e-10);
    for (const b of this.obstacles) {
      const x0 = (b.x0 - radius - p.x) * invX,
        x1 = (b.x1 + radius - p.x) * invX,
        z0 = (b.z0 - radius - p.z) * invZ,
        z1 = (b.z1 + radius - p.z) * invZ;
      const near = Math.max(0, Math.min(x0, x1), Math.min(z0, z1));
      if (near >= max || near > Math.min(Math.max(x0, x1), Math.max(z0, z1)))
        continue;
      const y0 = (b.bottom - radius - p.y) * invY,
        y1 = (b.top + radius - p.y) * invY;
      const entry = Math.max(near, Math.min(y0, y1));
      if (
        entry <= Math.min(Math.max(y0, y1), Math.max(x0, x1), Math.max(z0, z1))
      ) {
        if (entry < max && hit) {
          hit.surface = b.surface;
          const axis =
            entry === Math.min(x0, x1)
              ? "x"
              : entry === Math.min(z0, z1)
                ? "z"
                : "y";
          hit.normal = { x: 0, y: 0, z: 0 };
          hit.normal[axis] = -Math.sign(v[axis]);
        }
        max = Math.min(max, entry);
      }
    }
    return max;
  }
  clear(a, b, radius = 0) {
    const dx = b.x - a.x,
      dz = b.z - a.z;
    return (
      this.trace(
        { x: a.x, y: 1, z: a.z },
        { x: dx, y: 0, z: dz },
        1,
        radius,
      ) === 1
    );
  }
}
