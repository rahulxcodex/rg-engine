# Second Bell Mission Handoffs Audit (M01–M40)

Tracks verification of every checkbox under `## Mission handoffs` in [`Second-Bell-Field-Inventory.md`](Second-Bell-Field-Inventory.md) (`M01`–`M40`). Kept separate so regenerating the inventory with `node qa/campaign-coverage.mjs` preserves this evidence.

Verified by:
- Rust integration tests: `tests/mission_handoffs.rs` + `tests/phase1_campaign.rs` .. `tests/phase10_campaign.rs` + `tests/opening.rs`, `tests/travel.rs`, `tests/foundation.rs`, `tests/valley_integration.rs`.
- JS tests: `node --test encounter.test.mjs qa/*.test.mjs` (123/123 passing).
- Save/reload round-trip verified across every stop in M01–M40 (`Opening`, `ValleyWorldState`, `Phase4State`–`Phase10State`, `CampaignFlags`).
- Note: Native Rust builds exclude `src/browser.rs` (`#[cfg(target_arch = "wasm32")]`); `districts_ab` and `districts_cde` have 2 pre-existing Git LFS asset pointer failures in this VM environment (unrelated to mission handoffs).

| Mission | State & Grants | Recovery Path | Reload & Next Action | Downstream Check |
|---|---|---|---|---|
| M01 | Pocket receiver & dry cot (`badge`), blocked hatch from pharmacy (`hatch` alt), lost case under intake desk (`west-road.js`), `horn_crowd_pos` preserved in `Opening` & `encounter.js` | Pharmacy release & desk recovery | Reload preserves `horn_crowd_pos`, `caseLost`, `inventory` → M02A `board` | — |
| M02 | `Two-channel patch lead` & `repair_lesson_heard` (`loop`) | `garden` alt/fail sets `stranded = true` until `attic` clears it | Reload preserves `stranded` & `repair_lesson_heard` → M03A `cart` | — |
| M03 | `Communal pantry` & `Field cooking` (`meal`) | `freezer` alt records `Shutter cover`; `ledger` via till records `Cool room exit` + `Ledger from till` + `Ration ledger` | Autosaved on `freezer` & `end` → M04A `kettle` | — |
| M04 | `POWER` decision flag, `Workshop key` from Inez/Nara (`key`) | `crossing` alt records `Laundry drop recovery` (no repeat climb) | Autosaved on `crossing`, `power`, `end` → M05A `taps` | — |
| M05 | `Pipe striker` (`token`), vibration line `▰  ▱` / `▱  ▰` (`rail-port.js`), `first_tap_answered` | `pipe` alt records `Ticket office ladder` | HUD shows `First tap answered` → M06A `stencil` | — |
| M06 | `Rail shuttle`, `Breacher case`, `Empty car sockets evidence` (`racks`) | `coach` alt records `North loop tug` | Autosaved on `coach` & `end` → M07A `carbon` | — |
| M07 | `Switch key`, `Seat refused (Lev)` / `Seat refused (dial tone)` (`call`) | Spotted `courier` drops `Dropped route punch` | Reload preserves punch & refusal → M08A `perch` | — |
| M08 | `Yard refuge`, `Freight travel`, storm board `Dry -> Rising` (`drum`), `lever_positions` map | `recover_crossing` restores to perch `(5627, 923)` preserving `lever_positions` | Reload preserves `lever_positions` & storm → M09A `survey` | — |
| M09 | `Fixed moorings` (`roof`), skiff transfers unlocked | `recover_beached_skiff` returns to nearest `L1`–`L4` pier keeping cargo | Reload preserves cargo & moorings → M10A `guard` | — |
| M10 | `Boat never moved`, `Line launcher` (`glass`) | `recover_crossing` (L1–L4, completed ≥ 9) sets `engine_room_recovery` & pushes `Dry engine room recovery` | Reload preserves `Sealed transfer book` & wound → M11A `post1` | — |
| M11 | `Lock refuge`, `Low-water shortcuts`, `Stamped truck lamp` (`lockHand`) | `dial` alt records `Broken float read from stairs` | Reload preserves lamp & shortcuts → M12A `mud` | — |
| M12 | Autosave on `section1`, `Saye’s stamp · day before flood` (`span`) | `section2` alt records `Inspection walkway used` | `s07_checked` recorded on `section1`/`section2`/`port` → M13A | S07 checked |
| M13 | `carbon_copies_unlocked`, `bela_countermark_recognized` (`clean_strip`) | `press_wheel` alt sets `jammed_press_negative` + `Readable press negative` | Roundtrip preserves press & countermark → M14A `trunk_cable` | — |
| M14 | `remote_pa_routing_unlocked`, `ana_confirmed_alive`, exact birthday line (`ana_call`) | `ana_call` alt sets `dropped_call_spool_used` (`Exchange spool resume`) | Roundtrip preserves Ana alive & PA routing → M15A `hotel_lobby` | — |
| M15 | `public_seat_board_unlocked` (`forty_ninth_tag`) | `tag_crate` alt sets `confiscation_receipt` | `s04_check` recorded on `hotel_lobby` → M16A `hall_chairs` | S04 checked |
| M16 | `NAMES` decision, `service_rifle_unlocked`, `gallery_access_plan_unlocked`, `crowd_response` (`handwritten_signs`/`suspicious_silence`) | `witness_statements` preserved, `usher_boss` alt sets `hearing_restarted_from_last_witness` | `s13_check` recorded on `hall_chairs` → M17A `spoil_camp` | S13 checked |
| M17 | `survey_lens_unlocked`, `quarry_rim_route_unlocked`, `rain_chalk_revealed` (`boot_chalk`) | `sleepers_trail` alt sets `scree_handrail_retreat` | Roundtrip preserves lens & rim route → M18A `cradle_balance` | — |
| M18 | `lift_shortcut_unlocked`, `ana_hand_line_instructed` (`return_arrows`) | `cradle_ride` alt sets `tipped_cradle_escape_ladder` | Roundtrip preserves shortcut & hand line → M19A `drop_radio` | — |
| M19 | `supply_hatch_secured`, `dinner_count = 24` (`gallery_grille`) | `service_galleries` alt sets `soup_tin_trail_revealed` | Roundtrip preserves hatch & 24 count → M20A `miner_niche` | — |
| M20 | `workers_upstairs_unlocked`, `radio_with_kim = false` (`ridge_shelter`) | `rigger_boss` alt sets `safety_net_used` | `s15_check` recorded via `check_s15`; `browser.rs::phase5_job` syncs `wildlife.s15_completed` → M21A | S15 checked |
| M21 | `master_spool_obtained`, `ana_clear_question_heard` + exact VO line in `phase6-stops.json` (`lead_in_tape`) | `cable_station_seat` alt sets `sandbag_used` | Roundtrip preserves spool & sandbag → M22A `escort_sal` | — |
| M22 | `VOICE` decision, `sal_duplicate_preserved`, `route_instruction` rendered in HUD | `splice_phrase` alt sets `remote_booth_used` | Roundtrip preserves instruction & duplicate → M23A `firebreak_car` | — |
| M23 | `flood_overlay_active` (rendered on walk map), `emergency_shore_descent_unlocked`, `railway_safe_departure_window` | `infirmary_supplies` alt sets `dumbwaiter_used` | Roundtrip preserves overlay & window → M24A `hotel_upper_floor` | — |
| M24 | `descent_gear_issued`, `model_wall_relief_seen`, `ana_way_out_asked` + exact VO line, `SpillWarning` + `water_weather` sync | `bathers_boss` drains C3 pool | `browser.rs::load` reconciles `done >= 24 -> SpillWarning` → M25A | — |
| M25 | `crest_travel_unlocked` (`backup_bus_test`), `valve_hall_sleepers_drawn` (`seal_bypass` alt) | `seal_bypass` primary sets `failed_wheel_lower_controls_open` | Roundtrip preserves crest travel & bypass → M26A | — |
| M26 | `temporary_rail_feed_secured`, `bela_clinic_battery_reserved` (`stolen_winding`) | `warehouse_lights` primary sets `shadow_running_fight_triggered` | Roundtrip preserves feed & battery reserve → M27A | — |
| M27 | `CREW` decision, `foundry_office_unlocked` (`crew_choice`), `s10_outcome` excludes `Skipped` | `furnace_islands` sets `panicked_worker_heat_shield_saved` | Roundtrip preserves crew & heat-shield recovery → M28A | S10 checked (excludes `Skipped`) |
| M28 | `hot_shop_traversable`, `coil_carbine_unlocked`, `saye_phone_revealed` (`deliver_coupling`), `s09_outcome` excludes `Skipped` | `casting_pit` alt sets `catch_rail_used` | Roundtrip preserves hot shop & phone → M29A | S09 checked (excludes `Skipped`) |
| M29 | `family_delegate_sent`, `tag_guide_earned` / `tag_exhibit_retained`, `m30_tag_effect` consumed in M30 | `play_intercepted_order` alt sets `cut_line_carbon_order` | `s11_check` recorded → M30A `convene_baths` | S11 checked |
| M30 | `CHAIR` decision, `coupling_permit_released`, `delivery_hatch_open` | `hearing_testimony` alt sets `alarm_hatch_used` | `s12_check`, `s14_check` recorded → M31A `pair_guides` | S12, S14 checked |
| M31 | `muster_point_set`, `shelter_beds_numbered = 48`, `green_flag_fallback` | `decoy_crossing` alt sets `volunteer_turned_back` | `s03_check` recorded → M32A `inspect_coupling` | S03 checked |
| M32 | `final_timetable_unlocked`, `ScheduledTransfer` wired in `travel.rs` (`completed >= 32`), `winter_plans_shown` | `coupled_boss` sets `passenger_coach_intact` (+ `test_wagon_uncoupled` on alt) | `s05_check`, `s06_check` recorded → M33A | S05, S06 checked |
| M33 | `hooded_lamp_granted`, `volunteer_overlay_unlocked` (rendered on walk map) | `pa_off_lanterns` alt sets `crossing_replayed` | `s01_check`, `s02_check` recorded → M34A | S01, S02 checked |
| M34 | `ridge_store_granted`, `rear_guard_supervisor` (`Ana` if workers remain, else `Nara`/`Inez`) | `divert_heat_outlet` alt sets `noise_trap_perimeter` | `s16_check`, `s18_check` recorded → M35A | S16, S18 checked |
| M35 | `m39_diversion_earned`, `bowl_safe_edge_marked` | `three_horns_r09` alt sets `horn_realigned_below` | `s19_check`, `s20_check` recorded → M36A | S19, S20 checked |
| M36 | `group_routes` (3×8 saved), `token_punched`, `residents_counted = 24` | `parallel_walkways` alt sets `service_landing_fallback` | `s08_check`, `s17_check`, `s21_check` recorded → M37A | S08, S17, S21 checked |
| M37 | `staging_transfers_open`, `CableStaging` (`K2`↔`A3`↔`C4`) wired in `travel.rs` (`completed >= 37`), `empty_test_car_retrievable` | `ballast_test_drums` alt sets `ballast_spare_drum_repeat` | `s22_check` recorded → M38A | S22 checked |
| M38 | `protected_return_saved` (aborts if `checkpoint_v2` fails), `keep_searching_active`, `record_side_outcome` strictly frozen on `departure_committed`, `minimum_field_kit_issued`, `escorts_on_standby`, `committed_departure = None`, full `musterSummary` | `muster_plan_commit` alt allows indefinite free travel | Protected snapshot saved before mutating state → M39A | — |
| M39 | `quiet_valley_committed`, `escorted_return_started`, B08 `checkpoint_phase` written before resolve | `disconnect_lev_voice` alt sets `semaphore_fallback_used` | `s23_check`, `s24_check`, `chair_interruption` recorded → M40A | S23, S24 checked |
| M40 | `doors_sealed_accessible`, `districtWave` blocked after M38D/quiet valley confirmation, `ending_album` stored separate from `protected_m38_return` | Resumes chosen branch via `committed_departure` + `manifest` | Separate ending album in IndexedDB & `EndingAlbum` | — |
