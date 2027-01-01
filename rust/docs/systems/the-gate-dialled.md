# The gate dialled

## Job

What the gate one stands at does as its machine says: the worlds one can dial from here and their gates' states stepped by the rules as the clock goes and keys are pressed; what is shown of a state each frame (the ring's turn, the chevrons, the top chevron's parts, the wormhole, the DHD's lights); which part of the DHD is under a point of the view and what pressing it asks; the light the gate gives the land.
**Not its job**: the rules themselves ([the gate's machine](the-gates-engine.md)); drawing ([the gate drawn](the-gate-drawn.md), [the DHD drawn](the-dhd-drawn.md)); how the wormhole opens ([the wormhole opening and closing](the-wormhole-opening.md)).

## Owns

- `desk/src/dialling.rs`
- `desk/src/dialled.rs`
- `desk/src/dhd_hand.rs`
- `desk/src/booked.rs`
- `sim/src/gating.rs`
- `sim/src/gating/motion.rs`
- `sim/src/dhd_use.rs`
- `sim/src/dhd_use/view.rs`
- `sim/src/gate_light.rs`
- `sim/src/gate_light/glow.rs`
- `sim/src/gate_light/seen.rs`
- `sim/tests/gating.rs`
- `sim/tests/dhd_use.rs`
- `sim/tests/gate_light.rs`
- `world/src/tried/mod.rs`
- `world/tests/tried.rs`

**Door**: `sim::gate_light::seen` (what the open gate is seen to give at a moment: `seen`, `Seen`, `CALM`; `Block::as_seen`: its light told so; `flicker`, `PATCHES`: how much its calm light flickers; `Block::with_molten`, `molten_told`, `lava_falls`: the molten rock's in the same block); `dhd_hand::Hand::using` (how the DHD is used now: whether its keys can be pressed); `desk::dialling`: `Dialling` (`new`, `with`: in the book of a player who began on such a world, `gate`, `act`, `tick`, `press`, `activate`, `dial`, `count`, `world`; its last `cues`, heard by [what is heard](what-is-heard.md)), `World` (`of`: a seed's world, canon's or its own; its name, address, point of origin, a gone gate and why, what the game says of it), `HERE`; `desk::dialled`: `Dialled` (`of`: a machine told how long ago it was dialled, `beat`, `press`, `press_part`, `light`, `may_shut`, `shuts_behind`; `lights`, `goes`: the planet one goes to, [told each frame](one-destination.md); `lit_planet`: whether its address is lit on the DHD now), `EVERY`; `desk::booked`: `book_of`, `picked` (the book as the screens show it, each world known by its seed, the route to it); `desk::dhd_hand`: `Hand` (`beat`, `leave`, `frees_mouse`; `book`, `book_key`, `shut_book`: the address book as today's opens and shuts it, `over`: the camera over the dial, `turned`: the view after the mouse; its `pointer`), `Told`, `Pointer`, `view_axes` (the eye's own right, up and back from its yaw, pitch and roll: what the jumper, the kawoosh and the horizon are drawn by, not the moment's `Seen::axes`, the chart's own); `sim::gating`: `Gating` (`step`, `pose`), `Moves`, `gate_now` (`GateNow`), `lock_chevron`, `wormhole_of`, `RingTurn`; `sim::dhd_use`: `part_at`, `part_on`, `pressed`, `used`, the book's places; `sim::gate_light`: `block` (`Lit`, `Block`, `dimmed`, `on_the_ground`, `brighter`, `as_far_as_it_shows`: its chevrons among [the small lamps](the-light-that-falls.md)), `READ_AT`, `DIMMED` (`Dim`), `pool_at`, `shines`, `lamps_now`, `glow`.

Door sum: `b210c9e9`

## In and out

In: the clock, ms; keys pressed; the eye. Out: the gate's `Doing` and its DHD's `Look` each frame (`Dialled::beat`), the wormhole's passage, the 92 numbers of the gate's light.

## How it is built

`Dialling` holds the rules' world of gates and a book of seed worlds (no server yet: `BOOK`, kept to those dialable both ways, a seed's point of origin being a symbol like the others). `Dialled` takes its clock (`When::played`, real ms: [play](play.md)) on each frame and asks `sim::gating` (today's `useGateMoves`, `useRingTransition`, `useWormhole`, `motionAt`) what is shown; `stands.rs` hands that to the gate and the DHD drawn. `desk --dialled=<ms>` dials the book's first world so long before the first frame, a key every `EVERY` ms. The gate's light is written to its block each frame (`Dialled::light`, `Scene::gate_light`), **dimmed from today's by `sim::gate_light::DIMMED`**, the one place it is tuned (the owner, 2026-12-20: much dimmer, overall, no rule for the night). It is told for an eye used to it, the chevrons by their own light apart (`Block::on_the_ground`: what falls on level ground `READ_AT` before the gate; `Block::brighter`), so that by night the ground before it is no longer white (ticket 139): [a moment](a-moment.md). `dhd_use` is today's `dhdUse.ts`; `gate_light` today's `GateWorld.prepare`, `lampsNow`, `poolAt`.

## What is modular

Another book: `Dialling::new`'s seeds. The gates to test on (`world::tried`, 2026-12-29): one for each biome and each kind of ground a gate of the game does stand on, by name ("Biome: tundra", "Ground: bog"), always in the machine, so that `dial "Ground: bog"` reaches one, and in the book and on the galaxy's map while "test gates" is lit in F3's panel (`ui::book::Shown::tried`, `book_of`). They are found by `world/examples/gates_to_test.rs` ([benches and pictures](benches-and-pictures.md)), never named by hand; `world/tests/tried.rs` says which no longer stand on what they are listed for once the land has moved. A strange biome's (fungal, frond, lantern, floaters, spires) stands among trees, which show its colours and its glow by night: none has plants of its own yet. A new cover or biome: its name in `tried/mod.rs`, then found. A server's states in the place of the local machine: `Dialled::beat`'s gate.

## What must hold

- A world of the book dialled opens, its other end dialled to: `a_world_of_the_book_dialled_opens`.
- The world the player began on is in every gate's book (`Dialling::with`, by `start::From::own`; ticket 255): `one_s_own_first_world_is_in_every_book`.
- A gate dialled long ago shows its chevrons, its wormhole and its lit dome: `a_gate_dialled_long_ago_shows_its_chevrons_and_its_wormhole`.
- A gate shuts by itself behind whoever came through, 5 s after he stepped out of it, or as soon after as nobody is within 3 m of its event horizon (`sim::passing::CLOSE`: whoever stays close keeps it open, and whoever is in the place behind its water; nobody at the DHD does: `nobody_at_the_dhd_is_close_to_the_event_horizon`; `SHUTS_BEHIND`, `Dialled::shuts_behind`; the owner, 2026-12-25), not one that another opened: `the_gate_shuts_by_itself_behind_whoever_came_through`. At once on P3W-451, whose gate leads nowhere: `the_black_hole_s_world_strands_whoever_comes`.
- Whoever came through a gate may shut it sooner, by its DHD's dome (`Dialled`'s `came`, `may_shut`; ticket 114); a wormhole another opened stays: `a_part_pressed_asks_its_own_thing_of_the_gate` (sim/tests/dhd_use.rs).
- The use key, on foot within the DHD's reach, presses the key or the dome in the middle of the view: `a_key_looked_down_at_from_beside_it_is_pressed_and_none_from_afar`.
- An address dialled lights its chevrons one after another, its wormhole at the end: `a_dialling_lights_its_chevrons_one_by_one`; an iris shuts and opens little by little: `an_iris_shuts_and_opens_little_by_little`.
- The DHD's use key held is not the same key tapped: `its_key_held_is_not_its_key_tapped`.
- What it lights is lit in the colours of what gives the light: `its_light_is_of_its_sources_colours`.
- What it casts goes with what is seen of it as it opens and shuts, none before its water is there or once it is gone, no jump: `its_light_is_in_step_with_what_is_seen`.
- Its calm water's light flickers a little, in patches, all of it together by less than a tenth; white, it is steady: `its_calm_light_flickers_a_little`.
- By an open gate the chevrons light what is beside them alone: `its_chevrons_are_drowned_by_the_open_gates_light`.

## Why so

The machine is the game: held to today's to the bit (the owner, 2026-12-20).

**The gate's light has its sources' colours** (`gate_light/seen.rs`; the owner, 2026-12-25: "should light up based on the color of the light source, right now it's only white/pale"; its calm water "a bit more bluish tint too"). Today's told the water's blue and the chevrons' orange by the screen's numbers (sRGB) as if they were amounts of light, so brown ground gave them back grey. And the chevrons, 1.5 cd each but told for an eye used to them alone, lit a hull ten metres off as strongly as the water did, orange over blue: by an open gate they light within `BESIDE_IT` of them.

**It is in step with what is seen** (the owner, the same day: "really in synch with the volume and brightness"). It was as strong from the moment the gate began to open, over a second before its water came, and went on rising while the kawoosh fell. Now `seen` tells, moment by moment, how much light the disc and the kawoosh are seen to give against the calm water, and how white it is, as measured on pictures of each moment from before it and from its side (the disc all white: 5.6 times the calm water; the kawoosh 2.85 at 2.2 s). The eye is used to the calm water alone (`Dialled::light`): used to each moment's light, it saw next to nothing of the difference.

**Its calm light flickers** (the owner, 2026-12-25: "should flicker a little bit, following the actual normal ripples and flecks of the event horizon (no need to actually sync it for real)"). The waves today's threw on the land were never drawn here: their picture was all black, so nothing moved and the land before the gate was told dimmer than the disc's light would have it (kept so: it is how bright he knows it). Now a small picture made once holds ripples running every way (`draw/src/gate_waves.rs`), and `shimmer` (`falls/lamps.wgsl`) has them run by the water's own clock: each place brightens and dims at its own moments, by `PATCHES`. All of it together only by `flicker`, a few hundredths: more would make the whole view flicker (docs/LOOK_RULES.md).

## Cost

Sums each frame; no memory asked but the DHD's look (a short list).

## State

Written on 2026-12-20 (phase 6, steps c and d; three ports by helpers, checked here). Keys are pressed with the use key (F): through one's eyes, what is in the middle of the view; tapped beside it from behind him, the camera over the dial and the mouse freed to click its keys and dome; held, the mouse freed where one is, the view following it a little (`dhd_hand.rs`, 2026-12-21; reach told from his feet). The camera over the dial is drawn with the player's width of view, set back to make the dial as big, its middle in the view's (ours has no lens off its middle). The address book (2026-12-21) opens with its key (H) anywhere, by itself over the dial, or with F on the dome of an idle DHD through his eyes; an address picked is where one goes and shuts it: its symbols are lit on the DHD one after the other, not while the gate is open, nor for the rest of a dialling in which a symbol off it was pressed; at rest again, they are lit again as long as one goes there (2026-12-29: until then they were forgotten); Esc clears its search, else shuts it. As today's: its search, its one-way and unreachable filters, its stars and the bookmarked first; not today's players' and canon worlds apart (a book of four worlds). Not yet: the hand's own motion, the hints. The chevrons' light on the land is there, dimmed; with the horizon's own (the default look's, till it is measured); not yet: a server.
