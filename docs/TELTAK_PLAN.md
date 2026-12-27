# The Tel'tak

**Asked**, the owner, 2026-12-27: "Here are references you can save for a new ship called "Tel'Tak" / I want you to start the 3D model of it based on those, I'll
give you more refs later on". The same day: "Don't hand it over for merging until the model's done, so keep working on it with what you have for noww": all of the
model (T1 to T4) is made on its own branch (`claude/forest-trees`), and merged once it is done. The Goa'uld cargo ship, for the Rust game. More pictures will come: what they change goes here first, then in the model.

**Paused**, the owner, 2026-12-27, once they had seen it: "Needs more work, pause it for now I'll give you more refs". Nothing more is done on it before those pictures. What there is stays
on its branch, not merged; its hand-over was withdrawn.

## Its references

Twenty pictures, in the owner's folder of the show, never in this repository (`node scripts/showRef.mjs --find="Tel'tak"`; their files begin with `teltak-`):

| Which | What it gives |
|---|---|
| `teltak-front`, `-side` (three), `-back`: five views of one model | the outside, measured (below); its inlays, its engraved lines |
| `teltak-card` | the plan from above and behind, what is under it, its size as the card says it: 14.7 m |
| `teltak-ice` (two), `-desert`, `-runway`, `-hangar` | the show's: its underside, its hatch in the side with people by it, its wings folded down as it stands |
| `teltak-plan`, `-set-drawing`, `-cockpit`, `-hold` | its inside, for later |
| `teltak-hyperspace` (two), `-forest`, `-barn` | its colours in the show's light |

## Measured

The five views are of one model, each by a camera of its own: 43 points of the ship seen in two or more were picked, and the cameras and the points worked out together,
the ship the same either side. Eight starts from anywhere came to the same answer, 2 px off in the mean on pictures 1,920 wide, 10 at the worst. The edges were then
traced and cast on the shape through those cameras. They are the places of `forms/src/teltak/shape.rs`. Nobody's 3D model was opened or traced: its curves are
drawn clean, and the gold's pattern is our own.

**How big**: the pictures give its shape, not its size. By the people at its hatch and the runway's horizon in the show's stills it is some 18 m from nose to back; the card
says 14.7 m, which would make its hatch some 1.8 m high. 18 m is taken, and is one number (`shape::SCALE`): **the owner's to choose**.

**Its underside** (2026-12-27), from the two stills over the ice: their cameras fitted on the hull as it is, 5 px off, and the places seen in both told by them, the two agreeing to
some 5 cm (`teltak/low.rs`). A keel, its flanks with two barred panes each; ribbed walls behind the wings, that these hang from.

**Its wings folded**: in about their roots, 142°, level beside the keel. The hangar's and the runway's stills are of an older ship of the show's and fit no better than 15 to 30 px:
in them it seems to stand some 0.6 m higher than on its keel. **It is made to stand on its keel**: a choice, to be put right by a picture of its foot.

**Its hatch**: to starboard, through the brow's foot, eight-sided, some 1.5 m by 1.8; out, then aft. That it goes aft is a guess.

**Its inside**, from the set drawing, the plan and two stills: made to fit within the hull, so lower than the show's, whose set is larger than its ship. One room: the hold, 7 m
long, a platform for the rings, six cocoons, arches of gold plates, gold walls with signs; a step up to the cockpit, its two seats, its console with a dome, its red globe.
Signs and patterns are our own.

**Not known yet**: how it stands; which way the hatch goes; the aft door and what is behind it; the inside of the wings' ribs.

## The phases

| Phase | What | Done when | How it stands |
|---|---|---|---|
| T1 | Its outside, whole, its underside too, its wings out as in flight; stone, gold, engraved lines, windows; four levels of detail; in the Model Viewer | it lies on the five pictures, and is looked at from every side | A first model, 2026-12-27; needs more work: paused |
| T2 | What the owner's next pictures and words correct | the owner says so | The next step, once the pictures are there |
| T3 | How it stands on the ground: its wings folded down about their hinges, their ribs, its hatch in the side that opens | both go their way through nothing | A first model, 2026-12-27; paused |
| T4 | Its inside: the cockpit, the hold, the escape pods, the rings, their light | the plan's rooms, seen | A first model, 2026-12-27, of the rings their platform alone; paused |
| T5 | In a world: what is solid of it, where one stands, boarded, walked in and flown as the jumper is | flown from its seat | |

A first model (T1, T3, T4) is made from the pictures there are, and is not done: it goes on with T2, by the owner's next ones. T5, flying it, is not the model: not to be begun before they say so.

## For who goes on with it

- New pictures: kept by `scripts/showRef.mjs`, their cameras fitted on the model as it is, then `shape.rs` and `low.rs` put right by them. The scripts that did it for the first twenty, on
  the owner's computer: `F:/devWeb/stargate-build/3d-design/teltak-measure` (`sfm.mjs` cameras and points together, `cam.mjs` one camera, `cast.mjs` a traced line cast on the shape,
  `see.mjs` the triangles of `dump.rs` drawn alone).
- The model: `forms/src/teltak.rs` (what it is put together of), `teltak/shape.rs` (every measure, in the pictures' unit), `teltak/marks.rs` (what is laid on its sheets, in shares of
  each), `teltak/sheet.rs` (a sheet cut to triangles with its marks in it), `teltak/paint.rs` (its colours). Its paints: `rust/draw/shaders/teltak.wgsl`.
- In the Model Viewer: its views, `TELTAK` in `rust/ascended/src/models/mod.rs`; its times and its look, `models/teltak.rs`.
- Its underside: `teltak/low.rs`. What moves, how far and how fast: `teltak/moves.rs`; the hatch's cut: `teltak/hatch.rs`. Its inside: `teltak/room.rs`, `teltak/cockpit.rs`; its light:
  `teltakIn_` in the shaders' `pass_ship.wgsl`, `roomLit_` in `teltak.wgsl`.
- It is told as a `Jumper`: its inside its `fore`, its wings and hatch its `moved`, so that the jumper's passes draw it (`desk::shipped::Craft`).
- For T5: nothing of it is solid (`jumper/solid.rs` is the jumper's own), it has no seat one takes, and its rings are a platform alone.
- The next pictures most worth having: it on the ground with its wings folded, its side hatch, its underside; they settle the three guesses above.
- It throws its shade on the land, and none on itself: the jumper's passes give that to its cabin alone.
