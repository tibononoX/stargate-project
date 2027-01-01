# Flying low

## Job

The floor the jumper keeps over in flight mode, laid smooth over the tops of the land and of its woods on its way: small bumps are not felt, a hill and a wood's edge are gone over with no jolt. **Not its job**: how it is pushed ([play](play.md),
`ship`), its stop over the ground from above (`closing_at`); the gate and rocks, which it does not know of; hovering, where one goes between the trunks (`desk::stops`, `sim::struck`).

## Owns

- `sim/src/low.rs`
- `sim/tests/low.rs`

**Door**: `sim::low`: `Floor` (`beat`, `gone`, `climbs_in`, `high`, `climbs`, `push`), `Over`, `Standing`, `HIGH`; kept in `ship::Body::floor`.

Door sum: `9263d419`

## In and out

In, a beat: where the ship is and how it goes, the land's height at any place (the sea's top over it), its height over the ground under it, the top of what stands along any line (`World::stands`; none told, the land alone). Out: how high the floor is there, how fast it climbs and is about to. `ship::flown` keeps the ship
over it by the height flight keeps (`Flight::high`, 7 m), climbs back over it from under, and closes on it from above as on anything that moves. How high it is over that is `Body::over_floor`: near it, the glass warns of no ground ahead
([its displays](the-jumpers-hud-displays.md)).

## How it is built

**What it remembers**. Its way for the 4 s ahead is cut in 14 stretches; each keeps its top: how far on, how high, and where that is from the ship. The land is looked at once as it comes into reach, then moves nearer with the ship
(`gone`), so that a bump goes on counting till it is passed. The way is drawn bending as the ship turns now; a top the way no longer goes over (3 m aside, and 6 % of how far it is) is looked at again, two a beat. All of it is looked at once more at
1.2 s and at 0.5 s: far off the land at hand is coarser than near.

**How it is laid** (`lay`). For each top: the climb that brings the floor over it in time and level there, or still climbing if a higher one stands behind. The most of these is what the floor goes for, in half a second, by a push that comes in
0.2 s: 3 m/s² at the most over flat ground, more by how far the tallest stands over the floor or under it and by how far its climb is from what is asked. Whatever that says, it is pushed as hard as it must to have 5 of its 7 m over any top, and it
comes down no quicker than twice the gentlest arc that clears what is ahead. A top seen as late as 0.7 s before it is climbed to at once, with no push to come in. What it strikes turns its way at once, and what it remembers with it.

**The woods** (the owner, 2026-12-24: "Go over the treetops"). Each stretch also keeps the top of the highest tree along it, 5 m aside at the most, looked at again with it; as the ship turns, that of the trees straight ahead too, since it may stop
turning any time. It is a top from where the stretch begins, beside the land's own (`asks`, once for the land alone, once for the crowns), laid as that is but more calmly, crowns being leaves: never faster than slowing by 8 m/s² brings it level with
them, pushed by 12 m/s² at the most, harder only level with their tips, their trunks being near, by how fast it goes, and never at once. How the land has it climb is added to that. Under the crowns below 25 m/s it lifts out of them at 12 m/s at the
most, pushed by 7 m/s²; from 45 m/s on, as over any crown; between the two, between.

**Speeding up**, it looks as much farther as its speed grows, over the land too, and reckons with the less time it has. The stretches it looked at while it went slowly are short: they are joined (`join`), or their twenty would leave it blind past them.
A long one has its land looked at in two places.

How high they stand (`desk/src/crests.rs`): as a far tile of trees is made ([trees drawn](trees-drawn.md)), the top of the highest on each square of 4 cells (22 m) is kept, a kilobyte a tile, as far as trees are drawn (3 km at the least; it looks 1.8 km
ahead at 440 m/s). A tree not there yet stands for nothing; one that lies counts for nothing.

**How it holds the ship** (`ship::Beat::driven`). The ship is pushed straight up, and up alone, as hard as it takes to go no faster towards its floor than it can stop from (`closing`), or to climb back over it: whatever its nose points at, and however its
path turns with it. From above, by no more than it bears (`Flight::bear`); under its floor, by whatever it takes. What it is asked keeps its own limits.

