# Idea: giant zombie horde system

**Update 2026-12-05:** part of v2.0, Phase 3 (R78-R84, `docs/PLAN_2.0.md`). Owner answers: size about 100 (Q1), v2.0 (Q6). Q2-Q5 lead defaults: camp siege every 5th night plus rare wandering herds; far zombies may look simpler; beatable with defences, hiding or running also fine.

Written 2026-12-04, from a chat between the owner and Claude. **Status: idea only, not approved.**

## For the main agent
**Discuss this with the owner first. Do not write code, task files or a plan change until the owner agrees.**
The owner wants to talk it over and then pick what goes into a version upgrade. Use short, simple English.

## The idea
A custom system, built only for Rotland, that puts a huge wave of zombies on screen: hundreds coming at the camp at night instead of a small group.

## Why
- The owner asked what would give great benefit if built from scratch just for this game. This was Claude's top pick, and the owner wants to discuss it.
- Ready-made engines serve every kind of game. Ours can take shortcuts that only suit Rotland.
- It could change how the game feels, mainly in sieges and the final stand.

## Rough shape (to be checked against the code)
| Zombies | Treatment |
|---|---|
| Close | Full detail, full movement and fighting |
| Middle distance | Simpler movement, updated less often |
| Far | Very simple figures that move as one crowd |

## What is known and not known
- Last notes: a 20-zombie fight ran at 93 FPS average (R55, 30 s helper run). This does **not** show that hundreds will work.
- Project minimum: 20 FPS average at 1080p on the owner's integrated graphics. Detail comes first.
- Existing pieces to look at: the night camp attack (size 20), the stadium horde (30, only nearby members become real zombies), flow fields, pooling, the zombie cap.
- Not checked: what actually limits the zombie count today (drawing, movement, physics or animation).

## Where it could fit in v1.3 (`docs/PLAN_1.3.md`)
- R58 Camp nights: the siege every Nth night.
- R68 Signal Fire B: the Signal Surge siege and final stand.
- Or a separate later version.

## Suggested first step, if the owner agrees
A small test: 100, 200 and 300 zombies on screen, measure average FPS (short runs, under 3 minutes), then decide how big a horde is realistic.

## Questions to discuss with the owner
1. How big should it feel: a scary mob (about 100) or an endless sea (300 or more)?
2. Where should it appear: camp sieges, the final stand, the city, anywhere?
3. How often: rare big events or common?
4. Can far zombies look much simpler if close ones stay detailed?
5. Should the player be able to beat a horde, or mostly hide, defend or run?
6. Which version: part of v1.3 or the next one?

## Other ideas mentioned in the same chat
- **Better night lighting** (fires, flashlight, fog) for mood.
- **Richer grass and trees** for a fuller world, at some cost in speed.

Advice from the chat: keep the ready-made graphics link, physics, window and input, menus and Blender. Rebuilding them would cost a lot and add little to the game.
