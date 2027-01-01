# 31. The maps made anew

Part of [RUST_PLAN](../RUST_PLAN.md). Asked by the owner on 2026-12-29: "Make a high intensity research plan to rework of current map system, while keeping current features and adding new ones / ... ours will mostly be different and more in depth / It should be able to tie into each levels of zoom, for ex: if a player on foot chooses a destination on the galaxy map, it should highlight the address on the gate if he's close by, but if he's far he should have an indication of where the gate is etc, many QoL stuff like this / ... should work with ships that can go through the gate too (like the jumper), where the bigger ones like the Tel'Tak should have a destionation set for hyperspace / ... Player markers set in ships should be common to the player itself ... and be accessible in the maps at all levels (ability to bookmark a system from the galaxy map down to very specific coordinates on a planet, nested, and all that's in between those scales) / Land maps should also be able to be overlayed on planets in the system map ... (thinking ahead of scanning and exploration gameplay basically, what kind of informations can we display when a planet is fully scanned from space?) / If you have more ideas add them / Plan only for now".

**Agreed by the owner on 2026-12-29, its six choices answered, two of them changed; a session of its own, Game - UI.** The first steps (MPG, MP0, MP1) may be built since the same day, on their word: "Yes, start".

Researched on 2026-12-29 from the code, our pages and other games' maps; nothing was opened in the game, timed or downloaded. Marks used in every part: **[C]** read in the code; **[D]** in our pages; **[W]** a page read at its source; **[S]** a search's summary; [sum] worked out; [M] my judgement; [G] a guess, to be tried.

| Part | What it holds |
|---|---|
| [1. What there is today](31-the-maps/01-what-there-is.md) | The four levels by file; fifteen features to keep; five stores that do not know each other; whether a ship's marks are the player's; eight faults |
| [2. How others do it](31-the-maps/02-how-others-do-it.md) | Eleven games: what to take and to leave; eight complaints turned into rules; why ours goes deeper |
| [3. One zoom](31-the-maps/03-one-zoom.md) | Five stops on one wheel, galaxy to one's feet; passing without a cut; where the wheel aims; search; keys, mouse and controller; the menus put right |
| [4. One destination](31-the-maps/04-one-destination.md) | Its legs and what shows each; the whole table, on foot, in a jumper, in a ship too big for the gate; several legs; what is handed to a ship that jumps |
| [5. Marks](31-the-maps/05-marks.md) | One store, places nested; a mark's name and icon; made and seen at every stop; how many; when the land changes; with other players |
| [6. Layers on a world](31-the-maps/06-layers.md) | What our worlds compute; eleven layers and when each is listed; their look and keys; what is taken from the Planet Viewer; their cost |
| [7. What is known; more ideas](31-the-maps/07-known-and-ideas.md) | How a world is learned in five steps; what a planet fully scanned from space tells; the door to build now; fourteen ideas by worth and cost |
| [8. The parts](31-the-maps/08-the-parts.md) | Ten parts and their doors; what one writes to add to each; what must hold; goals of cost; /legal; who builds what |
| [9. The steps](31-the-maps/09-the-steps.md) | MPG, MP0 to MP15: files, checks, hours, what each waits on, which session |
| [10. Choices and sources](31-the-maps/10-choices-and-sources.md) | The owner's six choices and their answers; what could not be settled; sources, and the pages that refused |
| [11. The catalogue of finds](31-the-maps/11-the-catalogue.md) | Added on the owner's word, 2026-12-29: scanning each plant and tree; what the game knows of one already; what a find tells; where finds are listed and how they are kept; what the scanning's plan must settle |

## In short

