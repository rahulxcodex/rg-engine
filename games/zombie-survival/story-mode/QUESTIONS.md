# Second Bell — Open Questions & Source Ambiguities

Record any conflict or ambiguity between `Second-Bell-Campaign.md`, `Second-Bell-Equipment-Atlas.md`, the CSVs (`Critical-path.csv`, `Side-stories.csv`), and existing code here. Pick the smallest reversible option until resolved.

## Q1 · `Second-Bell-Equipment-Atlas.md` not present in repository
- **Observed:** Neither `games/zombie-survival/story-mode/plan/Second-Bell-Equipment-Atlas.md` nor an uploaded copy exists in this checkout.
- **Smallest reversible choice:** Treat existing Rust atlas code on `main` (`weapons.rs`, `gear.rs`, `atlas.rs`, `valley/`, `systems/`) and its passing tests as the verified baseline without rewriting it. Re-audit once the markdown file is added.

## Q2 · `Second-Bell-Campaign.md` not committed under `story-mode/plan/`
- **Observed:** `games/zombie-survival/story-mode/plan/` does not contain `Second-Bell-Campaign.md`; it was provided only as an uploaded attachment during the foundation session.
- **Smallest reversible choice:** Foundation code implements all interfaces and registries matching the attached `Second-Bell-Campaign.md` without committing an extra copy into `plan/`. Recommend committing `Second-Bell-Campaign.md` to `games/zombie-survival/story-mode/plan/` so all phase agents share the exact same in-repo file.

## Q3 · `valley/atlas.rs:179` coordinate `north: 3.14` triggers `clippy::approx_constant`
- **Observed:** Landmark `E2` (`BLDG_E2_Survey_rim`) has coordinate `north: 3.14`, which Clippy flags as an approximate value of `f64::consts::PI`.
- **Smallest reversible choice:** Rewrite the literal as `314.0 / 100.0` so the coordinate value is unchanged and no `#[allow(clippy::approx_constant)]` attribute is introduced.

## Q4 · `tests/phase2_phase3.rs` spans both A2 (valley) and A3 (systems)
- **Observed:** Existing `tests/phase2_phase3.rs` contains both `p2_*` (valley/A2) and `p3_*` (systems/A3) tests from a prior merge.
- **Smallest reversible choice:** Keep all existing tests untouched and document ownership in `AGENT-RULES.md` (`tests/valley_integration.rs` + `p2_*` for A2; `p3_*` for A3). Split into separate files only if requested by A2/A3 owners.

## Q5 · `PA, Lev` speaker label parsing
- **Observed:** `Second-Bell-Campaign.md` formats PA lines as `PA, Lev`, telephone lines as `Inez, telephone`, radio lines as `Nara, radio`, and acting notes as `Lev, shadowing, low`.
- **Smallest reversible choice:** `dialogue::parse_speaker_label` extracts `DeliveryChannel::Pa` + speaker `"Lev"` for `"PA, Lev"`, `Radio`/`Telephone` for trailing channel tags, and places remaining comma-separated tokens into `acting_note` (excluded from subtitles).

## Q6 · Story audio timing and unscripted material

- Both source plans referenced in Q1 and Q2 are now present. The uploaded campaign and equipment atlas matched the versions at b6458ef.
- The supplied MP3 reels lack the three-second separators in the original Gemini brief. Use the [editorial cut sheet](assets/audio/README.md) for the supplied boundaries and provisional 15–20 split. Keep them out of automatic playback until reviewed.
- The [recording plan](plan/audio/README.md) reserves unwritten lines for later script approval. Treat follower casting, pronunciation outside Ivo’s correction and any unnamed speaker assignments as proposals. Reuse the original PA take at M01D, M35D and M39A.
