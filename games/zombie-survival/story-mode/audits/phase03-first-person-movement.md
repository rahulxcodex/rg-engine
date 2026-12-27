# Phase 03 — First-Person Movement Audit & Delivery Report

- **Plan:** `Second-Bell-AAA-9-Quality-Plan.md` · Phase 03 (`031`–`042`)
- **Branch:** `feat/phase03-first-person-movement` (branched from `main` at `90ba651`)
- **Scope:** Deterministic 60 Hz locomotion normalization (`031`), layered camera offsets with bob reduction (`032`), offhand grip socket constraint (`033`), full-body visibility masks (`034`), tick-integrated jumping (`035`), crouch/crawl clearance checks (`036`), vaulting probes (`037`), climbing anchors (`038`), burden-scaled stamina (`039`), foot placement (`040`), single-commit object use (`041`), and wound/injury feedback (`042`).
- **Isolation:** Implemented cleanly in `src/systems/movement_p03.rs`, `movement-p03.js`, `tests/movement_p03.rs`, and `qa/phase03_verify.mjs` without altering Phase 01 lighting or Phase 02 terrain/settlements systems.

## 1. Files Added / Changed

- **Added** [`src/systems/movement_p03.rs`](../src/systems/movement_p03.rs) — pure deterministic 60 Hz Rust primitives for items `031`–`042` (`#![forbid(unsafe_code)]`, zero panics).
- **Updated** [`src/systems/mod.rs`](../src/systems/mod.rs) — exported `pub mod movement_p03;`.
- **Added** [`movement-p03.js`](../movement-p03.js) — matching browser-side deterministic helpers for items `031`–`042`.
- **Added** [`tests/movement_p03.rs`](../tests/movement_p03.rs) — automated Rust tests covering all 12 Phase 03 items (`031`–`042`).
- **Added** [`qa/phase03_verify.mjs`](../qa/phase03_verify.mjs) — automated JS verification script checking the Phase 03 KPIs.
- **Added** [`audits/phase03-first-person-movement.md`](phase03-first-person-movement.md) — this report.

## 2. Verification Summary

- `cargo fmt --all -- --check`
- `cargo clippy --locked -p second-bell --all-targets -- -D warnings`
- `cargo test --locked -p second-bell --test movement_p03`
- `node games/zombie-survival/story-mode/qa/phase03_verify.mjs`

## 3. Remaining Requirements for Full 9.0/10 Certification

Consistent with `Second-Bell-AAA-9-Quality-Plan.md`:
- Human blind/usability review (Check 8) requires five independent human reviewers.
- Reference hardware benchmarks (Check 7) require Windows 11 RTX 3060 / GTX 1660 Super captures.
- Second hardware family & native host repeatability (Check 10) require a second supported GPU family.
- Full Three.js animation-rig/IK hookup in `valley-render.js` for visual hand retargeting, stairs foot-lock IK, and ladder climb animations can consume `movement-p03.js` directly in the next art-integration pass.
