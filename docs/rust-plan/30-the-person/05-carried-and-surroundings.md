# The person, 5: what he carries, and what surrounds him

Part of [the person made anew](../30-the-person.md). Marks as in [part 2](02-the-model.md). The show's kit is told from memory **[M]**: no picture of it is in the owner's folder of references (`scripts/showRef.mjs`, nine words tried, none found), and the pages asked failed.

## A bag, or slots?

| Way | Who | For this game |
|---|---|---|
| **No bag: a few tools one always has**, one object in hand at most | Outer Wilds: a scope for signals, a probe that lights and photographs, a translator, a suit with air and fuel; "can only carry a single object at a time" [W] | The nearest to us: one explores, looks and finds one's way |
| **Places on the body, and a pack** | Star Citizen: what is worn is seen; things go from the pack to the hands [M] | The body shows what he has: right for a team member in a vest |
| **A grid of squares, quick slots** | Subnautica, the survival games: one gathers, builds, and loses things in dying [W, in part] | Not ours: nothing is gathered or built |
| **Weight that changes the walk** | Death Stranding: how the load is packed "affects" how one moves [W] | A good idea for later: the pack already swings |

**Proposed: a kit worn on his body, and a bar of six.** No bag to open, no grid, until something can be gathered. Each thing has its place on him, where it is seen: chest, left forearm, belt, vest, pack, hands. The bar is the things he can take in hand, by number keys or a controller's cross; the same key again puts it away. A page of what he wears (on its own key, his figure with its places, as a personnel file of the gate room's computer) comes only with the first things that can be picked up.

## What a thing carried is

One line of a table: its name and icon; its place on him put away; how it is held (which hand or both, the hand's shape, where on the thing); what using it does (one event, as [part 4](04-seeing-and-using.md)'s things); whether it can be dropped; its weight; its model, a small form of ours. **To add one**: its line, its form, what its event does.

## The show's kit: what each would be for today

| Thing | For, in our game as it is | |
|---|---|---|
| **Flashlight** | There already: light, at night and in [caves](../27-caves.md) | Becomes the first line of the table; stays on his chest, and can be taken in hand to aim it |
| **Binoculars** | Worlds are wide: finding the gate again, the jumper, a sight far off; birds. The view 8 times nearer [G], steadied | **In the first kit** |
| **Camera, or a scanner** | A picture kept of where one stands, with nothing of the interface on it, in a folder of the player's. The owner, 2026-12-28: "the camera could be used to scan plants etc, or used as a full blown scanner actually, we'll have to dig into that" | **In the first kit**; looked into before PE7, with [Scanning what lives](../../backlog/03-the-3d-game.md) |
| **A device on the forearm** | Where the gate and the jumper are from here: a way and a distance, read by lifting the arm. His sleeve already bears the iris code there [D] | **In the first kit**, if the owner wants one (choice 4): on foot nothing I read points back to the gate |
| **GDO** | Sends the code that opens Earth's iris | When the iris's rule is played in the Rust game: the gate's rules know an iris [C: `sim/src/gating.rs`], nothing kills at one |
| **Radio** | Speaking to others | With [playing together](../23-playing-together.md) |
| **MALP and its remote** | Seeing a world's air and cold before stepping through | A plan of its own: it would give airless worlds their danger and its answer. Later |
| **Life signs detector** | What lives near | When animals are bodies; they are sounds today |
| **Sample case** | | Nothing is gathered: left out |
| **P90, zat** | | Nothing to fire at: left out. The table allows two hands and an aim |

## What is kept between visits

What he wears and has, what is in his hand, and anything dropped, by its world and place: with the rest of the game's kept state (`desk/src/saved`), as the jumper's marks are [D]. With others, the server's to hold ([plan 23](../23-playing-together.md)).

## What surrounds him: only the room to leave

**One small state of his body**, beside his breath which is there: warmth, air, hurt; each 0 to 1, each moved by where he is.

| | The rule to leave room for | From |
|---|---|---|
| **A fall** | By the speed he lands at, so that every pull is right by itself: nothing under 5 m/s (1.3 m on the Earth), hurt from 7.5 (2.9 m), dead from 15 (11.5 m) [sum, G]. On a small moon of a sixth of the pull a fall of 7 m is nothing | Two storeys injure, seldom kill; guarded from 1.8 m [W] |
| **Cold** | By the weather's own air and wind: minutes to hours in air; water at 10 °C kills in an hour, near freezing in 15 min [W] | |
| **No air** | 6 to 8 s awake in none at all; 30 to 60 s at 9 km of the Earth's air, minutes at 7.6 km [W: the time of useful consciousness] | |
| **What answers them** | Sets of clothes ([part 2](02-the-model.md)): cold gear, a suit; the jumper, whose ramp already warns of no air outside [C] | |
| **What shows them** | His body first: shivering, breath seen, a limp, a hand at his throat; then an icon | [Part 3](03-moving.md)'s list |
| **Dying and coming back** | He falls; the view goes; he stands again by the gate he came through, or in his jumper, his kit kept. And a setting, "no harm", for those who only want to walk | The 2D game's rule [D]; the guidelines' practice without failing [W] |

**Not now** (the owner, 2026-12-28: "not a concern for now, full player damage/survival will be a thing for later"): a plan of its own, later. This plan keeps the room for it alone, and builds none of the rules above. His body still shows the cold and the wind (PE6), which harm nobody.

## Choosing one's person

A creator for players, small at first: [part 9](09-a-creator.md).

## Others, and what lives there later

Everyone is the same body, driven by what it is asked each beat (`sim::foot::Input` [C]): by one's keys, by what another player's machine sends, or one day by a mind of the game's own. Nothing in this plan is for oneself alone but the view and the keys.
