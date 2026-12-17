# v4.0 idea list (started 2026-12-16)

Not a plan yet: a running list of BIG improvements found while working. The owner picks from it when v4 starts.
Add one line per idea: what, why, rough size. Small fixes go straight into the current loop, not here.

## Testing / token use (owner asked 2026-12-16)
- **Picture compare (golden shots):** a tool compares a new `shot` with a saved good one and reports the difference as
  text (`diff 3% in box x,y,w,h`). AI looks at a picture only when the diff is big. Biggest token saver (pictures are
  ~1500-2000 tokens each, rotctl lines ~30). Size: medium.
- **Area notes for helpers:** one short notes file per game area (combat, riding, HUD, region, mine...) with the key files,
  data keys and rotctl commands that test it, kept up to date by each job. A new helper reads 1 note instead of many
  files. Size: small to start, grows with use.
- **Seeded/steady test runs:** a rotctl `seed <n>` or "no spread" test switch so scripts are not flaky (rifle test needed
  4 shots because hip-fire spread is random). Removes retry loops. Size: small-medium.
- **rotctl watch mode:** `watch <field> <cond>` returns one line when something happens (hp < 50, zombie in 5 m), so
  helpers stop polling with `state`. Size: small-medium.

## Engine
- **Ground ready before actors:** zombies (and maybe the player after a teleport) fall before their ground collider has
  streamed in (v3.1 W13: patched with a lift). Better: stream the physics ground first, or hold actors still until the
  chunk under them has a collider. Size: medium.

## Spare triangle budget (owner asked 2026-12-17)
Places that are cheap to draw and look empty: add detail there (more triangles) once v3.2 frees FPS.
- **Ocean / open sea:** few objects; room for waves with real shape, wrecks, buoys, rocks, birds, far islands. Size: medium.
- **Lake / river / desert / plains (v3.2 Phase 0, 2026-12-17):** avg 52.5 / 56.4 / 58.3 / 44.7 FPS, so no real headroom at 60 yet; add open-ground detail only after Phase 1 frees FPS. Size: small.
- **Forest on the Low preset:** 83.4 FPS avg (High: 36.9). Spare only if Low is the chosen preset; see docs/PERF_3.2.md. Size: small.

## Gameplay / content
- (add here)
