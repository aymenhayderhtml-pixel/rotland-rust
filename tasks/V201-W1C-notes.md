# V201 Wave 1-C: B007 — Save-slot difficulty label from data

## What changed
- Added a `#[cfg(test)] mod tests` block to `save/src/systems/difficulty.rs` with `save_slot_label_matches_difficulty_presets`.
- No production code, save format, or gameplay behavior was changed.

## Minimal vs. proper fix
- **Fix chosen:** Minimal safe fix (comparison test).
- **Why not the proper fix:** Deleting `DifficultySaveData::label` and carrying raw difficulty numbers in `SlotInfo` for the UI to label with `DifficultySettings::label(&config)` requires modifying files outside the allowed scope (`save/tests/saves/roundtrip.rs`, `save/tests/saves/slots.rs`, `save/tests/saves/compat.rs`, `rotland/src/session.rs`, `rotland_ui/src/menus.rs`, `rotland_ui/src/menus/menus_draw/menus_draw_slots.rs`, and `rotland_ui/src/menus/menus_tests.rs`). Additionally, `save/Cargo.toml` only includes `paths` in `[dev-dependencies]`, so `save` cannot locate `data/difficulty.json` via `paths::repo_path` in non-test builds without editing `save/Cargo.toml`, and `game/Cargo.toml` does not depend on `save`.

## Test added
- `save::systems::difficulty::tests::save_slot_label_matches_difficulty_presets` in `save/src/systems/difficulty.rs`:
  - Reads `data/difficulty.json` via `paths::repo_path("data/difficulty.json")`.
  - For every preset in `presets`, constructs `DifficultySaveData` and asserts both `DifficultySaveData::label()` and `Slots::info(1).difficulty` (on a temp folder save) equal `preset.name`.
  - Asserts a save with `systems.difficulty = None` reports the `defaultPreset` name from `data/difficulty.json` via `Slots::info(2).difficulty`.
  - Asserts unlisted multipliers report `"Custom"` for both `DifficultySaveData::label()` and `Slots::info(3).difficulty`.

## Verification
- Test count: 3263 passed (`tools/gate.sh`)
- Clippy: PASS
- Gate: `GATE: PASS`
