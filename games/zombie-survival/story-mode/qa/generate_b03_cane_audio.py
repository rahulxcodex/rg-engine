#!/usr/bin/env python3
"""Generate B03 The Usher's matching cane tap recordings on wood vs tile.

Inventory requirement (B03):
  "Record the same cane tap against wood and tile."

Uses the exact same brass-ferrule cane transient exciter convolved with two
distinct physical surface resonators:
  - cane_tap_wood.ogg: hollow timber stage floorboard (lower fundamental ~165 Hz,
    warm damped harmonic resonances, shorter brittle bounce, soft floor decay)
  - cane_tap_tile.ogg: glazed ceramic foyer tile over concrete (crisp high-Q
    click ~1.4-4.2 kHz, sharper ring, slight stone room reflection)

Encoded to 48 kHz mono Ogg Vorbis matching second-bell audio staging spec.
"""
from __future__ import annotations

import subprocess
import tempfile
import wave
from pathlib import Path
import numpy as np

SR = 48000
DUR = 0.65
STAGING = Path(__file__).resolve().parents[1] / "assets" / "audio" / "second-bell" / "staging"


def cane_exciter(n: int, rng: np.random.Generator) -> np.ndarray:
    """Shared brass-ferrule cane strike impulse (exact same cane for both surfaces)."""
    t = np.arange(n, dtype=np.float64) / SR
    click = np.exp(-t / 0.0009) * np.sin(2.0 * np.pi * 2150.0 * t)
    shaft = 0.38 * np.exp(-t / 0.0045) * np.sin(2.0 * np.pi * 680.0 * t)
    grit = 0.25 * np.exp(-t / 0.0016) * rng.standard_normal(n)
    return click + shaft + grit


def res_bank(t: np.ndarray, modes: list[tuple[float, float, float]]) -> np.ndarray:
    out = np.zeros_like(t)
    for freq, decay_s, amp in modes:
        out += amp * np.exp(-t / decay_s) * np.sin(2.0 * np.pi * freq * t)
    return out


def render_surface(surface: str, seed: int = 303) -> tuple[np.ndarray, float]:
    n = int(SR * DUR)
    t = np.arange(n, dtype=np.float64) / SR
    rng = np.random.default_rng(seed)  # identical cane transient seed!
    ex = cane_exciter(n, rng)

    if surface == "wood":
        # Hollow auditorium stage boards: warm low-mid cavity modes + damped slap
        modes = [
            (158.0, 0.048, 1.00),
            (242.0, 0.036, 0.72),
            (395.0, 0.025, 0.48),
            (612.0, 0.017, 0.28),
            (940.0, 0.010, 0.14),
            (1480.0, 0.006, 0.07),
        ]
        ir = res_bank(t, modes)
        # Subtle double-tap wood board settle at 28 ms
        delay = int(0.028 * SR)
        ir[delay:] += 0.16 * res_bank(t[:-delay], modes)
    elif surface == "tile":
        # Hard ceramic foyer tile over slab: sharp bright high-Q modes + stone slap
        modes = [
            (720.0, 0.014, 0.35),
            (1420.0, 0.020, 0.85),
            (2380.0, 0.016, 1.00),
            (3410.0, 0.012, 0.78),
            (4620.0, 0.009, 0.52),
            (6150.0, 0.006, 0.28),
        ]
        ir = res_bank(t, modes)
        # Crisp micro-rebound of metal tip on glazed tile at 46 ms
        delay = int(0.046 * SR)
        ir[delay:] += 0.24 * res_bank(t[:-delay], modes)
        # Short stone-hall early reflection at 95 ms
        r1 = int(0.095 * SR)
        ir[r1:] += 0.11 * res_bank(t[:-r1], modes[:4])
    else:
        raise ValueError(surface)

    #FFT convolution (truncated to DUR)
    win = np.fft.rfft(ex, n * 2) * np.fft.rfft(ir, n * 2)
    y = np.fft.irfft(win, n * 2)[:n]
    # Add shared direct cane ferrule tick (same cane on both surfaces)
    y = 0.78 * y + (0.28 if surface == "tile" else 0.14) * ex
    # Fade tail gently
    fade = int(0.03 * SR)
    y[-fade:] *= np.linspace(1.0, 0.0, fade)
    # Peak normalize to -1.5 dBFS
    y = y / (np.max(np.abs(y)) + 1e-12) * 0.84
    spec = np.abs(np.fft.rfft(y))
    freqs = np.fft.rfftfreq(len(y), 1.0 / SR)
    centroid = float(np.sum(freqs * spec) / (np.sum(spec) + 1e-12))
    return y, centroid


def write_ogg(samples: np.ndarray, out_path: Path):
    pcm = np.clip(samples * 32767.0, -32768, 32767).astype("<i2")
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=True) as tmp:
        with wave.open(tmp.name, "wb") as wf:
            wf.setnchannels(1)
            wf.setsampwidth(2)
            wf.setframerate(SR)
            wf.writeframes(pcm.tobytes())
        subprocess.run(
            ["ffmpeg", "-y", "-loglevel", "error", "-i", tmp.name, "-ar", str(SR), "-ac", "1", "-c:a", "libvorbis", "-q:a", "5", str(out_path)],
            check=True,
        )


def main():
    STAGING.mkdir(parents=True, exist_ok=True)
    for surface in ("wood", "tile"):
        y, centroid = render_surface(surface)
        out = STAGING / f"cane_tap_{surface}.ogg"
        write_ogg(y, out)
        print(f"Wrote {out.relative_to(Path(__file__).resolve().parents[4])} | {out.stat().st_size} bytes | centroid={centroid:.1f} Hz")


if __name__ == "__main__":
    main()
