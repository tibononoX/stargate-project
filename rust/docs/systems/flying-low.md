# Flying low

## Job

The floor the jumper keeps over in flight mode, laid smooth over the tops of the land on its way: small bumps are not felt, a hill is gone over with no jolt. **Not its job**: how it is pushed ([play](play.md), `ship`), its
stop over the ground from above (`closing_at`), trees and the gate, which it does not know of; hovering.

## Owns

- `sim/src/low.rs`
- `sim/tests/low.rs`

**Door**: `sim::low`: `Floor` (`beat`, `gone`, `climbs_in`, `high`, `climbs`, `push`), `HIGH`; kept in `ship::Body::floor`.

Door sum: `d59c72a5`

## In and out

In, a beat: where the ship is and how it goes, the land's height at any place (the sea's top over it), its height over the ground under it. Out: how high the floor is there, how fast it climbs and is about to. `ship::flown` keeps the ship
over it by the height flight keeps (`Flight::high`, 7 m), climbs back over it from under, and closes on it from above as on anything that moves.

## How it is built

**What it remembers**. Its way for the 4 s ahead is cut in 14 stretches; each keeps its top: how far on, how high, and where that is from the ship. The land is looked at once as it comes into reach, then moves nearer with the ship
(`gone`), so that a bump goes on counting till it is passed. The way is drawn bending as the ship turns now; a top the way no longer goes over (3 m aside, and 6 % of how far it is) is looked at again, two a beat. All of it is looked at once more at
1.2 s and at 0.5 s: far off the land at hand is coarser than near.

**How it is laid** (`lay`). For each top: the climb that brings the floor over it in time and level there, or still climbing if a higher one stands behind. The most of these is what the floor goes for, in half a second, by a push that comes in
0.2 s: 3 m/s² at the most over flat ground, more by how far the tallest stands over the floor or under it and by how far its climb is from what is asked. Whatever that says, it is pushed as hard as it must to have 5 of its 7 m over any top, and it
comes down no quicker than twice the gentlest arc that clears what is ahead. A top seen as late as 0.7 s before it is climbed to at once, with no push to come in. What it strikes turns its way at once, and what it remembers with it.

**Not at all** over 3 km above the land; anew when flight mode is entered. The web game's flight (`Flight::stiff`) has the older rule: the highest of five places ahead, each beat.

## What is modular

What else must be kept over (a tree's top, a gate) is a higher land given to `beat`; another height kept is `Flight::high`.

## What must hold

- Over bumps of 1 m, at 54, 200 and 30 to 400 m/s, straight on, round and from side to side, its up and down is under 0.8 m/s² in the mean and 3.5 but one beat in a hundred; over hills and ridges, a fifth gentler than today's at the least; the ground is
  never touched: `low_over_rough_ground_it_does_not_jolt`.
- A rise of 20 m seen half a second ahead is cleared, and it is not thrown 40 m over it: `a_rise_seen_late_does_not_throw_it_up`. Braked hard, no rim is hidden by the one before it: `braked_hard_it_sees_each_rim`.
- What it remembers stays where it stands in the world: `a_top_stays_where_it_is`.
- What it flies like otherwise is as it was: `it_flies_as_today`, `hover_and_flight_change_over_with_no_jolt`.
- No memory asked, it is kept in the ship's body: `a_frame_at_the_jumper_s_controls_asks_for_no_memory`.

## Why so

Five places read afresh each beat forget a bump between two of them, so each one was climbed for five times (ticket 137). A mean of the land ahead was tried on paper: it floats far over a slope, or goes under a ridge. A limit on
the push alone goes into a hill. Coming level over each top is what a pilot does.

## Cost

Nine looks at the land a beat where today's has eleven, at the most eleven in a hard turn; the flight's whole beat 320 to 460 µs over world 3000's land, today's 290 to 520 (2026-12-24, other work beside it).

## State

Built on 2026-12-24. Flown pressed down on the land over the same way as today's rule, the same morning: at some 290 m/s over world 3000 its up and down is 1.7 m/s² in the mean where today's is 5.6, 14 one beat in a hundred where it is 43; at some
350 over world 114, 3.5 and 24 where it is 9.5 and 43 at 280; at 30 m/s, 0.8 and 1.5. At some 150 m/s over world 114 it is no gentler (4.1 for 2.4, but 10 m lower). Turned hard from side to side at 260 m/s, 5.8 in the mean, never under 7.9 m. Not
judged from the seat by the owner yet. It knows nothing of trees: pressed down in a wood it goes among their trunks, which stop it.
