# 03 · Audio and acoustic events

[Systems index](README.md) · [Animation](05-animation.md) · [Perception](08-ai.md) · [Algorithms and checks](../logic/03-audio.md)

A simulation sound event describes what happened. An audio voice is one playing instance of a recording. One footstep may produce a close footfall, a quiet equipment layer and a reverb tail. A server can model how far that step travels without opening an audio device.

## From an event to speakers

1. **Authorize the cue.** Resolve its audience, world position or permitted region, tick, object generation and event ID. A hidden objective cannot leak through its idle sound, captions or a lingering reflection. Use a local predicted ID for responsive actions and match it to confirmation.
2. **Choose a variation.** Select a bank by action, surface, gait and intensity. Rotate samples to avoid immediate repetition. Dialogue chooses the requested language or its fallback and supplies a subtitle key. Random audio variation never changes gameplay randomness.
3. **Place the listener.** Follow the active camera with stable orientation. Transform the source into listener space, then apply a distance curve, direction, obstruction filtering and optional headphone spatialization. Keep interface cues and the musical score in listener space.
4. **Model rooms.** A closed door reduces high frequencies and direct volume. An open portal increases transmission. Blend room reverb as the listener crosses a boundary. Use delayed reflections for distinct echoes and a diffuse tail for reverberation. Smooth changes to avoid clicks.
5. **Allocate voices.** Reserve capacity for nearby hazards and dialogue. Rank other sources by audibility, priority and age. Fade low-priority voices when capacity is exhausted. Keep logical playback time for virtualized loops so they resume at the right point.
6. **Mix and deliver.** Route speech, effects, ambience, music and interface sounds through separate volume controls. Lower music during important speech, restore it gradually and limit peaks. Feed native output through CPAL or schedule browser playback using Web Audio.

## Timing and failure policy

| Situation | Response |
|---|---|
| Walking on concrete reaches a metal ramp | At each stride threshold sample the supporting surface. Emit one step for the crossing. Match the foot pose to it. |
| A predicted action is accepted or rejected | Confirmation consumes the existing ID. On rejection stop any sustained loop and suppress follow-up cues. Short sounds already heard cannot be undone. |
| A story line is skipped | Stop its voice and subtitle, release music attenuation and cancel pending markers. The story graph owns the next line. |
| Browser autoplay is blocked | Show a sound activation control. After a gesture start current loops and current speech as appropriate. Discard expired one-shot cues. |
| Android loses focus or the output device changes | Fade or pause locally, rebuild the output stream if necessary and resume at current session time. A multiplayer match continues. |

Keep short effects decoded. Read music, long dialogue and ambience into buffered streams on background jobs. The output callback consumes ready samples without waiting for files, locks or a network response. Underflow yields a short silence and a diagnostic counter. Do not block simulation.

**AI hearing.** Derive a separate stimulus from source loudness, door state, range and permitted facts. The player's volume setting, mute state, device capabilities and audio voice budget cannot change what a guard hears.

## Acceptance checks

Walk behind a listener and through a doorway, comparing stereo direction and filtering. Interrupt a conversation with a checkpoint reload and confirm a single active subtitle and voice. Run a busy eight-player sequence with audio muted and enabled. Bot reactions and match outcomes should agree. Record output latency, underruns, dropped voices and the peak memory of decoded banks.
