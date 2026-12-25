# 03 · Sound, hearing and captions

[Logic index](README.md) · [System brief](../systems/03-audio.md) · [Movement](02-physics.md) · [AI](08-ai.md)

**Owners** — simulation owns acoustic events and what each listener may know. Presentation owns samples, streams, voices and the mix. A server runs the first two blocks with no audio device.

## 03.1 Emit an occurrence

Accumulate grounded travel relative to support. Store phase as a fraction of one step so a gait change preserves progress. Divide each accepted segment length by the current gait's positive step length. For every whole crossing interpolate along that segment, sample its support material, alternate the foot, emit one indexed occurrence and keep the remainder. On equal endpoints use the arriving segment's material. Reset on teleport or respawn. A change from airborne to grounded emits a separate landing above the impact threshold. Foot animation follows this clock.

**Example.** With 0.90 of a 1 m step accumulated, the next 6 cm on stone and 7 cm on metal cross 4 cm into metal. Emit one metal step and retain 0.03. A frame stall changes when the listener receives it, never the count.

| Source | When to emit | Permitted layers |
|---|---|---|
| Foot or landing | Distance crossing or true contact | Surface, gait, weight and optional equipment |
| Shot or reload | Each accepted shot or mechanical milestone | Near transient and mechanism, distance-blended report, room tail |
| Punch or knife | Swing start and separately confirmed impact | Swish on miss, material response only for an allowed contact |
| Throwable or ability | Release, material bounce, fuse warning, onset, expiry or interrupt | Prioritize hazards. Cancel loops by action and generation. |
| Speech and ambience | Current line or room activation | Language fallback, subtitle, music ducking and bounded room loops |

## 03.2 Compute hearing

First filter source, audience and allowed precision by [disclosure](17-watchdog.md). A region-only event must not carry an exact transform, pan or distance that recovers one. Use the permitted region or a nondirectional cue. Revocation clears pending layers, captions and localized tails.

For an exact stimulus, start from authored loudness at a reference radius. Subtract 20 times the base-ten logarithm of the distance ratio beyond that radius. Cap at the authored range. Trace the direct path and apply material losses. For rooms, use Dijkstra over portals with nonnegative transmission losses and distance costs. Bound visited rooms and prefer the least-loss legal path. Door motion interpolates transmission. Cache by room pair and portal revision. If the budget expires, use a conservative blocked path.

Subtract ambient masking and compare to the agent's threshold. Quantize the observation to the authorized region, class and tick with uncertainty increasing as the margin shrinks. No audio voice, device route, player volume or cosmetic variation participates. With a source at 70 dB at 1 m, 10 m of free travel leaves 50 dB before masking. A door costing 15 dB brings it below a 40 dB threshold.

## 03.3 Play and mix

1. Match predicted and confirmed cues by action, occurrence and layer. On rejection fade sustained predictions and cancel later layers. Never synthesize a hit confirmation locally. Choose a bank by surface, intensity and locale, shuffle using a cosmetic stream, and avoid the last sample across bag boundaries when possible.
2. Transform the source into the active listener basis. Map horizontal direction to equal-power stereo gains or an optional headphone spatializer. Smooth gain and low-pass cutoff as doors move. Blend reverb sends across room boundaries. Use short delayed taps for echoes and a bounded diffuse tail.
3. Reserve voices for hazards and speech. Rank remaining voices by class, predicted audible gain, recency and stable ID. Fade the lowest eligible voice on replacement. Virtualize loops by retaining sample position. Drop expired one-shots. Caption eligibility follows the same authorized audible event even if the user mutes output.
4. Convert event time relative to an anchored tick and sample cursor into a sample offset. At 48 kHz a 60 Hz tick spans 800 frames. Carry fractional samples at other rates. Seek late streams to current time. Mix world, local, speech, communication, ambience, music and UI separately, duck music during speech, ramp gains and limit peaks.
5. Feed ready buffers through a single-producer, single-consumer ring to CPAL or schedule buffered output in Web Audio. Workers stream long banks. Never block, allocate or read files in the output callback. Fill underruns with silence and count them.

## 03.4 Recover the listener

On browser unlock or Android route change rebuild the time anchor, restart current loops and seek active speech where possible. Keep the current subtitle if speech is unavailable. Discard obsolete one-shots. A skip releases the line's ducking token, subtitle and future markers. A checkpoint restore creates a new playback generation.

**Check** — replay one predicted shot twice and confirm it once. Expect one local transient. Fill the mix with distant bursts and retain the fuse warning. Repeat muted and headless. The same guard must investigate on the same simulation tick.
