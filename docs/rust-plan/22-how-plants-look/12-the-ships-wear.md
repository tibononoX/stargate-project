# The ships' wear: each bears the marks of where it stood

The owner, 2026-12-29: "Do you think you can apply the same kind of weather as you did on the gate (minus the creeping plants) to the jumper and the new tel'tak? the idea is to have them
look like they stayed in their environment for long, and to carry is per ship (they're now individual entities). So a sand gate biome would get sand worn ships, icy ones iced ships, jungle one
with moss marks etc. Each of the types would eventually clear over time (max 1h, depending on the effect (for ex ice should melt faster etc)). It would be independently tied to the ships so if
I cross the gate with a sand worn jumper to an ice planet, I end up having an ice jumper and sand worn one. Eventually I'd like these effect to slowly build up on the ships too, see it as
wear & tear, so ships carry marks of their time you know?"

The same day, having seen it: "Improve what you've done first, they don't looks as good as they could (for ex moss is too even spread, we shouldn't see patterns etc). And extend the maximum time to
12 hours (moss takes too little time to build up). Also, glass should have SOME of the effect, not strong enough to bother the player but visible enough to see what the ship has been through
(maybe on the rim and edges of the windshields, with some little marks in the middle, but not bothering or big enough to obstruct your view). And yes start on marks that never fully go."

## What a ship bears

The five things [the gate bears](10-the-gate-s-wear.md), by the same rules, so that a ship looks as the gate it stands by: a green film, moss, dust or sand, rime, snow.
No plant climbs it. Its lamps, its nozzles and its inside stay clean, the windshield's signs stay to be read; its glass takes a little, below.

- **A ship nobody has moved** has stood there for long: all its place lays is on it, from the first time it is seen.
- **One that comes to another place** keeps what it bears, which goes in its own time, while the new place lays its own over it. So the one flown from a sand sea stands sandy beside the ice
  world's own iced one, and is iced too a while later.
- **It is each ship's own**, by its ID, kept in the file of the ships from one run to the next. The time the game was shut counts, where it was left.

## How it is painted

`draw/shaders/wear.wgsl`, one paint for the ships and the gate since 2026-12-29 (the owner: "This needs to be the case for the gate and DHD too"); how a ship takes it, `ship_worn.wgsl`:

- **No patterns.** Seven sizes of one noise, 3 m to 3 mm, each pushed out of place by the slope of the one before, and rough here where it is smooth there: no size of blot comes back over the hull.
- **Things lie where they would**: moss in the seams and what is shut in, on ledges, low down and on one side, each ship its own side, in colonies with ragged edges, young and pale at their
  rim, thick and dark within, a stain round them and under them; much of the hull has none. Sand low down, in the seams, on what is flat, and in a few streaks under what holds it. Snow on what
  is flat, swept off some of it, a sprinkling past its edge. Rime thickest on the side the wind came from.

## On the glass

The owner, 2026-12-29: "The marks on the windshield should also be visible from inside the ship too". The frames are deep and hide the first centimetres of the glass from the seats, so from there its
crust begins where the frame ends (`FRAMED_`); looked at from the pilots' seats of both ships, in a jungle and on an ice sheet. The Model Viewer lays its plain backdrop over what is seen through the
glass, its marks too: from the seats they are judged in the game. When the panes are moved out (3D design, 2026-12-29: "it shows the jumper's windshield lacks thickness"), the crust's width from the
seats is to be looked at again: `FRAMED_` may go.

`draw/shaders/ship_glass.wgsl`, both windshields, seen from outside and from the seats: a crust along the rim, a few fingers here and a hand or two there, more at the foot; further in a haze of a few
hundredths and small specks, never more than a fifth covered, so that nothing out there is hidden. Snow heaps at the foot, frost grows in from the rim.

## How fast, in real time

From none to all, and from all to none where nothing hastens it: the constants of `world/src/moment/ship_worn.rs`, to be changed there. Twelve hours at the most (the owner, 2026-12-29; one hour at first).

| | Laid in | Gone in | Sooner |
|---|---|---|---|
| Snow | 45 min | 4 h | over 0 °C it melts: some 8 minutes at 20 °C; blown off as it flies |
| Rime | 1 h | 3 h | the same: 6 minutes at 20 °C |
| Dust, sand | 3 h, ten times as fast in a dust storm | 6 h | rain washes it off, twelve times as fast; the wind of its flight, up to seven; a minute in water |
| A green film | 6 h | 9 h | |
| Moss | 12 h | 12 h | |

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
| SW1b | A better look with no patterns, up to 12 hours, a little on the glass (the owner, 2026-12-29) | both ships looked at in the Model Viewer by each kind of place, and from the seats | Done 2026-12-29; to be timed with SW2 |
| SW2 | Marks that never quite go: paint faded and rubbed, scratches, by the hours it was flown and the places it stood in | looked at new, worn and very worn; kept from one run to the next; timed | Begun 2026-12-29 |
