# The Tel'tak

**Asked**, the owner, 2026-12-27: "Here are references you can save for a new ship called "Tel'Tak" / I want you to start the 3D model of it based on those, I'll
give you more refs later on". The same day: "Don't hand it over for merging until the model's done, so keep working on it with what you have for noww": all of the
model (T1 to T4) is made on its own branch (`claude/forest-trees`), and merged once it is done. The Goa'uld cargo ship, for the Rust game. More pictures will come: what they change goes here first, then in the model.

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

**Not known yet**, drawn plain: its underside but for the keel and the outline; what is behind its panes; how the wings' ribs fold.

## The phases

| Phase | What | Done when | How it stands |
|---|---|---|---|
| T1 | Its outside, whole, its wings out as in flight; stone, gold, engraved lines, windows; four levels of detail; in the Model Viewer | it lies on the five pictures, and is looked at from every side | In hand, 2026-12-27 |
| T2 | What the owner's next pictures and words correct | the owner says so | |
| T3 | How it stands on the ground: its wings folded down about their hinges, their ribs, its hatch in the side that opens | both go their way through nothing | |
| T4 | Its inside: the cockpit, the hold, the escape pods, the rings; walked in | the plan's rooms, seen and walked | |
| T5 | In a world: where one stands, boarded and flown as the jumper is | flown from its seat | |

T1 to T4 are in hand, by the owner's word; T5, flying it, is not the model: not to be begun before they say so.

## For who goes on with it

- The model: `forms/src/teltak.rs` (what it is put together of), `teltak/shape.rs` (every measure, in the pictures' unit), `teltak/marks.rs` (what is laid on its sheets, in shares of
  each), `teltak/sheet.rs` (a sheet cut to triangles with its marks in it), `teltak/paint.rs` (its colours). Its paints: `rust/draw/shaders/teltak.wgsl`.
- The wings are already apart from the hull (`Making::wings`): to fold, each needs a mesh of its own, as the jumper's pods have (`Part`), and its turn about `shape::hinge`'s line.
- It is told as a `Jumper` with no rooms, so that the jumper's passes draw it (`desk::shipped::Craft`). Its inside will want its own rooms' light: the shader's `within_ship` knows the jumper's cabin alone.
- It throws its shade on the land, and none on itself: the jumper's passes give that to its cabin alone.
