# 12. The Spaceship editor

**Asked**, the owner, 2026-12-27, to Game - Spaceships: "Have @[Tool - Ascended Editor] make us a Spaceship editor in the AE". Then, 2026-12-28, to this
plan's session: "Include a sound editor in the spaceship editor, to edit the sound of each ships too (with simple enough controls)".
**Agreed** (the owner, 2026-12-29, shown the mockup, [12-spaceship-editor/mockup.html](12-spaceship-editor/mockup.html): "Build it"). SE1 is built, its pages
(Specs, Sound, Flight, Seats and eye, From outside) tried on both ships that day. The pods, the doors and the panel are heard alone there too, once Game - Sound had made them. SE2 is built (2026-12-29): the
Flight page and the From outside page have a bar for each figure a ship may have saved (`rust/ascended/src/ships/bars.rs`), but how fast it flies backwards, which nothing in the game
uses; the ships of the World's view go by them as a bar is let go of; "Fly it" puts one in the pilot's seat there. SE3 only if the owner wants it.

It stands on the owner's word of the same evening: "Make the spaceships coding modular, we'll add more ships in the future so make it with scaling in mind". Each
ship is one file, its `Spec` (`rust/sim/src/craft/<ship>.rs`; how one is added: [a ship](../../rust/docs/recipes/a-ship.md)), and its sounds one block
(`rust/sound/src/craft/ships.rs`). The editor lists `craft::ALL`: a new ship is in it by itself.

## What it is

- **Its view**: the ship alone, turned round by hand, as the Model Viewer shows it, by the same code. Over it, what the page in hand is about: its feet, its weight, the balls
  it meets things by, its seats, the pilot's eye, its headlight.
- **Its tab**, in Tools, "Spaceship editor": the ship (a dropdown), then one page at a time (a dropdown). A bar a number, its unit, its "?"; a number moved from the
  ship's own is marked, and goes back to it by a click. One the owner settled in words says so, its default beside it (the Tel'tak's speed ahead, how it speeds up, its
  standing still, its outside view; the jumper's flight).
- **Saved**, a thing at a time, as everywhere in the editor: a ship's flight, its outside view and its sound each have their own Saved. Only what differs
  from the ship's file is written; the file stays the default.

| Page | What it offers |
|---|---|
| **Flight** | Hovering, then flying: how fast it goes ahead, back, up and aside, how fast it turns. How it feels: how late it answers, how gently it speeds up and slows, how far its path trails its nose, how softly it changes mode, its least speed; whether it keeps off the ground by itself |
| **Specs**, the first (in place of Shape; the owner, 2026-12-29: "The shape needs to be "Specs" page, listing stuff like I sent on the screen (Tel'Tak specs), a summup of its speeds, rotation rate, accelleration etc") | A sheet, looked at only: its size and mass, drawn over it; how fast it goes, speeds up, slows and turns, hovering and flying; what it has, who and what it carries, its rooms, how long its parts take. The game's own figures, read from the ship; what only the show's ship has says so. The sheet sent is kept: tag `Tel'tak`, "teltak specifications". Its feet, its weight and the balls it meets things by: SE3 |
| **Seats and eye** | Each seat and the pilot's eye, drawn; the view from that eye at a click. Looked at only: the Tel'tak's was settled with the owner |
| **From outside** | How far the camera stands from it, how high, how much it looks down; the headlight's place and way |
| **Sound** | Below |

### Its sound

Few controls, each a thing one hears, not a number of the code. Game - Sound's ranges are first guesses: it listens to both ends of each before handing them over.

| Control | What is heard | From, to |
|---|---|---|
| Engine | its drive, louder or softer | -12 to +6 dB |
| Hum | its hum, the same way | -12 to +6 dB |
| Depth | deeper or higher, both | 0.75 to 1.3 of its pitch |
| Answer to the throttle | how much it rises and swells as it is pushed | none, to about twice the jumper's |
| Whistle | the whistle in its drive as it is pushed or eased | none, to 14 dB |
| Turbines, starting | their winding as it powers up or down | none, to twice the jumper's |
| Throb | how it labours when pushed hard | none, to twice the jumper's |
| Cabin | how closed its walls are to the engine; from inside | closed to open |
| Passing by | the air torn as it goes by; from outside | -12 to +6 dB |
| Faster than sound | its rip; from outside | -12 to +6 dB |
| Power, Pods, Doors, Panel | what is heard once, one level each; only those the ship has | -12 to +6 dB |

- **To hear it**: from inside or from outside; at rest, hovering, full speed, pushed, eased, powering up, powering down; from outside also flying by, and faster than
  sound (never heard by who is aboard: the owner, 2026-12-28). A bar let go is heard at once.
- By the game's own sound, never a second copy of it. One sound at a time in the editor, as with the Audio Tuner. A copy given orders stays silent.

## Its phases

| Phase | What | Done when |
|---|---|---|
| SE1 (built, 2026-12-29) | **See, and hear.** The tab, its view, every page read only with what it draws; the sound's page whole: its controls, its buttons, Saved | The owner changes how the Tel'tak sounds and hears it so in the game |
| SE2 (built, 2026-12-29) | **Flight and outside.** Their numbers moved and saved; a try-out: the ship flown in the World's view by the numbers in hand | The owner changes how it turns, flies it at once, saves it, and the game has it |
| SE3 | **Compared and shaped**, if wanted: two ships' numbers side by side; the headlight, the weight and the balls moved by hand | said by the owner |

A dropdown of ships never holds one that is not in the game: a new one begins with its model and its file.

## Who does what

- **Game - Sound** (agreed 2026-12-28): the sound's side, `rust/sound/`: its figures by ship in `sound::own::Own`, read by the game and the editor one way, the new pitch,
  the four levels by ship, the ranges, their tests; begun once the owner agrees to this page. A change starts the voice again as it is, under a short fade, when the bar is let go.
- **Game - Spaceships** (its proposal, 2026-12-28, nothing written): `sim/src/craft.rs` and `craft/`, as one small piece once the owner agrees to this page. The plain
  numbers leave `Spec` for a struct of their own, `Numbers`; `sim` reads no file: `desk`'s `saved.rs` lays the saved ones over each finished ship, never on `FLIGHT`, which the
  Tel'tak's starts from; a `Body` carries a `&'static Numbers`, so that a ship is tried by others beside the game's own (made as a bar is let go: each try keeps one small struct).
  Its check that a ship holds together (`each_ship_is_told_whole`) becomes a function Saved calls. Flight alone needs none of it: `flown` and `Beat::flight` take a `&Flight` today.
- **Tool - Ascended Editor**: the tab, its view, what is drawn over the ship, Saved, the orders to drive it.

## What it needs of the code

- Each ship's `Numbers`, saved over its own (above), as the wormhole's are (`desk/src/saved/way.rs`: `way_in`, `way_on_disk`, `THINGS`).
- The Model Viewer's view made to serve two tabs (`ascended/src/models/shown.rs`), never copied.
- The numbers that are functions (its floor, its lamps' light, its model) stay code: shown where they can be drawn, never moved.