**The player's choice** (the owner, 2026-12-25: "make the auto ground avoidance an option on by default in the jumper"): `Flight::avoids`, the option "Ground avoidance" among the settings of [its display](the-jumpers-hud-displays.md), a key as one flies (`binds::AVOIDS`, G). Off, no floor is laid and nothing slows it as it closes on the ground: it goes where it points, and what it goes into stops it
([play](play.md), `struck::grounded`); each ship has its own choice (`piloting::Avoids`), on at first for the jumper, off for the Tel'tak (the owner, 2026-12-28: "it shot it right up as soon as it entered flight mode"); turned off where it is on at first, its mode is amber on the HUD, the glass tells when it meets the ground ahead. It keeps off it all the same with nobody at its controls, but a ship left standing still, and while it brings itself in (`beats.rs`). Hovering, it always comes down gently.

**Not at all** over 3 km above the land; anew when flight mode is entered. The web game's flight (`Flight::stiff`) has the older rule: the highest of five places ahead, each beat.

## What is modular

What else must be kept over (a building) is told by `World::stands`; another height kept is `Flight::high`.

## What must hold

- Over bumps of 1 m, at 54, 200 and 30 to 400 m/s, straight on, round and from side to side, its up and down is under 0.8 m/s² in the mean and 3.5 but one beat in a hundred; over hills and ridges, a fifth gentler than today's at the least; the ground is
  never touched: `low_over_rough_ground_it_does_not_jolt`.
- A rise of 20 m seen half a second ahead is cleared, and it is not thrown 40 m over it: `a_rise_seen_late_does_not_throw_it_up`. Braked hard, no rim is hidden by the one before it: `braked_hard_it_sees_each_rim`.
- Its nose pressed down as flight begins, 5 m up, it is not thrown up (10 m/s² at the most over bare land, 25 out of a wood) nor forward; dived at the ground from high up it is caught 5 m over it at the least, by no more than it bears:
  `its_nose_down_it_is_held_up_and_not_thrown`.
- Over woods, their edges, lone trees, on flat land, hills and mountains, at 40 to 430 m/s: never nearer a crown than 2 m, weaving hard, no deeper than its leaves (3 m), and not twice as rough as over the same land bare: `low_over_woods_it_keeps_over_their_crowns`. From among
  their trunks it lifts out in under 6 s, its throttle full in under 4, by no jolt: `it_lifts_out_from_under_the_crowns_calmly`. A tree under a slope's top counts wherever it stands: `a_tree_at_the_foot_of_a_slope_is_not_forgotten`.
- A tree is found from a line that passes near it, over a tile's edge too: `the_highest_tree_on_the_way_is_found`.
- Let go of it goes into the ground, down on it and against a hillside, and is stopped by it, never under it; kept off it, it never strikes it: `let_go_into_the_ground_it_is_stopped_by_it` (`sim/tests/momentum.rs`).
- What it remembers stays where it stands in the world: `a_top_stays_where_it_is`.
- What it flies like otherwise is as it was: `hover_and_flight_change_over_with_no_jolt`.
- No memory asked, it is kept in the ship's body: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`.

## Why so

Five places read afresh each beat forget a bump between two of them, so each one was climbed for five times (ticket 137). A mean of the land ahead was tried on paper: it floats far over a slope, or goes under a ridge. A limit on
the push alone goes into a hill. Coming level over each top is what a pilot does. Held up by all its own ways that point up at all, with no limit on them (today's rule, and this one's first day), it was thrown forward and up with its nose down: 400 m/s² on paper, 180 flown, and a
dive went through its floor (2026-12-24).

## Cost

Nine looks at the land a beat where today's has eleven, at the most eleven in a hard turn; the flight's whole beat 320 to 460 µs over world 3000's land, today's 290 to 520 (2026-12-24, other work beside it).

## State

Built on 2026-12-24. Flown pressed down on the land over the same way as today's rule, the same morning: at some 290 m/s over world 3000 its up and down is 1.7 m/s² in the mean where today's is 5.6, 14 one beat in a hundred where it is 43; at some
350 over world 114, 3.5 and 24 where it is 9.5 and 43 at 280; at 30 m/s, 0.8 and 1.5. At some 150 m/s over world 114 it is no gentler (4.1 for 2.4, but 10 m lower). Turned hard from side to side at 260 m/s, 5.8 in the mean, never under 7.9 m. Not
judged from the seat by the owner yet.

Its woods the same day, over world 114 from its gate, flat out with the nose down: 14 s at 300 to 500 m/s, no tree touched, never nearer than 7 m to a crown; its up and down 5.6 m/s² in the mean, 12.4 at the most (184 before it was held
straight up, on the same way). From 11 m up among trunks 40 m high it lifts out in 3 s, stopped once by one on its way; its beat 350 µs as before.
