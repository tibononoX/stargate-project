# Volcanoes, 13: as it happens

Part of [volcanoes](../33-volcanoes.md). Marks as there. Three things the rest stands on: whose hours the record counts, how the land changes with nothing seen to jump, and how often a player can meet an eruption among the worlds the gate reaches. Added on 2026-12-31 after the first reading.

## 1. The clock

[C: the heads of `sim/src/clock.rs` and `world/src/weather/clock.rs`.]

- The rules' clock runs every world 60 times as fast as life (`EARTH_PACE`: an Earth's day in 24 minutes). **Live, the game goes through it 60 times slower** (`REAL`): the moment is the real date, the same for every player, and an Earth's day lasts a real day. The weather's `Hours` are that moment turned back into hours of life (`time × EARTH_PACE ÷ 3,600,000`).
- **So every second, hour, day, month and year of this plan is life's: the player's own.** A year is 8,766 of the weather's hours, on every world. An eruption of three days takes three days of one's life; a flow of 10 km takes two real days to come; nobody watches a forest grow back.
- **A world's own year** (`Clock::hours`: its seasons) is another thing. This plan reads it only where seasons are: the snow on a cone, the wind and the rain of the weeks an ash fell in.
- **`flow_of`'s `years`** (`world/src/map/fire.rs`) are numbers drawn once, with no clock. Under the record a flow's age is (now, less its eruption's hour) ÷ 8,766: life's years.
- **`returnYears`** (`back` in `fireShares`, `world/rules/made/fire.wgsl`: 150 where it is warm and wet, more where cold or dry): life's years too, by this plan [M: a judgement. Plants grow by time spent warm and wet, which the rule already asks; a rule by each world's own year would be the plants' plan's to make].
- What follows: what takes years (rock cooling right through, a lake filling, plants coming back) is seen **from place to place**, eruptions of many dates lying side by side, never as a change one watches. Dates from before the game existed are as good as any: the record answers for any hour.
- A development copy at another pace (`Pace::Times`) reads the moment shown, as the weather does: at 300 times, an eruption of a day passes in five minutes.

## 2. How a flow comes, with nothing seen to jump

What the land keeps [D: `rust/docs/systems/the-land-on-the-card.md` and `a-world-on-the-card.md`, their "how it is built" read, not their code]:

| Of the land | How it is held | So a change means |
|---|---|---|
| Its heights: pieces, their fine relief, slopes and pages | Made on the card and kept, 16 pieces a frame at the most | Those pieces made again |
| Its colours from afar | Worked out each frame from the kept slopes, as the season's are | **Nothing: a number read at the moment** |
| The near ground's tiles | Painted and kept, 4 a frame at the most | Those tiles painted again |
| What stands on it (trees, stones) | Kept by tile | That tile's things placed again |

So a change is one of three kinds:

1. **A number read at the moment**, told with each volcano's numbers (`world/src/patch/fires.rs` `Fire`): each flow's `reach` (how far along its way its front is), its age in hours (its heat), how much of an ash fall is down. From afar and from orbit a flow lengthens and an ash lobe spreads smoothly, for nothing.
2. **What moves every frame** (the stream, the front, toes, the glow): a layer of its own over the kept ground (VO3, VO4), never in a kept tile.
3. **What is made again** (heights, near tiles, trees): in small steps, each one hidden.

**The rule of a flow** [M for its form; its speeds from [the lava plain](../20-the-ground/21-lava-plain.md) [D]: a front at 0.02 to 0.3 m a second in its first hours, under 0.1 after; a smooth flow 120 to 400 m a day]:

- `reach = long × (hours ÷ whole)^½`, till it is whole. A rough tongue of 10 km, whole in 48 hours: 0.2 m a second after one hour, 0.06 after twelve, 0.03 at its end [sum]. A smooth flow of 22 km: whole in some 85 days [sum].
- A place has no lava until the front arrives (at `whole × (along ÷ long)²`). Behind a rough front the flow has its thickness at once: the front **is** a wall 2 to 10 m high. A smooth one swells from 0.2 m to its 1 to 5 m over days.
- No flow is made faster than 1 m a second [M]: real ones on steep ground reach 3 to 13 [S], which no hidden step could follow.

**What hides each step:**

