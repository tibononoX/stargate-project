# The ships' wear: each bears the marks of where it stood

The owner, 2026-12-29: "Do you think you can apply the same kind of weather as you did on the gate (minus the creeping plants) to the jumper and the new tel'tak? the idea is to have them
look like they stayed in their environment for long, and to carry is per ship (they're now individual entities). So a sand gate biome would get sand worn ships, icy ones iced ships, jungle one
with moss marks etc. Each of the types would eventually clear over time (max 1h, depending on the effect (for ex ice should melt faster etc)). It would be independently tied to the ships so if
I cross the gate with a sand worn jumper to an ice planet, I end up having an ice jumper and sand worn one. Eventually I'd like these effect to slowly build up on the ships too, see it as
wear & tear, so ships carry marks of their time you know?"

## What a ship bears

The five things [the gate bears](10-the-gate-s-wear.md), by the same rules and the same paint, so that a ship looks as the gate it stands by: a green film, moss, dust or sand, rime, snow.
No plant climbs it. Its glass, its lamps, its nozzles and its inside stay clean, the windshield's signs stay to be read.

- **A ship nobody has moved** has stood there for long: all its place lays is on it, from the first time it is seen.
- **One that comes to another place** keeps what it bears, which goes in its own time, while the new place lays its own over it. So the one flown from a sand sea stands sandy beside the ice
  world's own iced one, and is iced too a while later.
- **It is each ship's own**, by its ID, kept in the file of the ships from one run to the next. The time the game was shut counts, where it was left.

## How it is painted otherwise than the gate

`draw/shaders/ship_worn.wgsl`: a hull is wide and smooth, so its patches are fainter and drawn down its sides in streaks (as the gate's, a metre wide, they looked like a camouflage); its
slopes let go of the snow sooner; its moss, with no plant to hold to, comes in patches, more on what faces the sky and low down. The wind drives the dust on to its sides, most of it low. The windshield's frame takes it on its outside alone.

## How fast, in real minutes

From none to all, and from all to none where nothing hastens it: the constants of `world/src/moment/ship_worn.rs`, to be changed there.

| | Laid in | Gone in | Sooner |
|---|---|---|---|
| Snow | 8 | 30 | over 0 °C it melts: some 3 minutes at 20 °C; blown off as it flies |
| Rime | 10 | 20 | the same: under 2 minutes at 20 °C |
| Dust, sand | 30, ten times as fast in a dust storm | 45 | rain washes it off, six times as fast; the wind of its flight; at once in water |
| A green film | 40 | 50 | |
| Moss | 60 | 60 | |

So nothing lasts over an hour away from what lays it.

## What was seen

- In the game: deserts 18 and 24, the jungle 3000, snow on 3015, 153 and 3374. A jumper of world 24 put beside world 3374's own (its line in `ships.txt`), sandy as it came, half under snow and
  rime after three minutes, none of its sand left after an hour (`worn 3`, `worn 60`). The test flies one through the gate: `desk/tests/ships.rs`.
- The Tel'tak shows less sand than the jumper: its slopes are steep and it mirrors the sky.
- **What it costs**, alone, 2560 x 1440, the ships from close by, with their marks and without, twice: the Tel'tak 0.3 to 0.45 ms a frame, the jumper 0.2 and less.
- Not seen: marks washed off by rain or in water, blown off in flight, a dust storm (their rules are tested: `ship_worn.rs`); the browser's version.

For SW2: what a ship has been through is not kept yet; `fleet.rs` `Known` is the place for it, `ship_worn.wgsl` `wornShip_` for its paint.

## The steps

| Step | What | Done when | How it stands |
|---|---|---|---|
| SW1 | The marks on both ships, by their place; each ship its own, kept; laid and gone in time; a pick in the Model Viewer, an order for a driven copy (`worn 20`: twenty minutes on) | looked at in sand, ice, a wood and a jungle; one flown from sand to ice seen beside that world's own; timed | Done 2026-12-29 |
| SW2 | Marks that never quite go: paint faded and rubbed, scratches, by the hours it was flown and the places it stood in | the owner says so | Not agreed yet |
