# R50: motor boat + water places (Neon round)

Follow `docs/NEON_ROUND.md`. The plan is in `docs/PLAN_1.2.md` (R50 row and traps 3, 4 and 7).

## Already done
- Worktree `~/Documents/rotland-r50`, branch `r50`. It is `main` plus Neon's shop cleanup: 1828 tests pass, 9 shop pictures match, and a copy of the owner's save loads. The owner has **not played it yet**, so the R50 play test must include the shops: buy, sell, bank, repair, and fit and remove an attachment on a gun. Shop FPS has not been measured.
- `tasks/R50-N1.md` is ready. If `neon/in/R50-N1.md` is empty, pack it again (that takes seconds) so the prompt is up to date.

## Ask the owner in the first message
- The motor boat's noise will attract zombies. **Should they hear cars too?** (Today they don't. Saying yes makes driving more dangerous.)

## Jobs (one at a time, in this order)
| Job | What it does | Status |
|---|---|---|
| N1 | Six possible shop bugs Neon found (`tasks/R50-shops-neon-notes.md`, none proven yet). The most important one: the bank may lose gun wear and attachments | job file ready |
| N2 | **Motor boat:** find it, repair it, fuel it; health and repair; engine noise that zombies hear (cars only if the owner says yes); saved; map marker; `--boat=` test flags. Extends the rowing boat code (`data/boats.json`, `game_player::Riding`) and does not copy it | needs a scout |
| N3 | **Water places:** an island, wrecks and loot on the lake. River boats only on stretches that pass the measurement; otherwise write down why not | needs a scout and the river numbers |

## Haiku helpers (while the owner pastes N1)
1. **River measurement:** measure the depth, width and bridge clearance along the rivers with the real world code (a temporary test that is not committed). Report the numbers and the stretches where a boat fits. No game changes.
2. **Models** (`blender-art` skill): the motor boat (detailed: hull, outboard engine, fuel tank, controls and seat; same style and seat height as `rowing_boat`), a wrecked boat, and island props only where the game has nothing that fits. Report the names, sizes, triangle counts and the seat point for the N2 and N3 briefs.
3. **N2 scout:** only after the N1 code is committed, if N1 changes any of the same files.

## Done when
- A test proves that motor noise wakes zombies; fuel, damage, repair and saving have tests; old saves load.
- The island has loot. There is a river trip, or a written reason why not.
- Each real N1 bug that changes the game's rules has a test that fails without its fix.
- Average FPS is at least 20 on the lake and near the island. The owner has played the boats, the island and the shops.
