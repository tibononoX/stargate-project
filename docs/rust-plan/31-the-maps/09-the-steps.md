# The maps, 9: the steps

Part of [the maps made anew](../31-the-maps.md). Small, each played by itself; what serves play first, looks last. Hours are guesses, as "3 to 5". Paths from `rust/`. **Agreed by the owner on 2026-12-29; begun the same day.**

| | Step, and what the player gets | Hours | Waits on | Best placed |
|---|---|---|---|---|
| MPG | **The gate on the compass, by itself.** An address set in the book or the galaxy puts the gate on the compass on foot at once: its bearing and how far. **Done**, 2026-12-29 | 1 to 2 | Nothing | Game - UI |
| MP0 | **Looked at and measured.** Nothing new: every feature of today's maps ticked, pictured and timed | 4 to 6 | Nothing | Game - UI |
| MP1 | **One store of places.** One's marks have names and icons, and are in the map, on the ground and on the world's ball; bookmarked systems are marks too | 10 to 14 | MP0 | Game - UI; Game - Spaceships for its list |
| MPS | **What stands on a world.** On the planet's map, at a glance: the gate and one's ships, bright and named, wherever they are; its sights by kind | 6 to 10 | MP1 | Game - UI; Game - Spaceships for its ships' outlines |
| MP2 | **One destination, everywhere.** **Built**, 2026-12-29. Set anything as where one goes, at any depth; the compass, the ship's glass and the DHD follow it; the corner tells the leg; it lets go on arriving | 12 to 18 | MP1 | Game - UI; Game - Spaceships |
| MPT | **Gates to test on.** **Built**, 2026-12-29. A developers' switch adds to the address book a gate for each biome and each kind of ground, by name. Asked for by the owner, 2026-12-29; before MP3 | 4 to 7 | MP2 | Game - UI |
| MP3 | **By the gate.** **Built**, 2026-12-31. The corner's address ticked off as one dials, beside the DHD's next key, which is lit today; the address glowing on the gate's ring, the next glyph brighter, only where the DHD does not work (the owner, 2026-12-31) | 4 to 8 | MP2 | Game - UI |
| MP4 | **Marks on foot.** **Built**, 2027-01-01. A mark made by looking; marks one chose on the compass; the way back to the gate from anywhere | 6 to 10 | MP1; better after the person's PE4 | Game - UI |
| MP5 | **One wheel.** Five stops, the trail, the wheel towards the pointer and back, down to the ground and up in one movement | 14 to 22 | MP0 | Game - UI |
| MP6 | **The menus put right.** One list, one card, one corner at every stop; search over everything; a scale bar everywhere | 10 to 16 | MP5 | Game - UI |
| MP7 | **By a controller.** All of the map without a mouse | 6 to 10 | MP6 | Game - UI |
| MP8 | **Layers on a world.** Relief, **geology** (its crust, its age, how it was laid), covers, warmth, rain, water over its ball; their keys; the value under the pointer | 18 to 26 | MP0 | Game - UI; Tool - Ascended Editor for its painter |
| MP9 | **The region.** A world's ball goes finer as one nears, anywhere on it, on any world; unfolded flat | 12 to 18 | MP5, MP8 | Game - UI |
| MP10 | **More layers.** The weather now, life, rugged or gentle, day and seasons with the clock | 6 to 10 | MP8 | Game - UI; World - Weather for its map |
| MP11 | **Other worlds, small helps.** Marks on any body and in space beside one, gathered into counts up to the galaxy; the last places; measuring; a place as a line of letters | 7 to 10 | MP1, MP5 | Game - UI |
| MP12 | **The door of knowing.** Nothing new seen: every fact asks what is known; a developers' switch shows a world unknown | 6 to 8 | MP8, MP11 | Game - UI |
| MP13 | **For ships too big for the gate.** A system handed over as where to jump | 4 to 8 | MP2; the jump's own plan | Game - Spaceships |
| MP14 | **With others.** A mark shown to those with one; a ping | 6 to 10 | MP1; [playing together](../23-playing-together.md) | Whoever builds plan 23 |
| MP15 | **Looks.** The galaxy's sectors drawn and named; every passage smoothed; the icons drawn as one set; shown before and after | 8 to 12 | The others | Game - UI |
| MP16 | **The catalogue of finds.** A screen that lists every plant and tree scanned, world by world, each with its page | 8 to 12 | MP1, MP12; the scanning's own plan to fill it | Game - UI |