- **The front is a thing of its own** (VO4): a wall of clinker with blocks rolling down its face, or a fringe of toes, some 30 m deep, drawn over the land at `reach` and moving every frame. **The land follows under it**: each time the front has gained 20 m, the one to three pieces and tiles it stands on are made again with the flow that much longer, off the frame, and shown when ready: every 3 minutes at 0.1 m a second, every hour and a half at 300 m a day. The step lies under the wall, which is deeper than the step.
- **Trees in its way**: one the wall reaches burns, a flame and smoke of VO2's wisps at its foot, for the minutes until the land's next step takes it. Those on ground the flow went round stay, as islands [D].
- **One who stands in its way**: it comes at a walk at the most; one steps aside. One who does not is borne up: a walker's ground is the higher of the land as made and the flow's top by the rule at that moment, so one ends standing on the flow, never inside it. **Harm is for later**, and this is where it would be asked ([part 9](09-how-we-build.md), 4).
- **A parked ship**: the same. It rides up on the flow's top, unharmed until harm exists.
- **A gate**: none stands in a flow's sector ([part 9](09-how-we-build.md), 4).
- **Ash** deepens by the hour as a share of its whole. From afar it is read at the moment; near, a tile is painted again each time the share has moved by a twentieth; leaves grey by the same share, as snow lies on them (weather 8). It lifts no height: beyond the cone it is under a metre nearly everywhere ([part 6](06-after.md)).
- **A dome** grows by metres a day [M]: its crater's pieces are made again each 10 cm gained, hours apart.
- **One who comes back** after days finds the land as the record tells it now. There is nothing to hide.
- **Two players** have the same `reach` at the same moment; the land's steps may come seconds apart on two machines, under the wall.
- **What is kept from one start to the next** (`world::kept`: what stands on each tile, coarse heights [D]) carries the step it was made at and is made again once that has moved. It can all be thrown away: nothing is stored that the rule does not give.

## 3. How often, among the worlds the gate reaches

- The address book holds 183 worlds, the Earth and 182 [C: `rules/src/canon.rs`]. Whether a world has plates is known without making its map (`rules/src/system.rs`: `regime`, `tectonics`) [C]. **How many of the 183 have live volcanoes, and how many each, was not counted**: it wants the rule run over the 183 seeds, a few minutes' work, and is VO1's first act.
- **A guess until then** [M]: half of them, 90, each with the Earth's thousand or so active (world 3000 has 1,043 great volcanoes and 2,082 live sites [D]).

With that guess, at the Earth's pace ([part 3](03-eruptions.md)) [sum]:

| | On one world | On the 90 together | Lasts | Going at any moment, on the 90 |
|---|---|---|---|---|
| **A great column** (index 4 and more) | One in 18 months | 60 a year: **one every 6 days** | Its column hours to 3 days | One, a third of the time |
| **A column of 3 to 15 km** (index 3) | 4 a year | 360 a year: **one a day** | Days to weeks, its columns in spells of hours | Some 7 |
| **Ash clouds of 1 to 5 km, fountains** (index 2) | 26 a year | 2,340 a year | Weeks: half under seven [M] | Some 300: three a world |
| **A volcano that never rests** | 5 to 10 [M] | | Years | All of them |

**So the pace is not what keeps a player from a great column: the news is.** One world shows one to almost nobody; the gate's worlds together have one about every week, and a lesser column every day.

**How a player hears of it:**

1. **The address book** (`desk/src/booked.rs`): a small icon by a world's name while an eruption of index 3 or more goes on there, its words on hover ("a column 14 km high, since yesterday"). An icon, no line of text; shown only where there is one.
2. **The maps** ([plan 31](../31-the-maps.md), agreed, not begun): the same icon on the world at the galaxy's and the system's stops; at the world's stop the volcano's mark with what it does now. Its layers list volcanoes and live fires already [D: its part 6]: this is one more state on them, to be built with its marks.
3. **From a ship**: the sight on the glass says what the volcano does now ([part 9](09-how-we-build.md), 4).
4. **From another player**: it is the same eruption for everyone ([playing together](../23-playing-together.md)): nothing to build.

**What that asks of the record: strong eruptions are told from the top down.** A world's own calendar, from its seed and what `rules` knows of it (its regime, size and inner heat; no map made), says when its eruptions of index 3 and more come and how strong. The world's map, once made, says which volcano takes each: a hash among those able. The small ones stay each volcano's own. So the book asks 183 worlds in a moment. To hold, by a test over the 183: every world whose calendar gives an eruption has a volcano able to take it.

**Whose work it touches**: the address book and the maps are the gate's and the maps' sessions' to draw; VO1 hands them one function, `eruptions::news(world, hours)`.
