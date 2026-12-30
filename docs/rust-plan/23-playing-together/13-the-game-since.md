# 23, part 13: the game since the plan was written

Part of [playing together](../23-playing-together.md), its [plan](08-the-plan.md). The plan was agreed on 2026-12-24. **On 2026-12-29 the owner asked for every plan to be adapted to what the game has gained**: here is what
moved, read in the code that day by Doc - Research and plans; the steps of parts 9 to 12 say it in their own place. Nothing of playing together is built. What the owner chose stands unchanged. Paths from `rust/`.

## What the game has now, and what it changes

| Since | What there is | What it changes here |
|---|---|---|
| **Every ship is one of its own, by an ID** (2026-12-28): each gate has its jumper and its Tel'tak, each where it was left | `sim::craft::ShipId` (its home gate's world, its craft, a number: `3000-jumper-1`); `desk/src/berths.rs`, those of the world one is on, any number; `desk/src/fleet.rs`, where each other one was left; `ships.txt` | The list that TG14 was to make is half there: a ship is no longer "the" ship. TG15's server keeps the same list, by the same IDs. **A ship is its gate's, not a player's** ([below](#whose-ships-they-are)) |
| **A second ship, the Tel'tak**, flown, with rooms, a hold's door, a hatch, two seats | `sim/src/craft/` (`Spec`: all that is a ship's own); [the Tel'tak](../../TELTAK_PLAN.md) | Every step that said "the jumper" says "a ship", and asks its `Spec`. Its seats are two, the jumper's ten. TG18 walks both |
| **The jumper flown through the gate** (2026-12-28), nose first, its pilot's own again once out | `sim/src/flown_through.rs`, `desk/src/watered.rs`; the Tel'tak is wider than the ring | TG23 waits for nothing of the game alone any more, and is smaller |
| **More of a ship is worked by hand**: its landing gear on a key, its lights by groups, its power by a button or from the seat, its hood, ground avoidance and other choices of its own, what it bears of the places it stood in | `sim/src/aboard/groups.rs` (`Switches`), `fleet.rs` (`Set`), `desk/src/ships_worn.rs` | TG16's asks and TG17's message hold them; what a ship wears is told once on arriving, never each beat |
| **Each room its own air**, a door open or shut to space | `sim/src/airs.rs`, [the air in a ship](../../../rust/docs/systems/the-air-in-a-ship.md) | Worked out on each machine from the doors, which the server has: nothing sent |
| **A new body, a man or a woman**, who sees himself through his own eyes | `forms/src/person/`; `draw/src/person.rs` (`Shows`), still one person on the card | TG1 lays each kind of body once and draws several; others are always shown whole. Which body: told once on arriving |
| **The frame of [the person made anew](../30-the-person.md)**: his moves, what he uses, what he carries, each a list | `sim/src/used.rs`, `sim/src/kit.rs`; his flashlight is one of the things carried | TG2 moves his kit with him. A new move or thing says in its own entry what of it is told to others: one byte for the move, one bit a thing that is on |
| **Tracks**: prints that stay and fade, a ship's marks | `sim/src/tracks.rs`, `desk/src/tracked.rs`, kept in files | TG25 has each machine leave the others' prints too, from the steps it shows; those of who came before one are not sent |
| **Respawn begins the whole game again**, every ship back by its gate | `desk/src/anew.rs` | Together, it puts back **oneself alone**, on foot by the gate of the world one is on: the ships and the gates are everyone's (TG16) |
| **One store of places, one destination** (2026-12-29) | [the maps](../31-the-maps.md), MP1 and MP2 | TG22 shows the others as places of that store; a mark shown to others and a ping are the maps' MP14 |
| **Clouds, stars that move, flares** | [the weather](../../RUST_WEATHER_PLAN.md), [the suns](../19-the-suns.md) | All from the seed and the shared moment: the same for all with nothing sent, once TG10 gives them one clock |
| **A ship heard late by its distance, a rip past the speed of sound** | `desk/src/heard/ship.rs`, [the sound](../21-the-sound.md) | TG24 gives each ship shown the same way to be heard; who flies it does not hear its rip |
| **The orbits' leak is mended** | `rules/src/orbits.rs` takes `base::sums`' `atan2` | TG10 has no ticket to wait for; it still tries the land once between a desktop and a page |

## Whose ships they are

The owner, 2026-12-24: "each player can control their own jumper and share one if they want". And on 2026-12-28: "make the ships unique entities with an ID", each gate its own. Both hold by one rule:

1. **A gate's ships are its own**, as alone: one of each craft, where it was last left. Anyone may take either.
2. **Nobody is left without a jumper**: when a player comes to a world and no empty jumper stands by its gate, one more is put there, the next number (`3000-jumper-2`), in the row of places TG15 lays out. It goes, empty, once
   more stand by that gate than there are players on that world. The Tel'tak stays one a gate.
3. **The ships of an evening together are the server's**, kept while it runs. One's own game alone keeps its own (`ships.txt`), untouched by it: nobody comes home to find his jumper on another world.

This is Doc's proposal [M]; the owner sees it in TG15's pictures, before anything is built on it.

## What it does to the hours

| Step | Was | Is | Why |
|---|---|---|---|
| TG14 | 8 to 12 | 4 to 6 | The list is there |
| TG16 | 6 to 10 | 7 to 11 | Two ships, more doors and switches |
| TG18 | 8 to 14 | 9 to 15 | Two ships' rooms to walk, the doors between them |
| TG23 | 5 to 8 | 4 to 6 | The game alone does it |
| TG25 | 2 to 3 | 3 to 4 | Prints with the grass |

**141 to 221 hours** in place of 143 to 226 [M].

## When to begin

Its first phase (TG1 to TG3) changes `draw/src/person.rs`, `desk/src/walking.rs` and `personed.rs`, which Game - Person is in for [the person's](../30-the-person.md) next steps. Best begun between two of them, or by that session: a second
person on the card is easier to add before the body is dressed in parts (PE2) than after, since each part would else be written for one person and again for several.
