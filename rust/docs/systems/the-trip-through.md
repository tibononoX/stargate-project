# The trip through the gate

## Job

From world to world through the gate: the world an open wormhole leads to is made ahead, unseen; one on foot who goes far enough into the place behind the event horizon is, once that world is ready, in that place behind the gate there, as far aside as one went in, and walks out of its water by oneself. The gates' machine goes with one: the gate there is the same wormhole's other end.
**Not its job**: making a world ahead ([a world flown over](a-world-flown-over.md): `ahead.rs`, `switching.rs`); the gate's machine ([the gate dialled](the-gate-dialled.md)); the tunnel seen meanwhile ([the tunnel between two gates](the-tunnel.md)); the water gone through, and the place behind it ([through the gate's water](through-the-water.md)).

## Owns

- `sim/src/passing.rs`
- `sim/src/flown_through.rs`: a ship flown into the water, and out of it there
- `sim/tests/passing.rs`
- `desk/src/tripping.rs`
- `desk/src/watered.rs`: a ship in the water, going in and coming out
- `desk/src/ending.rs`
- `desk/tests/trip.rs`
- `desk/src/opening.rs`
- `desk/src/remade.rs`
- `desk/tests/opening.rs`

**Door**: `sim::passing`: `goes_through`, `steps_in_behind`, `takes`, `THROUGH`, `TAKES`, `TAKES_ALONE`, `aside`, `steps_out`, `STEPS_OUT`, `close_by`, `CLOSE` (who keeps a gate from shutting by itself), `WIDE`, `DEEP`, `ASIDE`, `BACK`; for the camera, `eye_within`, `eye_held`; `desk::tripping`: `Trip` (`going`, `covers`, `there`, `steps_out`, `gone`, `holds`, `ridden`: the tunnel one is in, `told`: how long it lasts, and when its world was there); `Flown::trip`, `Flown::by_gate`, `Flown::by_the_gate` (from outside); `desk::opening`: `Opening`, `START`; `Flown::open`, `Flown::opening`, `Flown::loading` (how far a world opened has come: made aside, then till its land, trees and light round the eye are in, `QUIET` beats or `LONGEST`), `Flown::settle_anew`, `Flown::hurry` (a wait nobody watches, at the loading screen's pace), `Flown::waited` (all a world is waited for round the eye, each by its name: the one rule of "ready", whoever waits), `Flown::haste`, `Flown::which` (a world opened in place, for the Ascended Editor), `Flown::switches` (how many times it went over to another world: its scene another one from each).

Door sum: `45cd4fb1`

## In and out

In: where the gate's open wormhole leads (`Dialled::leads`), where one on foot is from the gate, the gates' machine's word on who enters (`GateEvent::EnterWormhole`). Out: the world there one's own (`Flown::over_to`), the eye before its gate, the gate there with the machine.

## How it is built

**A ship flown into it** (the owner, 2026-12-28: "make a quick patch to let the jumper cross the stargate"): then: "the actual wormhole trip should start once the jumper is fully passed through the event horizon", "it should go out nose first"): the first end of a ship one is aboard that is through the water within the ring's opening (`goes_in`) puts it in the water (`desk/src/watered.rs`, `Flown::wets`): it is cut there as one on foot is, the place behind the water fills its windows once the eye is past it, and its pilot may back out. All of it through (`is_through`), the ride takes it. It stands still while that lasts, no beat of its flight run; over the world there it is put wholly in the water behind that gate (`flown_out`, `comes_out`, `comes_out_wet`), its middle as far to its own side and as high over the ring's as it went in, and once the white has gone it is carried out nose first, whatever is asked of it, till its tail is clear (`is_out`): its pilot's again. The ships that do not go are left where they are (`Flown::ships_left`, [the Tel'tak's page](the-teltak.md)).

`Flown::trip`, each frame after the ships' worlds: while the gate leads to another seed's world, that world's gate land is asked for (`Made::ahead`), then its sky, land and scene (`Making`). One goes through its water within 2.4 m of its middle, from before it, on foot, once the wormhole is ready (`crossing.rs`), and may step back out until all of one's body is through (0.5 m, `passing::THROUGH`); from there one goes on by oneself, as asked for the same day. It takes one once the eye and one's body are 1.3 m in, or one's body 4.2 m wherever the camera is (`passing::takes`; the owner, 2026-12-25; until then today's rule took one at 0.47 m before it), and the machine says what comes of it: only `Outcome::Travel` takes one; else one is put back out. One comes out as far aside as one went in, but never more than 1.4 m (`passing::ASIDE`); stepping out by oneself and nothing of one's own moving meanwhile are in `beats.rs` (`afoot`), the arrival in `Flown::trip`. Where no way through the galaxy is found the tunnel is a straight one (`Tunnelled::between`). Between two gates nothing of one's own moves, and the tunnel is what is seen (its way: `Galaxy::wormhole_way` between the two worlds' places); the world there is one's own from the tunnel's first frame, unseen (below), and seen once the tunnel is all white, which then goes from over it. There: `over_to` with no ship's body (another system: the worlds held near the one left are let go), one 1.3 m behind its water, facing out, as far to one's right as one went in; the machine kept, seen from the planet there (`Dialled::there`). Then straight out by oneself, whichever way one looks, till 0.7 m before it, 2.6 s at most; the player has no say in it (the owner, 2026-12-25).

