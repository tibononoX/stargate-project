# What creeps at a gate

## Job

A world's own creeping plant round its gate: over the ground, up the gate's outer ring and the DHD's legs, on the worlds where it would grow; cut for good where the gate's first opening clears it. The owner's idea of 2026-12-25; [the plan](../../../docs/rust-plan/22-how-plants-look/08-plants-that-creep.md).
**Not its job**: its leaves and stems as they are painted ([the trees drawn](trees-drawn.md)); which climbers a world's trees carry ([a world's species](a-worlds-species.md)).

## Owns

- `forms/src/climbers/creep/mod.rs`
- `forms/src/climbers/creep/stands.rs`
- `world/src/numbers/creeping.rs`
- `desk/src/creepers.rs`

**Door**: `forms::climbers::creep`: `Creep` (which climber, how much of it, 0 to 1), `Land` (`places`: where the ground is read), `Where`, `crept` (whole, and as the first opening leaves it), `much_of`; `world::numbers::creeping::creeping`; `Forest::creep`; `--creepers=0.6`.

Door sum: `215e6397`

## In and out

In: the world's seed, the climbers of its trees, its covers at the gate and how far it bears life (`GateFoot::stands`), its ground read on a grid of 0.4 m, where the DHD stands, how far the splash may go (`vortex::own::roomiest`). Out: two models among the trees' (`SLOTS`), one of them stood.

## How it is built

**One skin** (`stands.rs` `Stood`): how far a place is off the ground, the gate's stone and the DHD's legs and dish, rounded where they meet, and which way is out. A stem goes 7 cm a step along it, wavering, brought back onto it: over the ground to a foot of the gate, then up, as what climbs does. Where it may not go (`bare`: the ring that turns, a chevron's face, the DHD's keys) it turns aside or ends; by a chevron it keeps to the middle of the gate's edge.

**Its leaves** are the climbers' cards, no more than three to a place of 13 cm, down what is upright, half risen from the ground; none whose tip would lie before a chevron. Shoots hang from high on the gate, before it and behind.

**Cut** (`cut`, `spared`): every triangle in the opening from the horizon's plane forward, as wide as the splash and as far, cut at that edge. The whole one is changed for the cut one while the splash hides it, or at once where the gate is seen open already. It stays so till the world is left.

**Which worlds**: those whose woods carry an ivy, a big-leaved climber or a twiner green all year, the gate among woods, jungle or swamp, less in meadows and marshes. Of them half are bare, three in ten wear a little, three in twenty much, one in twenty is overgrown.

**On the card** it is a tree that stands still: the trees' programs, levels, culling and sun's maps, no program nor block of its own.

## What is modular

Another thing to climb: its distance in `Stood::off`, its bare parts in `Stood::bare`.

## What must hold

- It grows on the gate's stone, off what moves and off the keys: `it_grows_on_the_stone_and_off_what_moves`.
- The more there is of it the higher it goes; the same each time; within its triangles: `it_climbs_as_far_as_there_is_much_of_it`.
- Once the gate has opened nothing is left at the horizon nor in the splash's way: `the_gate_s_first_opening_cuts_it`.
- So many worlds wear so much: `so_many_gates_wear_so_much`.

## Why so

Two models rather than a cut in the shaders: nothing more to work out for each pixel of every tree, and the change is never seen.

## Cost

Overgrown, 39,000 triangles near, 17,000 at the middle level, 2,500 far; a little, 1,800. Not timed yet.

## State

Built on 2026-12-25. Seen on world 3000 at 0.28, 0.6 and 1, from before and behind, and dialled to Chulak. Waits for the owner's yes.
