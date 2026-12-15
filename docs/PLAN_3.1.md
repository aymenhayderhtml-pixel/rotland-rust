# Plan v3.1: the game tests itself (owner OK 2026-12-15)

v3 works but has ~100 small issues. Goal: find them cheaply. Haiku helpers read short TEXT reports, not pictures;
pictures only for spots a report flags. Then fix rounds until the lists are short.

## Parts
1. **Quick note (F10)**: F10 already saves a bug snapshot (picture, state, log) to `<save dir>/snapshots/`. Add a
   one-line text box ("tree floating") saved as `note.txt`. `tools/triage.sh` prints ONE line per snapshot: note,
   place/territory, position, errors seen - this is what Haiku reads.
2. **Sweeper** (`tools/sweep.sh`): runs the game hidden with a scratch save, teleports to every territory, town and
   inside world, waits, runs checks, writes `sweep_report.txt` (one line per problem): floating/buried props, missing
   models, solid things at the stand spot, stuck/NaN zombies, empty prompts, log warnings/errors, FPS < 20.
3. **Bot scripts**: scene files get `steps` (teleport, press key, wait, expect) with PASS/FAIL lines: read a
   fragment, F7 + send squad, sleep a night (region day +1), save/load keeps state, open the Hollow door.
4. **Fix loop**: Haiku rounds take report lines in groups by file area, fix, re-run the sweeper; repeat.

Waves: W1 = parts 1-3 (tools). W2+ = fix rounds from the reports + owner F10 notes.

## Part 5: rotctl (added 2026-12-15, owner: "like the Roblox Studio MCP, fewer tokens, inside the project")
The running game (hidden or not) listens on 127.0.0.1 (flag `--ctl[=port]`, default 47011, dev/test only). One line in,
short text out. `tools/rot.sh <command>` sends one command (bash /dev/tcp, no new deps). AIs drive and inspect the game
with ~20-token answers instead of screenshots. Commands (first set):
- `state` (pos, yaw, hp, territory, inside world, day/hour, fps, vehicle, weapon), `log [n]` (last WARN/ERROR lines)
- `tp <x> <z>` / `tp territory <id>` / `tp town <id>`, `time <hour>`, `give <item> [n]`, `spawn zombie [n]`,
  `ride <bike|motorbike|horse>` (mount nearest or spawn one), `equip <item>`, `press <key> [frames]`, `move <fwd|back|left|right> <s>`
- `near [r]` (nearest 20 things: kind id dist height-above-ground), `cam` (camera distance/height/pitch, target)
- `pose` (hand bones vs weapon grip / handlebar / reins targets: distances in cm) -> finds "hands in wrong place"
- `ui` (visible HUD panels: name + rect + overlaps / off-screen) -> HUD work without pictures
- `checks` (run the sweeper checks here), `shot [w h]` (small picture only when needed), `quit`