**The ride waits for all that world shows** (`rides`; 9c, v: the owner, "it should be able to stretch seamlessly as long as the loading isn't ready"). Its land is made whole aside as soon as it is made (`Ahead::whole`, some 400 MB of the card's), then its pages seen from afar (`Ahead::far_land`), and its woods grown (`Ahead::grow`), from the moment the wormhole opens; the tunnel is worked out meanwhile too, on a job's thread (`Tunnelled::worked_out`). Once one is taken, after the first frame of the tunnel (still the last view, not yet drawn out), that world is gone over to at once, unseen: the tunnel goes on over its scene from the very next frame (`Scene::takes`), and one stands behind its water, unturned, so that what is made is made round that place. All of it is made as in play, a little a beat. Only once nothing is waited for (`Flown::waited`, and the grounds of the moons and planets in its sky, `Skyward`; `QUIET` beats in a row) is the tunnel told so, and its end comes: never by the clock, however long that takes. What a long ride waits for is printed every 10 s, and how long it took.

**What the switch makes in one go is made in parts** (`drawn_yet`, `Part`; 2026-12-25): that world's scene makes its jumper, its trees' looks and its meadow the first time each is told, some 0.6 s in one picture, which the white hid. With no white the lines one is drawn out into stood still: now its land and its gate, its jumper, its trees and what lies among them come one after another, five pictures apart (`APART`), nothing of that world being seen yet.

**The wormhole is a hidden loading screen** (the owner, 2026-12-23). From the step in to the end of the flash (`Trip::covers`) nothing is drawn over it nor taken from the player: `Flown::step` hears nothing, `ui::Here::tunnel` shuts the map and hides the rest, the window keeps the mouse. But Esc's menu and its pages, the ride going on behind them; its Respawn is left out, one being nowhere.

**A world opened in place** (`opening.rs`, the Ascended Editor's Worlds, its phase A3): as the trip's, the world asked made ahead (`Made::ahead`, asked again each beat: one of this system the sky holds beside is the same entry, which it may let go of), then its sky, land and scene (`Making`, its own), the world one is on drawn meanwhile; then `over_to` with no ship's body, its gate's machine if it is a gate's world, the eye at the game's start (12 m south of the gate, 60 m up, 5° down) or at a latitude and longitude as `--at`, flying, the jumper parked again. The game itself never asks for one. Going to another seed's world, by either, asks that system's stars (`Made::stars_of`), the old ones shown till they come.

**The world one is on made again** (`remade.rs`), from what the Ascended Editor saved, read again by a running copy (`Flown::saved_anew`): its grass at once, in its place. Then, on a job's thread, whether anything else of it grows otherwise by it (`Mapped::grows_the_same`: its trees and what climbs them, its cacti, bamboo, bushes, small plants, mushrooms, stones, from the old numbers and from the new); if so, the whole world is made aside as one opened in place is, a second entry of the same world (`Worlds::again`), and gone over to with one where one stands: the eye, the charts what is told on is laid on, who walks, the hour, the gate's machine and the jumper as they were, the loading screen over it till all is in round the eye. A world gone over to since is looked at too: it may have been made ahead before the save.

**The gate there is made ahead too** (`Trip.gate`, `gate_ahead.rs`, 2026-12-25), on a job's thread, as soon as its world is aimed at: made at the switch, it was 25 ms of it.

## What is modular

What is seen between the two gates: a `Tunnelled`, the arrival held till it is all white.

## What must hold

- What the switch makes comes a part at a time, all of it in the end: `what_the_switch_makes_comes_a_part_at_a_time`.
- One goes in from before it only, within its width: `one_goes_through_it_from_before_it_only`; it takes one further in, not at the touch: `it_takes_one_only_further_in`.
- One comes out as far aside, and stops right outside: `one_comes_out_as_far_aside_and_stops_right_outside`.
- The ride goes on while the world there is held back, and ends once all of it is in, none of it still waited for; nothing asked of one is heard till the flash is over: `one_steps_through_the_gate_to_the_world_dialled`.
- Two gates with no way between them have a straight tunnel: `a_way_there_is_not_is_a_straight_tunnel`.
- Nothing is drawn over it but Esc's menu and its pages: `over_the_tunnel_only_esc_s_menu_shows`.
- Half through its water one may step back out; walked on, the open gate takes one to the world dialled, before its gate, the wormhole's other end open there: `one_steps_through_the_gate_to_the_world_dialled`.
- A world opened in place is the one made anew from its seed, its land the same, flying, its night sky its own system's: `a_world_opened_in_place_is_one_made_anew`.
- A thing saved that this world grows: the world made again from it, one still where one stood, its jumper where it was; one it does not grow: nothing made again: `what_else_grows_is_made_again_where_one_stands`.

## Why so

The other world is made while the wormhole is open, not as one steps in: on this machine it is there 1.5 s after one walks 3 m to the gate, where today's page takes some 8 s under its tunnel.

## Cost

- **All of the jobs' threads at a ride, tried and left out** (2027-01-01, 8 cores, an RTX 4060 Ti, 1920 x 1080, nothing kept, twice each, `what_a_ride_takes`): all that world shows is in after 13.1 to 13.4 s in place of 17.5 to 17.6, but one is out of the gate after 19.6 s in place of 20.4 to 20.5, and three times as many of the tunnel's frames are late (84 and 90 over 16.7 ms, in place of 28 and 38).

A second world held while a gate is open outwards (its land, its scene on the card): let go when the gate shuts.

## State

One on foot goes through an open gate to the world dialled, the ride waiting for all that world shows; one's view (one's own eyes, from behind) is kept from world to world. The ends at the gate are today's (by its back, by the wrong end, by the kawoosh: one is put back before the gate, a line printed), with the ripples of a touch. A world opened in place, and the night sky of another system (the Ascended Editor's A3). Not yet: what tells the player of an end on the screen; coming by ship through a gate.
