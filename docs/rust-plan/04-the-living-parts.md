# 04. The living parts: play, gate, sound, screens, network, saving

Part of [RUST_PLAN](../RUST_PLAN.md).

## The fixed beat (`sim`)

```
State { time, people: Table, ships: Table, gates: Table, doors.., rooms.., me: PersonId }
step(&mut State, &Asked, &Worlds, dt = 1/120)          // same state + same asks = same result, to the bit
```
- What the player asks (`Asked`) is made from keys, mouse, pads by the binds, once a beat: 'walk so, throttle so, use'. The rules never see a key.
- Ships take two steps a beat (1/240 s, today's longest), people one. The picture stands between the last two beats, so it moves evenly at any frame rate. A late frame does at most 8 beats, then time slips: no spiral.
- Each thing is in one table by kind, with shared tables beside it: motion, solids, lights, sounds it makes, what can be used on it. A new kind of thing is a row in those, not a branch in the loop.
- What happened goes out as events (stepped, landed, door moved, chevron locked), read by sound, hints, network and the log.
- **The worlds' clock goes as in life** (the owner, 2026-12-17: "1day on earth = real day on earth, so that the rest follows"; phase 5). At 1x, the default, a day on Earth lasts 24 hours, and each world's day, year and moons what they really would: the rules hold real lengths, no minutes that stand for hours.
  The moment at 1x is the real date, so Earth's sky is the one outside now, and every player's is the same. The player never speeds or holds it (the owner, 2026-12-22: "Speeding or holding the clock will be only a debug option, players won't be able to do
  it"): a faster pace, a held clock or an hour picked by hand are in the developer's panel (F3, a development build's alone) and on the command line (`--hour`, `--pace`, `--now`);
  only the star system map runs its own preview clock, the world's moment untouched. What flies and falls always goes by real lengths, whatever the clock's pace (today's `spinOf`).
  **Done on 2026-12-23** ("The realtime clock needs to be done", "Can you move it as a priority feature?", the owner; the first phase of "Finishing the game", [14](14-finishing-the-game.md); by Game - 3D design): the moment read from the real date at each beat, so a load, a gate, a switch of
  world or a respawn leaves it as it is (a respawn puts it back to that since 2026-12-28, whatever it was set to; `sim::clock::Pace`, `desk/src/clocked.rs`); the options' two rows gone, a kept Held or 60x forgotten; the gate's machine, its sounds and the grass's
  gusts on a clock of real seconds of their own, or a gate would have dialled sixty times too slowly; the star map's speeds and a gate's world's day told in life's lengths.
- **The ground is asked by place and height** (phase 5; [part 08](08-better-land.md), 7): what is under me from here, how steep, and which surface (land, rock, floor, deck). Walking, landing and footsteps ask nothing else, so a cave or a bridge is one more surface later.
- Today's beat, cut: input · asks · aboard and seats · walking · flight · bodies and worlds near · gate · cameras · hands (DHD, nav, dimmers) · events. Each a function of some 100 lines at most, of its own state.

**Meeting the world.** The ground by the rules, at the finest, on the processor. Solids as today (boxes, sloped tops, outlines), found through one grid a frame: land's stones and trunks, a ship's inside, a building's. Today a
ship meets the ground by six points alone; the same grid lets it meet trees and rocks (docs/jumper-plan/10).

**People.** Rig, motion matching, footing, springs: carried over nearly line by line. Motion goes at the fixed beat. Others (players, people of a world) are the same table, moved by messages or by their own asks.

**Cameras** give an eye and a lens from the state; they change nothing in it. On foot, seat, outside, free, map, dive.

## The gate and travel

- `gate.ts`'s machine (12 phases, pure) is copied into `rules` and held to the original by cases written out from it: the 2D game and the server keep theirs.
- Dialling asks a `GateAuthority`: here alone, the server when playing together. The same code either way.
- **A trip**: the other world is made from the moment an address locks, the tunnel covers what is left, one program throughout. No white page, no frame of a page, no 60 s of patience. Between two planets by ship: as built now
  (docs/ONE_SYSTEM_PLAN.md), without its hooks.

## Sound

**[Part 10](10-sound.md) says how it is made and what phase 7 holds (2026-12-17)**; where the two differ, it wins. No weather sounds in phase 7.

- **What is heard** (pure): the place's beds, hits, weather, plants, steps, ship, gate; ways round hills, echoes, air by height, none in a vacuum but through one's own body. Carried over. Gaps of today to fill once it stands: under the
  sea by where the ear is, walls and rooms.
- **The mixer**, ours: 48 kHz, blocks of 128, 32-bit floats, eight voices at a time. A voice is a source (loop, shot, tone), four filters, a gain, a place. Far fewer kinds of node than the browser's graph: all 22 beds are made of these.
- Orders come through a ring without locks; every change of a number is eased. Echoes of rooms by FFT in parts. Left and right by HRTF: **a free set of measures must be chosen** and the owner's ears asked, since Chromium's own is
  another.
- Sounds made ahead (today's `runJob`s) on the pool, kept in the one `Cache`. In a browser the same mixer inside an AudioWorklet.
- Checked against today's: the same scene rendered by the browser aside (OfflineAudioContext) and by ours, their spectra compared; then by ear.

## Screens

- **In the world** (HUD, nav, marks, DHD's hints): our own painter of shapes and letters, sharp at any size, the same colours.
- **Menus, settings, binds, star map's panels**: as [UI_STYLE](../UI_STYLE.md) says (the owner's baseline since 2026-12-17): egui only where it can be drawn so, else our own painter. The first one made is shown to the owner. Its debug panel and tuners: egui.
- **Streamlined, not moved as they are** (the owner, 2026-12-17; [part 09](09-edges-and-crash-reports.md), 5): four pages (Game, Graphics, Sound, Controls), a setting kept only if a player would change it and notice. What we tune goes to a developer's panel on its own key, in development builds alone.
- Hints bottom right, explanations behind "?", no blocks of text: today's rules hold.

## Network

(Nothing of it is built, as meant: it has no plan yet; the day it does, it joins "Finishing the game" as every plan, [14](14-finishing-the-game.md).)

Today Play in 3D is played alone: it opens no socket. The server's messages for people are the 2D game's, round the gate only. So this is new work, after the move, but its shape is fixed now:

- The Node server stays: accounts, gates' truth, chat, who is where. A second path for 3D, WebSocket, small binary messages with a version; the 2D game's untouched.
- A thing's state: id, frame, place (whole numbers of 1 mm in its frame), turn, speed, what it does: some 40 bytes, 15 to 20 times a second, to those near only.
- Each player moves themselves, others see them a tenth of a second late and smoothly; the gate, doors and missions are the server's. Same land for all, to the bit (part 02), so a place means the same to everyone.
- Missions as groups' own copies of a world (docs/SCENARIOS.md): a `World` with a list of what changed in it. Worlds as values make it cheap.

## Saving

- One settings file with a version, in the player's folder; moved forward by steps that are only ever added. Broken: set aside, the defaults taken, said once.
- The owner's saved numbers: `web/src/defaults/*.ts` turned into the same names as data, read over the code's; "Save as new defaults" writes there. Numbers reloaded as the game runs, in development.
- Binds: today's shape; devices by maker and model instead of the browser's names. Raw HID for every button, without asking each time.
