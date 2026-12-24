# The suns: the steps, the risks, what to measure first

Part of [19, the suns](../19-the-suns.md). The design each step builds: [part 02](02-the-design.md). Step 1 is in hand; nothing of the others is built. The hours are
guesses of mine, marked so; the plan's pace so far says how to read them ([below](#the-hours)).

## The cut

The overview has five step names: from a planet; in space; from close; each kind of star, and two suns; before and after, for the owner's yes.
**They are kept, with one added before them and two changed in order**:

- **Added first: one description of a sun.** Every later step draws from it, and it mends the star map's second look by itself. It changes
  nothing a player sees but the map's colours.
- **"Each kind of star, and two suns" before "from close".** From close is the dearest step and the one fewest players will see: most suns are
  met from the ground. Last before the owner's look, it is the one to put off if the time is short, and nothing waits on it.

## To measure first

Before step 2 begins, in the game, by its session (this research ran nothing):

| What | Why | How |
|---|---|---|
| **A second sun's shadow picture**, in ms, in the five kinds of view | It decides whether two suns cast two shadows now or after "Speed" | One more near picture drawn from the second sun's way, timed alone (`--timing`) |
| **How wide the suns are, over a few thousand seeds**: how many over 1°, over 3°, under a pixel | It says how many worlds a face is ever seen on, and sets the width below which none is drawn | A count from the rules, no window |
| **How many gate worlds have a dark sun** (brown dwarf, neutron star, hole without a disc) and what light they are told | It weighs choice 3 | The same count |
| **The sky's pass with a face over the whole view** | From close: its only cost | A draw of the ball alone, timed |
| **Whether a jumper can reach or pass through a sun today** | So that step 5 knows what it starts from | Flown once in an open copy |
| **The disc's brightness against the floats' ceiling** (60,000) for an O star and a red dwarf, at noon's opening | It says which suns keep "their own glare" and which sit in the picture | A sum from the block's numbers, read once |

## The steps

Each is behind the new light's switch; each ends with the tests held to today's answers still passing with the switch off.

| Step | What is built | Done when | A player sees | Hours (a guess) |
|---|---|---|---|---|
| **1. One description of a sun**. **Begun**, 2026-12-24 | The face in `rules`: colour by the table, the eye's share of the light, the edge, spots, cells, bands, corona, a flare at a moment, a dead star's; the star map reads it | The tables of 17.1 and 17.2 are met within a few percent in tests; a flare's light and the aurora's storm come from one clock; the map draws from it | The star map's stars in their true colours | 3 to 5 |
| **2. From a planet** | The disc by its face: its own edge, its colour and amount; the face on wide discs; the corona and the pink edge when the disc is hidden; streaks in the glare, with their slider; `falls` looping over the suns with each one's amount for the eye; the eye's white | An eclipse shows a corona; a red dwarf's world shows spots on its sun at dusk and is a little dimmer than ours; nothing changes on a world like the Earth but the streaks; a flare is seen in the light and on the disc; dawn and dusk hold on six worlds pictured | Suns that differ from world to world | 7 to 12 |
| **3. In space** | The point that becomes a disc with no step; the corona behind a planet's edge; the streaks out there; the metering kept | A flight from a world to its sun's side shows no jump in the sun's size or light; the corona rises before the disc at an orbit's dawn | A sun that reads as blinding without washing the view | 3 to 5 |
| **4. Each kind of star, and two suns** | The kinds' own looks from far and from their worlds: the hot stars' point and edge, giants' cells, a brown dwarf's ember and bands, a white dwarf, a neutron star's point, **a black hole's disc** edge on and face on; the dusk of dark suns if chosen; a second sun's shadows if the measure allows, coloured by themselves | One world of each kind pictured at noon and at dusk beside today's; Chulak and P9Q-281 with two shadows or the reason they have one; P3W-451 as the owner chose | Every kind of sun its own sight; the show's worlds theirs | 8 to 14 |
| **5. From close** | The ball within some tens of radii: cells, spots, the fringe, arches, a flare's flash; a black hole's shadow and bent stars from near, by a table of our own making | A flight to within three radii of a G star, a red dwarf, a giant and a hole, each pictured; the frame's time there under the budget | A sun one can fly to and look at | 8 to 14 |
| **6. Before and after, for the owner's yes** | Pairs of pictures, switch off and on: six worlds at noon and dusk, an eclipse, two suns, each kind, space, from close; the two or three numbers left to the owner's eye set with them (the eye's white, the streaks, the glass) | The owner has looked and said yes, or what to change | The switch turned on | 2 to 3 |

**In all 31 to 53 hours**, where the overview has 8 to 20 for the phase. Without "from close": 23 to 39.

### The hours

The first Rust plan's phases of look and feel took 92 % of the middle of their guess, its phases of rules 21 %
([the weather's check](../../rust-weather-plan/18-the-check-of-2026-12-23.md), 5). Read so, step 1 will be quicker than said and steps 2, 4 and 5
about as said. The overview's 8 to 20 hours fit "from a planet" and "in space" alone.

## The risks

| Risk | How likely | What then |
|---|---|---|
| **No room in a frame**: the plan's own budget is spent ([the new light](../15-the-new-light.md), "What was found", 6) | Sure, on the ground | Nothing of this plan may cost on a world like the Earth but the streaks (measured in step 2, cut if over 0.1 ms). A face is drawn on wide discs only; the second shadows wait for "Speed" if dear |
| **The face reads as marbled or noisy** | Middle | Cells from a scatter, discs, straight bands only; each look shown to the owner small first (step 6's pictures are taken as each step ends) |
| **Two looks of one star come back** | Middle | Step 1 first; a test that the map and the sky read the same face |
| **A red dwarf's flare is a flash that tires** | Middle | It lasts minutes, not frames; its strength under the comfort slider |
| **Dark suns' worlds are unplayable in their dusk** | Low: the eye opens as at night | Choice 3 has its other answer ready: one number |
| **A second sun's shadows double the shadows' cost** | High | Measured first; only past a share of the light; else put off |
| **The black hole from near costs a frame's worth** | Low: published at 1 to 6 ms on a card of 2015 ([18.2](../../render-tricks/10-how-suns-are-drawn.md)), and nothing else is drawn there | Step 5; the tables are small |
| **The new light is not done when this begins** | It is the phase before | Step 1 needs nothing of it and can start early; steps 2 on need `falls` and the floats |
| **The show's look differs from the true one** where the owner holds the show dear | Unknown: no picture of the show was looked at | The owner's pictures before step 4 ([the lore](03-the-lore.md), "What is missing") |

## What this plan leaves out, on purpose

- **Heat, harm and shields near a sun**: a rule of the game's dangers, with the show's ships as its lore.
- **Pairs that pour into each other**, a disc fed by a mate, jets: a new kind of system in the rules. Backlog.
- **Stories that move a sun** (K'Tau, a flare's time travel): the design keeps their place; the scenarios build them.
- **A lens's flare** (ghosts, a star of blades): a camera's, not an eye's.
- **The night sky's far stars**: [the real sky's](../../real-sky-plan/12-every-body-in-the-sky.md).
- **Clouds before the sun**: [the weather](../../RUST_WEATHER_PLAN.md), which begins after this.
