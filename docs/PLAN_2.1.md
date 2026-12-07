# Rotland v2.1 plan (owner OK 2026-12-07)

Owner's three ideas: a much more detailed main character, a motorcycle, and a train.
How rounds run: ONE SubQ Savant helper per round (OpenCode `opencode/subq-savant-1.4-free`, variant high), in its own worktree. Keep builds few: the helper runs `tools/gate.sh --quick` while fixing and the full gate once; Claude runs one merge check per round. Game picture runs only where the round needs them (hidden screen, `tools/hidden.sh`).
v2.1 gets a git tag only (no release; releases are for x.0 and x.5).

## Owner choices (2026-12-07, "go with your suggestions")
1. **Character detail:** everyone who uses the shared human body gets the new detail (player, helpers, survivors, traders). If a busy scene (camp, city) drops under 20 FPS average, far-away people use a simpler copy.
2. **Motorcycle look:** our own design (not a copy of any game's bike): long, low sport-bike shape with big chunky wheels and a big exhaust, plus "ruined world" details (welded scrap plates, straps, a spare can).
3. **Getting the bike:** find a wrecked bike in the world and repair it with parts at camp. Paint jobs ("liveries") unlock by raising a Bike Modding level.
4. **Train:** the player rides as a passenger from station to station (fast travel with danger: zombies can block the track or climb on); the player does not drive it.

## Rounds
| Round | What | Main files |
|---|---|---|
| R97 | **Character overhaul**: ~3-4x triangles on the shared human body: shaped face (eyes, lips, ears, brows), real fingers, clothes with folds/pockets/straps, laced boots, better hair, smoother joint bending. All existing poses keep working. Before/after triangle counts and pictures; FPS check in camp + city. | `tools/blender/characters/humanoid*.py`, `docs/RIG_CONTRACT.md` |
| R98 | **Motorcycle model + paint jobs**: Blender bike (body, wheels, fork, exhaust, seat, scrap details) + a wrecked version; 6+ paint jobs (e.g. black with gold stripes, rust camo, hazard yellow, zombie hunter, white race, blood red). Data file for bike stats + paint-job unlock levels. | `tools/blender/vehicles/` (or nearest), `data/motorbike.json` |
| R99 | **Motorcycle riding**: get on/off, steer with lean, wheelies, crash and fall off at speed, one-handed shooting (existing ride-with-weapon poses), HUD speed. Find a wreck in the world, repair at camp with parts, Bike Modding level raises by riding/repairs and unlocks paint jobs (pick in camp). Saved in the save file. | `game_player/src/vehicles/`, `rotland/src/`, `rotland_ui/` |
| R100 | **Train**: tracks between towns with stations; a moving train on a timetable; board at a station, pick a stop, ride (sit or stand, can shoot from it); zombies can block the track (train stops, you clear them) or climb on. | `world/src/`, `rotland/src/`, `data/train.json` |
| R101 | **Polish + v2.1 tag**: owner's play-test issues, pictures of all new things, FPS checks, README update, tag v2.1 (no release). | all |
