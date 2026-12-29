# The maps, 3: one zoom, from the galaxy to one's feet

Part of [the maps made anew](../31-the-maps.md). Marks: **[C]** our code; **[D]** our pages; [M] my judgement; [G] a guess, to be tried.

## The answer

**One wheel, five stops.** The wheel passes through them without a cut: what is under the pointer is what one goes into, and wheeling out goes back the way one came. **The tabs stay at the top** (the owner, 2026-12-29), one for each stop, five with Region's: they show where one is and jump there. The look of each level is kept as it is; what changes is how one passes between them, and where the tools lie.

## The feel of the zoom (the owner, 2026-12-29)

"The zoom must be smooth, no sudden zoom in or out, all controlled by the player, with very limited snapping to avoid uncomfort." So:

- **Nothing zooms by itself.** Every passage, the galaxy's into a system and Region's into the ground too, goes by the wheel's own way: stop the wheel half-way and the view stays there, half one and half the other. Today's movements that run on alone once begun are changed to this.
- **A stop is a stretch, not a station**: the view halts nowhere by itself, and no height pulls it.
- **The one snap**: a pointer within some 12 px [G] of a body, a mark or the gate aims at its middle. It moves where one goes, never how fast.
- **The wheel's steps are eased** over some 0.2 s [G], and add up; the view slows as it stops and never overshoots.
- **The empty stretches.** By notches of 1.25 as today, 700 light years down to a system 100 AU wide is some 58 notches, a system to a world some 52 [sum]: too many. A notch counts for more where there is nothing to see, growing and shrinking gently. How much is found by trying; "Zoom speed" is a slider in the settings, Ctrl goes faster as today.
- **A jump asked for** (a tab, a double click, a word of the trail, Home): to the next stop, a gentle glide of 1 to 2 s [G]; across several stops, the view fades softly from one to the other in place of rushing through all of it. Any touch of the wheel, the mouse or a key takes the view back in hand at once.
- Tried by the owner before MP5 is called done.

## The five stops

| Stop | Across the view | What it shows | What it hides |
|---|---|---|---|
| **Galaxy** | 100,000 light years down to some 700 [C: `galaxy.rs` `INTO`] | The disc, its 24 sectors faintly bordered and named at its edge; the systems one knows; one's marks as counts; the way to the destination | Bodies; names of far systems until one nears (the great ones first) |
| **Star system** | The whole system down to a planet and its moons | Stars, planets, moons, orbits, the clock; marks as a count on a body | What is on a body |
| **World** | 10 down to 1.2 times its width | One body as a ball, or unfolded flat; its layers ([part 6](06-layers.md)); its sights and one's marks, gathered where they crowd; the gate; oneself | Orbits, but its own moons'; the clock's fastest speeds |
| **Region** (new) | 2,000 km down to some 5 km | The ball gone finer as one nears: the land's own finer levels, 30, 7.4, 1.9 and 0.5 km a cell on world 3000 [D: `the-planet-viewer.md`]; every sight and mark by itself, named near the pointer; layers carry on | The rest of the system |
| **Ground** | 6 km down to 150 m, where one is | The game's own view from above, as today | Layers, at first |

