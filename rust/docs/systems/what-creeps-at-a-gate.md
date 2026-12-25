# What creeps at a gate

## Job

A world's own creeping plant round its gate: over the ground, up the gate's outer ring and the DHD's legs, on the worlds where it would grow; cut for good where the gate's first opening clears it. The owner's idea of 2026-12-25; [the plan](../../../docs/rust-plan/22-how-plants-look/08-plants-that-creep.md).
**Not its job**: its leaves and stems as they are painted ([the trees drawn](trees-drawn.md)); which climbers a world's trees carry ([a world's species](a-worlds-species.md)).

## Owns

- `forms/src/climbers/creep/mod.rs`
- `forms/src/climbers/creep/habit.rs`
- `forms/src/climbers/creep/stands.rs`
- `desk/src/creepers.rs`

**Door**: `forms::climbers::creep`: `Creep` (which climber, how much of it, 0 to 1), `Land` (`places`: where the ground is read), `Where`, `crept` (whole, and as the first opening leaves it), `much_of`; `world::numbers::creeping::creeping`; `Forest::creep`; `--creepers=0.6` (`0.6,7`: as world 7 has it).

Door sum: `e9388e26`

## In and out

In: the world's seed, the climbers of its trees, its covers at the gate and how far it bears life (`GateFoot::stands`), its ground read on a grid of 0.4 m, where the DHD stands, how far the splash may go (`vortex::own::roomiest`). Out: two models among the trees' (`SLOTS`), one of them stood; made again where another scene draws its gate from now on (its world come back to by ship, a new card: `Creepers::again`), cut as it was.

## How it is built

**Its habit** (`habit.rs`), each world's: how much of it there is (`much_of`: a little under half have none; of the rest anything from a few leaves to all, the more the rarer), at which foot of the gate and from which side, how much climbs and how high, how much lies on the ground and how far it spreads, from none to three spots it came from (more where it is thick), the DHD by itself, what hangs, how the stems wander, its bare patches. **Its leaves** are as long as its kind's on the trees, times a draw of its world's: 6 to 28 cm. **Its colours** (`pigment::crept`) start from that climber's, in its star's pigment: greens from deep to fresh, golden, silvery or a wine's red now and then, its young shoots bronze, pale or bright.

**One skin** (`stands.rs` `Stood`): how far a place is off the ground, the gate's stone and the DHD's legs and dish, rounded where they meet, and which way is out. A stem goes 7 cm a step along it, wavering, brought back onto it: over the ground to a foot of the gate, then up, as what climbs does. Where it may not go (`bare`: the ring that turns, a chevron's face, the DHD's keys) it turns aside or ends.

**Its leaves are painted on flat mats** (the owner, 2026-12-25: "optimize that much more", "cheap flat pictures"): a mat (`Flat`) is three places by three laid over the skin, eight triangles, its middle a little heaped, 0.2 to 0.5 m each way from there; its shader works out from two dozen to some hundreds of leaves on it, whole ones to its rim (`climbMat_`, draw/shaders/climbers.wgsl; the mats' places on their cards are under 0 along: which kind of leaf, how many of them, so that they are as big on every mat). None lies where another does. Over them a few loose cards of the climbers' leaves, and shoots let down from high on the gate.

**Buried** (`lush`, over half of all): from the ground up, never from the top alone. A `mound` at each foot; `wrap`: the gate's edge and frame whole below, thinner where it ends, and mats standing before the ring that turns, clear of it (`touches`), to under half its height. The chevrons are left to be seen (`hides_chevron`; the owner: "chevrons should still see a bit").

**Cut** (`cut`, `spared`): every triangle in the opening from the horizon's plane forward, as wide as the splash and as far, cut at that edge. What hangs ends where it is first cut, all below gone with it, and a mat without its middle or a card without its foot goes whole (`cleared`), as does a mat that laps over none borne by the stone or the ground (`borne`, before the cut too): nothing floats. The whole one is changed for the cut one while the splash hides it, or at once where the gate is seen open already. It stays so till the world is left.

**Which worlds**: those whose woods carry an ivy, a big-leaved climber or a twiner green all year, the gate among woods, jungle or swamp, less in meadows and marshes.

**On the card** it is a tree that stands still: the trees' programs, levels, culling and sun's maps, no program nor block of its own.

## What is modular

Another thing to climb: its distance in `Stood::off`, its bare parts in `Stood::bare`.

## What must hold

- It grows on the gate's stone, off what moves and off the keys: `it_grows_on_the_stone_and_off_what_moves`.
- The more there is of it the higher it goes; the same each time; within its triangles: `it_climbs_as_far_as_there_is_much_of_it`.
- Once the gate has opened nothing is left at the horizon nor in the splash's way: `the_gate_s_first_opening_cuts_it`.
- So many worlds wear so much, no two alike: `so_many_gates_wear_so_much`, `no_two_worlds_have_it_alike`.

## Why so

Two models rather than a cut in the shaders: nothing more to work out for each pixel of every tree, and the change is never seen. Mats rather than leaves: grown leaf by leaf the most buried gate took 232,000 triangles.

## Cost

The most buried gate 10,000 triangles near (12,000 at the most over 16 worlds), 5,400 at the middle level, 1,600 far; a little, 1,200. Not timed yet.

## State

Built on 2026-12-25, the owner's yes the same day. Seen on world 3000 as a dozen worlds would have it, from before and close to, and dialled to Chulak.