152 to 237 hours [sum]; without MP13, MP14 and MP16, which wait on other plans, 134 to 207. **Play first**: MPG, in an hour or two, is the owner's own example on foot; MP1 to MP4 are what the owner's example asks (a destination that lights the gate near and points to it far) and need no new look. MP5 to MP7 are the zoom and the menus; MP8 to MP12 the worlds' layers.

## Each step

**MPG. The gate on the compass, by itself.** **Done**, 2026-12-29: `ui/src/map/ground.rs` `on_compass` says it, `Compass::set` tells an address is lit (`desk/src/whereabouts.rs` `compass_of`). While one is, the ground map shows the gate as on the compass and a press there changes nothing; let go, or the dialling over, what one had picked holds again. `ui/src/lib.rs` draws the compass with `mapped.ground.picked`; the address lit is told to the same screens (`book::Book::lit`). The gate is on the compass while either holds.
- Checked by: a test of that; in an open copy, an address set far from the gate: its bearing and how far at once.
- MP2 later puts the leg in hand in its place.

**MP0. Looked at and measured.** **Done**, 2026-12-29: [part 1](01-what-there-is.md#gone-through-in-an-open-copy-mp0) has what was seen, what was not tried and each level's cost; tickets 215 to 220, the first four mended with MP1. An open copy driven through [part 1](01-what-there-is.md)'s fifteen features, each ticked or ticketed; one kept picture a level; the map's cost a level, in a timing turn. The plan's goals of cost are set against those figures.

**MP1. One store of places.** **Built**, 2026-12-29 ([its page](../../../rust/docs/systems/ones-own-places.md)): marks by P on the ground and on a planet's ball, those of the jumper and the bookmarks, in `rust/places.txt`. For MPS: `ui::map::marked::Pin` draws a mark anywhere, `balls::on_disc` finds where a place is on a ball. For MP2: `Marked::picked` is the mark looked at, `go::State::aim` the jumper's own aim, `Ground::picked` the compass's: the three to be made one. `sim/src/places.rs`, `places/store.rs`; `desk/src/placed.rs`; `displays/marks.rs` and `book::Shown::stars` read once and moved; `displays/go.rs` reads the store; `ui/src/map/ground.rs` and `system.rs` draw marks; a mark's card.
- Checked by: tests (a place written and read at every depth, to a centimetre, a star with no gate and a spot in space among them; `marks.txt` and the stars moved with none lost; a file of a later version read and written back whole; 100,000 marks held, none dropped, a world's found at once; a mark added writes one line; a mark set on ground that moved); in an open copy: a mark made in the jumper seen in the map and after a restart.
- In the same change: /legal for the browser's copy.

**MPS. What stands on a world.** **Built**, 2026-12-29 ([its page](../../../rust/docs/systems/what-stands-on-a-world.md)): by [part 3](03-one-zoom.md), the gate, one's ships and the sights on the ground, on a planet's ball, beside a body's name in its system and, for the ships, in the galaxy. `ui/src/map/stands.rs` (how they are drawn, listed, picked), `sights.rs` (a kind's icon), `desk/src/whereabouts/standing.rs` (what the game tells of them). Left: for MP2, "go there" on their cards (`stands::card`), and `Stood::picked`, `Marked::picked`, `go::State::aim`, `Ground::picked` to be made one; for MP5, every sight named at Region; the sights of a world one is not on are not known to the map (`Placed` finds those of one's own world alone).
- Checked by: tests (every ship left on a world is told, none twice; the gate and ships never gathered; those on the far side at the edge); in an open copy: a jumper left on another shore, found on the ball at a look, from both sides; twenty sights on world 3000 with the gate and ships still the first thing seen.

**MP2. One destination.** **Built**, 2026-12-29 ([its page](../../../rust/docs/systems/one-destination.md)). Kept as a line of the store of places; the way worked out each frame by `sim::way`; the book's "Set destination", the ship's list and a click on the gate in the ground's map all set the one. **On foot the compass alone shows it, with no mark in the view**: the owner's answer to the plan's question, over what part 4's table says. Not told yet: how far the legs after the one in hand are on a world one is not on, and the hour there. `sim/src/way.rs`; `desk/src/dialled.rs` (`lit` set by the way), `displays/go.rs` (`aim` from it), `ui/src/map/ground.rs` (`compass`: any place, higher or lower), `desk/src/hinted.rs` (the leg's line); the card's "go there" at every stop. The destination is kept through the gate and between two starts. For MP3: `placed.going.way.first()` is the leg in hand (`Leg::Dial` by the gate), `Dialled::lit_planet` the address lit, `Destined`'s `by_gate` whether one is near; the corner's line is `ui::going::in_corner`. For MP4: `ui::ground::Pointed` is one thing on the compass, and marks one chose are several; `destined::stands_at` says where one is, the map open or not. For MP13: `way` gives `Leg::Jump` with `No::TooBig`, told as no way yet.
- Checked by: a test a row of [part 4](04-one-destination.md)'s table, the legs it must give; in an open copy: a spot on another world set from the galaxy, dialled, and on the compass as one steps out.

**MPT. Gates to test on.** **Built**, 2026-12-29 ([its page](../../../rust/docs/systems/the-gate-dialled.md), "What is modular"): 49 gates, 20 biomes and 29 grounds, by "test gates" in F3's panel. The owner, 2026-12-29: "Can you add in the address book, addresses of stargates for each biomes and ground-type the game has to offer? Mostly for testing purposes, so have it a toggle in the dev mode". A switch in the developers' menu, off at first and kept between two starts; on, the book lists these gates in two groups of their own, by biome (`rules/src/environment/kinds.rs` `BIOMES`) and by ground at the gate (`world/src/numbers/covers.rs` `COVERS`, and `world/src/map/kit.rs` `GroundKind` on dry worlds), named as a player would say it and found by its search; off, the book is as it was. Each is a real gate, dialled and gone through as any other, standing well inside what it is listed for by the game's own placing, a mild place by day before another. No list by hand: a small command finds them and writes the file. What no gate can stand on is left out and told to the owner, the placing never bent for it. `dial "<its name>"` reaches them in a copy driven by orders; Tool - Ascended Editor is told the names.
- Left out, none found among some 1,700 worlds: the beach (biome and ground), the mangrove, the marsh and the swamp forest, all lower or nearer water than a gate is put; fresh and old lava, which gates are kept off. Not looked for: geothermal, undersea, cavern and ice cave, whose worlds have no land of their own yet. The five strange biomes have no plants of their own either: theirs stand among trees, which show their colours and their glow.
- Checked by: a test that says which gates no longer stand on what they are listed for; the book the same with the switch off; in an open copy: the book with it on, one gate of each group dialled and stepped out of.

**MP3. By the gate.** **Built**, 2026-12-31. The address in the corner, each symbol ticked as it is dialled, the next one lit (`ui/src/map/going.rs` `ticked_off`, told by `desk/src/placed/destined.rs` `symbols`); the DHD's next key is lit as before (`forms/src/dhd/look.rs` `look_of`). `desk/src/dialled.rs`, the gate's and the DHD's lamps ([the gate drawn](../../../rust/docs/systems/the-gate-drawn.md), [the DHD drawn](../../../rust/docs/systems/the-dhd-drawn.md)), the jumper's own DHD.
- **The ring is dark beside a DHD that works** (the owner, 2026-12-31, having it told: "have the feature disabled if the DHD is a working one, we'll later add manual ring move to dial it by hand and that highlight will be useful, but if the DHD works there's no need to highlight the gate's symbols, it kills the look"). The glow is built and waits: `forms/src/gate/told/called.rs`, `Gated::on_its_ring`; whoever adds a DHD that does not work sets `Dhded::works` false. With no DHD at all `Dialled::beat` is not run yet (`desk/src/stands.rs`).
- A jumper has no DHD of its own to dial from yet: its keys are to be lit by `Dialled::called` as it comes.
- Checked by: in an open copy, two symbols dialled by hand, ticked off in the corner, the third lit there and on the DHD, the ring dark but for its chevrons. The glow itself, before it was put out: by day and by night from 6 to 110 m, blue, unlike a chevron locked; about a quarter of the ring is under the ground, so a symbol to dial may be hidden there. Not looked at: in fog, for no order brings one.
- **What MP4 needs**: the store keeps marks already (`sim/src/places/store.rs` `Marks`; what the maps are told of them, `ui/src/map/marked.rs` `Places`); the compass shows the destination alone (`Destined::aimed`, `desk/src/placed/destined.rs`), so marks "shown in the view" are to be told beside it; the corner's lines are `ui/src/map/going.rs` `in_corner`.

**MP4. Marks on foot.** **Built**, 2027-01-01, on the owner's word ("Go ahead"), by Game - UI. A key of its own, P, as on the map (`ui/src/controls.rs` `OWN`), and not the use key's: what is marked is a place, not a thing to use.
- **On the compass alone, nothing at their place in the view**: the owner's answer of 2026-12-29 ("Yes, use the compass, no column of light") holds for marks as for the destination, over what this step first said. A mark is put there from its card ("On the compass"), no at first; one just made is on it for 8 s, however many others there are. The eight nearest are shown, the one faced with its name and how far.
- **The way back**: the gate is on the compass whenever one is on foot on its world, more than 25 m from it, fainter than where one goes.
- What stands in the look stops it (a tree within 50 m, a boulder, the gate, the ship within 300 m): `desk/src/placed/on_foot.rs`. In a cave, where he stands is marked. Level over flat land it reaches kilometres (`point::STEPS_ON_FOOT`).
- Not done: a controller's button for it (none is free by the plan's table: Y is the use button on foot); through binoculars (PE7).
- Checked by: a mark made on a far slope lies on it; ten marks shown do not hide the view's middle. Looked at on worlds 104023, 3000 and 3: marks 4 m, 16 m, 2 and 5 km off, in a cave, at the sky ("Nothing to mark there").
- For MP5: the map's levels are `ui/src/map/mod.rs` (`Level`, `Map::shown`), each with its own zoom (`ground.rs` `GROUND_HIGH`, `NOTCH`); a mark's card and the map's P stay as they are at every stop.

**MP5. One wheel.** Ticket 220 with it: no land drawn while the map covers it. `ui/src/map/ladder.rs`; `Level` grows a stop; the passage between Region and Ground by the backlog's recipe (`desk/src/walking.rs` `aloft`, the game's own camera); the trail; the tabs kept, five. **By [the feel of the zoom](03-one-zoom.md#the-feel-of-the-zoom-the-owner-2026-12-29)**: nothing moves but by the player.
- Checked by: tests (the wheel let go anywhere, the view is still within 0.3 s; no frame's zoom greater than its share of the notch; wheeling in then out by as many notches ends where it began; Esc from any stop reaches the one opened on); in an open copy: from the galaxy to one's feet and back, no cut, no ground arriving, by day and under cloud; tried by the owner.
- Risk: the two cameras not agreeing on the light at the passage (both must show the same moment [D: `backlog/04`]).

**MP6. The menus put right.** (Ticket 219, names off the balls and pressed as the ball is: done 2026-12-30, `named.rs`.) `trail.rs`, `list.rs`, `card.rs`, `search.rs` from the three levels' own; by [UI_STYLE](../../UI_STYLE.md). The card's summary of a planet picked, at every stop ([part 3](03-one-zoom.md)), every figure of today's in it.
- Checked by: every act of part 1's list still reachable, each in at most two presses; the "?" texts true; pictures against MP0's.

**MP7. By a controller.** `ui/src/map/` reads the pad as `ui/src/padded.rs` does for the menus.
- Checked by: each act of the menus (MP6) carried out with the mouse unplugged.

**MP8. Layers.** `world/src/map/layers.rs` (taken from `ascended/src/planet/` `coloured`, `Key`), baked by `desk`, read by the ball's program; the layers' dropdown, the key, the value under the pointer; relief's faint lines where its tints meet.
- Checked by: tests (`a_layer_is_listed_only_where_it_shows` over a dry moon, a giant, a living world; the editor and the game give a cell the same colour); looked at on four worlds.
- Geology reads `map/land.rs` `Crust`, `map/craters.rs` `ground_age` and `numbers/grounds.rs` `grounds_of`; the bedrock is one for the world and goes in the key.

**MP9. The region.** `desk/src/maps_near.rs`; the ball's finer picture; "Unfolded".
- Checked by: nearing a place one never visited, on another world: no hole, the coarser land within 0.3 s, the finest within 1 s on four threads and 2.5 s on one [sum]; the card's memory within its goal.

**MP10. More layers.** Lines in `layers.rs`; the weather's map read; the clock moving ice and cloud.
- Checked by: a year run on a world with seasons, its ice seen to come and go.

**MP11. Other worlds, small helps.** Gathering by distance on the screen; counts on bodies and systems.
- Checked by: 300 marks on a world gathered into fewer than 40 icons whole, each found again by nearing.

**MP12. The door of knowing.** `sim/src/known.rs`; the card, the layers' list and the sights ask it.
- Checked by: the developers' switch: a world unknown shows a dot and nothing else; known again, all is back.

**MP16. The catalogue of finds.** [Part 11](11-the-catalogue.md). `sim/src/finds.rs`, `ui/src/finds/`; filled by a developers' order until the scanner is there.
- Checked by: tests (a find written and read; a find's page unchanged after the makers' rules change; 10,000 finds held); in an open copy: twenty finds on two worlds listed by world and by kind, one shown on the map from its page.

**MP13 to MP15**: as their line says; each planned in its own time.

## What the next one needs

As a step ends, this page says, by file and function, what the next begins from.
