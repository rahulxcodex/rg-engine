# Engine improvement plan after the West Road integration

Scope the review to existing owners that can change the outcome of an action or a restore. Keep the opt-in catalog independent of the wave loop. Each step has an independent regression test and can be reverted separately.

## 1. Preserve equipment recovery through repeated hand swaps

In rg-equipment, begin_draw carries the cycling deadline into Drawing but ignores that deadline on a second draw. A short draw can make a long weapon cycle finish early. Use the later of the incoming draw deadline and either existing deadline. Check a cycle through tick 100 with repeated draws at ticks 5 and 6. The weapon should stay unavailable at 99 and become ready at 100. Run the complete equipment suite to protect reload milestones and trigger latches.

## 2. Keep attribute units and modifier sources separate

The existing rg-effects StatusSet reduces every record into a single scalar. A caller combining movement and hearing can scale both by accident. Preserve the single-value API and add an attribute-indexed owner around it. Keep stack rules local to an attribute, support source removal across attributes, and make equal-definition stacks deterministic by stable source. Extend the existing aggregator with a priority-selected base before additive and multiplicative stages. Verify independent expiry, source cleanup, order-independent base tie breaks and final clamping. Reject zero-cap stacks without creating empty buckets. Run the effects suite.

## 3. Report storage recovery accurately

In rg-infra, load_verified uses candidate index to report fallback. With a missing or malformed pointer the first disk candidate looks like a clean load. With a live store the previous generation may also precede its newer committed generation. Remember the decoded pointer separately, prefer the current committed generation when the pointer is unavailable, then try older verified copies. Report recovery whenever the returned generation differs from the pointer or the pointer cannot be decoded. Exercise missing and truncated pointers with two successful writes, both live and reopened. Preserve the blob format, writer lease rules, cleanup and existing checksum checks.

## Integration gate

Run formatting, strict all-target Clippy, locked workspace tests with all features, the headless replay and a Wasm build of the Story host. Check the Chromium room with touch activation, preview, restore and a stale writer in a second tab. Keep generated Wasm and gameplay assets out of the change. Physical-device performance and first-read player trials require independent evidence before a campaign rollout.
