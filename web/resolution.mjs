// A successful submission is a better load signal than requestAnimationFrame:
// the surface skips draws while a previous frame is in flight.
export class MobileResolution {
    constructor() {
        this.level = 0;
        this.reset();
    }

    reset() {
        this.elapsed = 0;
        this.frames = 0;
        this.fastWindows = 0;
    }

    observe(delta, submitted) {
        if (!(delta > 0 && delta <= 250)) {
            this.reset();
            return;
        }
        this.elapsed += delta;
        this.frames += Number(submitted);
        if (this.elapsed < 1500) return;
        const rate = this.frames * 1000 / this.elapsed;
        this.fastWindows = rate >= 52 ? this.fastWindows + 1 : 0;
        if (rate < 29) this.level = Math.min(3, this.level + 1);
        if (this.fastWindows >= 3) {
            this.level = Math.max(0, this.level - 1);
            this.fastWindows = 0;
        }
        this.elapsed = 0;
        this.frames = 0;
    }

    scale(width, height, dpr) {
        const pixels = [921600, 640000, 409600, 262144][this.level];
        return Math.min(dpr, 1.75, Math.sqrt(pixels / Math.max(1, width * height)));
    }
}
