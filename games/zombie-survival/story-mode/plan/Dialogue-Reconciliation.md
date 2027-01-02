# Second Bell dialogue reconciliation

Tested on Linux x86-64 with the campaign changes in `b25200d`, based on `b49313c`. The generated [inventory](Second-Bell-Field-Inventory.md#dialogue-reconciliation) and [audio audit](../data/p1_audio_reconciliation.json) retain the per-take accounting. The recording archive and approval fields are unchanged.

| Voice selection | Unique IDs |
|---|---:|
| Static route, dispatch, board and inline matches | 546 |
| Additional matches from conditional queue tests | 159 |
| Other follower identities outside Inez’s escort | 126 |
| Saye contact variants without a side job | 2 |
| Property and restitution responses without a field event | 5 |
| Total | 838 |

The last three groups are held. Playing them on unrelated actions would assign the wrong character or imply a decision the player never made. The 14 unmatched labelled turns are silent field confirmations. No new recording was needed for these turns. The supplementary district subtitle scripts remain caption-only.

## Changes to playback

- Restored missing script turns and speaker attribution. Unscripted alternate dialogue now uses the shared scripted exchange when the same conversation occurs on both routes. The cut telephone line and cancelled muster use silent feedback.
- Select offers, defer and return lines, chosen closes, late deliveries, board answers, Choir interruptions and departure dialogue at their own triggers. Bo thanks late helpers once after reading distinct names.
- Use the Rust errand checklist to resume the List, Swap and cable actions. Start the closing memorial after pending speech finishes. Advance ledger and cup lines on the ending clock and discard skipped dialogue.
- Keep the take ID, event, speaker, branch and cursor with each voiced caption. Legacy captions without IDs still resolve by speaker and words. The QA log records changes in playback state and distinguishes muted, interrupted and silent turns.

## Reproduction and evidence

Run from Story Mode after installing dependencies and preparing the debug WASM and campaign assets.

| Check | Observation |
|---|---|
| `cargo test --locked -p second-bell` | 236 passed with the required LFS models |
| `npm test` | 134 passed, including the 256 choice combinations for selected departure and memorial lines |
| `node qa/campaign-coverage.mjs` | 160 beats, 24 jobs, 705 matched voices and 133 holds. Preserves unchanged checked items |
| `python3 qa/audit_p1_audio.py` and `node qa/p1-audio-verify.mjs` | 1,461 takes accounted for. All 42 speaker samples within the proposed loudness and true-peak limits. M22 full and edited reels differ by 6.000 seconds |
| `DIALOGUE_EVIDENCE=qa/dialogue-playback.json python3 qa/dialogue-browser.py` | Chromium 156 decoded 838 voices and 616 effects. The [private M30 fixture](../qa/dialogue-playback.json) records the queue before entry, resume at tick 12, and mute |
| `qa/phase1-field.mjs`, `qa/rail-port.mjs`, `qa/phase4-5-field.mjs`, `qa/phase6-7-field.mjs`, `qa/phase8-9-field.mjs`, `qa/phase10-field.mjs` | All six Node field suites passed. The List test restores the WASM save after each of six errand steps |

These are scripted fixtures. The browser sample exercises the audio device and queue separately from the field renderer. The test counts do not establish live reachability for every line, subjective mix quality, individual playback of every effect variant, or offline Electron playback. No continuous field capture, frame-time benchmark or new installer is included.