- **The look is kept; what changes is how the maps hang together.** Today: four tabs over three cameras, and five places where the player's places are kept, none knowing another.
- **One wheel, five stops**: galaxy, star system, world, region, ground. The wheel goes towards what is under the pointer and back the way it came; a trail at the top says where one is and goes back to any stop. A new stop, the region, fills the gap between 6 km and a whole world, on any world. **The tabs stay**, to show where one is and to jump; the zoom is the player's hand alone, never a sudden rush, hardly any snapping.
- **One destination, at any depth**: a system, a body, a spot kept to a centimetre, a place in space beside a body. The game works out the legs from how one travels: walk, dial, through, fly, jump. By the gate the DHD lights the next symbol to press, as it does today, and the corner ticks the address off (on the ring it glows only where the DHD does not work: the owner, 2026-12-31); far from it, the compass gives its bearing and a mark shows at its place; in a jumper the glass takes over; as one comes out of the gate the next leg is already there. Never a path laid on the land.
- **The marks made in a ship are the player's own already** (one file, kept between starts), but seen only from a ship's seat: they become one store, named, with icons, made anywhere and seen at every stop, gathered into counts as one wheels out. Bookmarked systems join it. No mark is ever dropped silently (today the thirty-third on a world drops the oldest).
- **Layers on a world**: eleven, from the map the land is really made from: relief, geology (its crust, its age, how its ground was laid), covers, warmth, rain, water, weather now, life, rugged or gentle, day and seasons. Each with a key in figures; listed only where it shows something. The owner's editor already paints most: its painter moves where the game can read it. Relief has faint lines where one tint meets the next.
- **A planet fully scanned from space** can tell all of that, its sights, where its gate stands, what would harm one there. One door is built now, "what is known of this body", answering "everything" today: scanning later only sets what it answers.
- **What stands on a world is seen at a glance**: the gate and one's ships bright and named on the planet's map, wherever they are, the land's sights by kind around them.
- **The menus**: one list, one card, one corner at every stop, in place of each level's own; search over everything; the whole map by a controller, which today only opens it. What is picked shows a clear summary, as today's card does.
- **A catalogue of finds**: each plant and tree the player will scan one by one, its names, what it is made of, its figures and why it is so, from the numbers it was grown by. The scanning itself is a plan of its own; its place is made here.
- **Modular**: ten parts with doors; a layer, an icon, a way of travelling, a depth of place is a line or a file.
- **Play first**: MPG, an hour or two, puts the gate on the compass as soon as an address is set: the owner's own example, far from the gate. Then MP1 to MP4, the store, the destination, the gate and marks on foot, need no new look and are what the owner's example asks.

## The steps

| | Step | Hours | Waits on |
|---|---|---|---|
| MPG | **The gate on the compass, by itself**: **Done**, 2026-12-29 | 1 to 2 | Nothing |
| MP0 | **Looked at and measured**: **Done**, 2026-12-29 | 4 to 6 | Nothing |
| MP1 | **One store of places**: **Built**, 2026-12-29 | 10 to 14 | MP0 |
| MPS | **What stands on a world**: gate, ships, sights: **built**, 2026-12-29 ([its page](../../rust/docs/systems/what-stands-on-a-world.md)) | 6 to 10 | MP1 |
| MP2 | **One destination, everywhere**: **built**, 2026-12-29 ([its page](../../rust/docs/systems/one-destination.md)) | 12 to 18 | MP1 |
| MPT | **Gates to test on**, in the address book, by a developers' switch: **built**, 2026-12-29 ([its page](../../rust/docs/systems/the-gate-dialled.md)) | 4 to 7 | MP2 |
| MP3 | **By the gate**: **built**, 2026-12-31 | 4 to 8 | MP2 |
| MP4 | **Marks on foot**: **built**, 2027-01-01 ([its page](../../rust/docs/systems/ones-own-places.md)) | 6 to 10 | MP1 |
| MP5 | **One wheel** | 14 to 22 | MP0 |
| MP6 | **The menus put right** | 10 to 16 | MP5 |
| MP7 | **By a controller** | 6 to 10 | MP6 |
| MP8 | **Layers on a world**, geology among them | 18 to 26 | MP0 |
| MP9 | **The region** | 12 to 18 | MP5, MP8 |
| MP10 | **More layers** | 6 to 10 | MP8 |
| MP11 | **Other worlds, small helps** | 7 to 10 | MP1, MP5 |
| MP12 | **The door of knowing** | 6 to 8 | MP8, MP11 |
| MP13 | **For ships too big for the gate** | 4 to 8 | MP2; the jump's own plan |
| MP14 | **With others** | 6 to 10 | MP1; plan 23 |
| MP15 | **Looks** | 8 to 12 | The others |
| MP16 | **The catalogue of finds** | 8 to 12 | MP1, MP12; the scanning's own plan to fill it |

152 to 237 hours; 134 to 207 without the three that wait on other plans (MP13, MP14, MP16). In full: [part 9](31-the-maps/09-the-steps.md).

## The owner's choices

In full, with the other ways: [part 10](31-the-maps/10-choices-and-sources.md).

1. One wheel through five stops. **Yes, the tabs kept** as a visual reference and shortcuts, and the zoom smooth: "no sudden zoom in or out, all controlled by the player, with very limited snapping".
2. Is anything hidden before it is scanned? **"Hide nothing for now, but do the groundwork"** (MP12).
3. What shows a destination on the land, on foot. **The compass, no column of light.**
4. Relief on the map by tint and shade, **"but with faint contour lines too to delimit them"**. On the map alone.
5. Marks: "Why 2000 limit? More if possible, but keep it light on computer": **no limit**, only what is in view being worked on.
6. A session for the maps. **Yes: Game - UI.**

And two things asked for with them: a clear summary of the planet picked, "kind of like right now" ([part 3](31-the-maps/03-one-zoom.md)); each plant and tree scanned, and a place that lists those found ([part 11](31-the-maps/11-the-catalogue.md)). Then, the same day: "POIs should be visible on the planet map too, and objects like Gate and ships need to be highlighted so the user can know where those are just by looking" (step MPS; [part 3](31-the-maps/03-one-zoom.md), "What stands on a world").