- **Region fills today's gap** between 6 km and a whole ball, on any world that has a map, visited or not. It is the Planet Viewer's "nearer" picture [C: `ascended/src/planet/near.rs`: at most 96 of the land's tiles for a view, some 25 ms each beside the frame, 160 kept], laid on the ball, with the game's rule.
- **How soon**: 96 tiles of 25 ms are 2.4 s of work [sum]. The level one coarser, a quarter of the tiles, is shown within 0.3 s; the finest is whole within 1 s on four of the pool's threads, within 2.5 s on one. It takes the threads the pool gives it and no more: the frame's own, and the one left to the rest of the computer (the owner's rule), are not touched.
- **Ground exists only where one stands**: it is the game drawing. Elsewhere the wheel stops at Region's finest, and the corner says why with one icon.
- **"Unfolded"**: the World stop's ball laid flat, twice as wide as high, to see a whole world at once. A switch of two, beside the layers.

## What stands on a world, seen at a glance (the owner, 2026-12-29)

"POIs should be visible on the planet map too, and objects like Gate and ships need to be highlighted so the user can know where those are just by looking." Today the ball has a small mark for the gate, only on the side one sees, and one's own dot; no ship, no sight [C: `system.rs` `paint`, `you`].

| | On the ball and at Region | At the Ground stop |
|---|---|---|
| **Oneself** | The orange dot, as today | As today |
| **The gate** | Its ring and chevrons, bright, with a soft halo, **always the same size on the screen**, its name beside it | The same, kept at the view's edge when out of it, as today |
| **One's ships** | Each by its own outline (jumper, Tel'tak), as bright as the gate, its name beside it: wherever one was left on that world [C: `desk/src/fleet.rs`, `berths.rs` keep that] | The same |
| **Sights** (POIs) | An icon a kind, smaller and quieter, on from the start; its name and its one figure when pointed at, all named at Region | Those near |
| **One's marks** | Their icons ([part 5](05-marks.md)) | Their icons |

- **What matters most is never lost**: when icons crowd, sights and marks are gathered into counts; oneself, the destination, the gate and ships never are. Ships by the gate stand in a row beside it.
- **On the far side of the ball**: the gate and ships show dimmed at its edge, with an arrow the way they lie; a click turns the world to them. Sights there are not drawn.
- **At the Star system stop**: a body that has a gate, or a ship of one's own, wears that small icon beside its name; the galaxy shows the system where a ship was left.
- **Pick any of them** and its card comes: what it is, where, how far; go there. Each kind can be put out by its icon over the list.
- Told by shape, never by colour alone. They are the map's: nothing is added to the view on foot but what [part 4](04-one-destination.md) says.

## Passing from one to the next

| Between | How | Stands |
|---|---|---|
| Galaxy and Star system | The system's point grows into its star, the lists stepping aside | There [D] |
| Star system and World | One movement of one camera | There |
| World and Region | The same camera nears the ball; the finer land comes under it | New |
| Region and Ground | The map's camera and the game's are set on the same place, the same way up, at the same moment of the day; between some 8 and 4 km up [G] one gives way to the other **by the height alone**, so by the wheel (the two cameras' sum is kept in [the backlog](../../backlog/04-from-the-older-sessions.md), "The maps and the menus"; its fixed times are given up) | To build in the Rust game |

**A map never shows a ground arriving** (the owner): the coarser picture stays until the finer one is whole, then gives way in 0.2 s; never a hole, never a square popping in. The world one stands on has its ball made ready 1.2 s after the map opens [D]; a world one flies the pointer towards is asked for as its ball passes 6 px, as today [C: `GROUND_SEEN`].

## Where the wheel aims, and how one goes back

- **Wheel in**: towards what is under the pointer, which stays under it. Over nothing, towards the middle of the view.
- **Wheel out**: back along the way one came. Past a stop's widest, the next stop up.
- **A click** picks, and its card comes. **A second click, or Enter**: the view goes there, as a jump asked for ("The feel of the zoom").
- **Esc**: one stop up; at the stop one opened on, the map shuts.
- **Home**: back to oneself, at the stop that fits where one is.
- **The trail**, at the top left: `Galaxy › Sector 7 › P3X-774 › its third planet › 12.34° N 45.67° E`. Each word goes back to that stop; a word clicked again drops down its sisters (the systems near, the bodies of a system: today's "Bodies" list). **The trail is also how a place is written** ([part 5](05-marks.md)), which is kept far finer than the trail shows it.
- **It opens** on the stop that fits, as today (the owner, 2026-12-25): on foot the ground, flying the world, in space the system. And from a ship's "where to go", on what is in hand there.

## Search, at every stop

One box, at the top right. It finds, in this order: one's marks; the bodies of the system in view; the sights of the world in view (by kind or name); the systems, by name or by glyphs as today. Results in one list that fades at its end, each with its icon and where it is nested; Enter flies to the first.

## Keys, mouse, controller

All of them set in Controls, as the game's other keys are [C: `ui/src/controls.rs`]. Proposed:

| | Mouse and keys | Controller |
|---|---|---|
| Move over the map | Drag; right button or Shift slides | Left stick moves a pointer that leans towards what is near it |
| Turn | Drag (system, world) | Right stick |
| Nearer, farther | Wheel; + and - | Right and left trigger |
| Pick; go there | Click; second click or Enter | A; A again |
| Back a stop; shut | Esc; M | B; View (as today) |
| Sisters; up and down the tree | Arrows | The cross |
| Set as destination | G | X |
| Mark | P | Y |
| Layers; search | L; Ctrl+F or / | Left bumper; right bumper |
| The clock | Space, N | Stick pressed |

A controller's B crouches in play and goes back in a map: no clash, a screen open takes the keys from play [D: `screens.md`].

## The menus put right

The look stays: space behind, no frame nor grid, lines as light, [the gate room's computer](../../UI_STYLE.md) for every panel. One layout for the five stops, in place of each level's own:

| Where | What | Today |
|---|---|---|
| Top middle | **The five tabs**, today's four icons and one for Region: the one in view lit and named, a small light sliding from one to the next as one zooms; a click jumps there | Four tabs |
| Top left | The trail | |
| Top right | Search; layers (an icon of sheets, where a world is in view) | Search inside the Systems list |
| Left | **One list of what is here**: systems, or bodies, or sights and marks; filters as icons over it; fades at its end | "Systems", "Bodies", the ground's panel: three lists, three places |
| Right | **The card of what is picked**: its summary (below), and its acts as icons with their names on hover: go there, mark, into it | Three cards, words on buttons |
| Bottom left | The clock, where bodies move | There |
| Bottom middle | **A scale bar at every stop**, in the right unit: ly, ls, km, m | In the galaxy alone |
| Bottom right | The key of what is drawn (marks, the layer); back over oneself; the hints | There |

- The middle stays clear: nothing is written there but names beside what they name.
- "Here", "Whole galaxy", "Whole system", "Close" go: Home, wheeling out, the trail and Esc do them (the owner had already let the Close buttons go [D: `backlog/04`]).
- **The summary of a planet picked** (the owner, 2026-12-29: "a clear summary of the planet needs to be displayed when selected, kind of like right now"): it comes as soon as one picks it, at any stop, on the right as today. In three parts, read from the top:
  1. **Its name, what it is and where**: "P3X-774's third planet, a cold world of forests, breathable".
  2. **A row of icons with one figure each**: its gate, its air, warmth, gravity, water, life, what would harm one. What it does not have is left out.
  3. **Its figures, every one of today's** (`system.rs` `figures`): from its star, year, day, size, mass, gravity, warmth, air, rings, people, moons, how far. Then what is there of one's own: marks, finds ([part 11](11-the-catalogue.md)).
  Stars, moons and systems have theirs in the same shape.
- "Habitable zone" and "True scale" become two switches under the layers' icon, at the system's stop.
- Explanations behind a "?"; no block of text.
