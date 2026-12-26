# What creeps over the ground and up a gate

## Job

A world's own creeping plant round its gate: over the ground, up the gate's outer ring and the DHD's legs, on the worlds where it would grow; cut for good where the gate's first opening clears it; and in patches over the ground of its woods, its jungles and its swamps. The owner's idea of 2026-12-25; [the plan](../../../docs/rust-plan/22-how-plants-look/08-plants-that-creep.md).
**Not its job**: its leaves and stems as they are painted ([the trees drawn](trees-drawn.md)); which climbers a world's trees carry ([a world's species](a-worlds-species.md)).

## Owns

- `forms/src/climbers/creep/mod.rs`
- `forms/src/climbers/creep/habit.rs`
- `forms/src/climbers/creep/stands.rs`
- `forms/src/climbers/creep/patch.rs`
- `forms/src/climbers/creep/season.rs`
- `forms/src/climbers/creep/traces.rs`
- `world/rules/creepPlaces.wgsl`
- `desk/src/creepers.rs`

**Door**: `forms::climbers::creep`: `Creep` (which climber, how much of it, 0 to 1), `Land` (`places`: where the ground is read), `Where`, `crept` (whole, and as the first opening leaves it), `much_of`; `patch::Patch`, `spread_of`; `world::numbers::creeping`: `creeping`, `patches`, `laid`, `KIND`; `World::creepers`; `creepsHere_`, `creepAt_`, `creepKept_`; `Forest::creep`; `--creepers=0.6` (`0.6,7`: as world 7 has it).

Door sum: `12aced6b`

## In and out

In: the world's seed, the climbers of its trees, its covers at the gate and how far it bears life (`GateFoot::stands`), its ground read on a grid of 0.4 m, where the DHD stands, how far the splash may go (`vortex::own::roomiest`). Out: two models among the trees' (`SLOTS`), one of them stood; made again where another scene draws its gate from now on (its world come back to by ship, a new card: `Creepers::again`), cut as it was.

## How it is built

**Its habit** (`habit.rs`), each world's: how much of it there is (`much_of`: a little under half have none; of the rest anything from a few leaves to all, the more the rarer), at which foot of the gate and from which side, how much climbs and how high, how much lies on the ground and how far it spreads, from none to three spots it came from (more where it is thick), the DHD by itself, what hangs, how the stems wander, its bare patches. **Its leaves** are as long as its kind's on the trees, times a draw of its world's: 6 to 28 cm. **Its colours** (`pigment::crept`) start from that climber's, in its star's pigment: greens from deep to fresh, golden or silvery, its young shoots bronze, pale or bright, or now and then a wine's red; at the gate and over the ground by one rule. **Its year** (`season.rs`, 2026-12-26; the owner: "make sure all vegetation follows seasons WHEN appropriate"): one that sheds (`SHEDS`: a Virginia creeper's sort) is green in summer, crimson in autumn (a twiner gold), on the trees, the ground and the gate alike, its bare stems left in winter, and pale new leaves in spring; the evergreen ones keep their green.

**One skin** (`stands.rs` `Stood`): how far a place is off the ground, the gate's stone and the DHD's legs and dish, rounded where they meet, and which way is out. A stem goes 7 cm a step along it, wavering, brought back onto it: over the ground to a foot of the gate, then up, as what climbs does. Where it may not go (`bare`: the ring that turns, a chevron's face, the DHD's keys) it turns aside or ends.

**Its leaves are painted on flat mats** (the owner, 2026-12-25: "optimize that much more", "cheap flat pictures"): a mat (`Flat`) is three places by three laid over the skin, eight triangles, its middle a little heaped, 0.2 to 0.5 m each way from there; its shader works out from two dozen to some hundreds of leaves on it, whole ones to its rim (`climbMat_`, draw/shaders/climbers.wgsl; the mats' places on their cards are under 0 along: which kind of leaf, how many of them, so that they are as big on every mat). None lies where another does. Over them a few loose cards of the climbers' leaves, and shoots let down from high on the gate.

**Buried** (`lush`, over half of all): from the ground up, never from the top alone. A `mound` at each foot; `wrap`: the gate's edge and frame whole below, thinner where it ends, and mats standing before the ring that turns, clear of it (`touches`), to under half its height. The chevrons are left to be seen (`hides_chevron`; the owner: "chevrons should still see a bit").

**Cut** (`cut`, `spared`): every triangle in the opening from the horizon's plane forward, as wide as the splash and as far, cut at that edge. What hangs ends where it is first cut, all below gone with it, and a mat without its middle or a card without its foot goes whole (`cleared`), as does a mat that laps over none borne by the stone or the ground (`borne`, before the cut too): nothing floats. The whole one is changed for the cut one while the splash hides it, or at once where the gate is seen open already. It stays so till the world is left.

**Which worlds**: those whose woods carry an ivy, a big-leaved climber or a twiner: the one most of its trees have, at the gate among those that live through its winter (`least`: an ivy to 0 °C, one that sheds to any), the gate among woods, jungle or swamp, less in meadows and marshes.

**On the card** it is a tree that stands still: the trees' programs, levels, culling and sun's maps, no program nor block of its own.

**Over the ground** (`patch.rs`, its second step: "it's a really good looking thing that can be used around the biome"): the last kind of small thing, 63, drawn as the world's other own kinds are ([what lies on the ground, drawn](things-drawn.md), `desk::sown::Own::Creeper`): four patches a metre or two wide, each five or six mats, six loose cards and three runners (its woody stems, thin, bent from joint to joint and seen between the leaves: without them it read as fallen leaves), under two hundred triangles, half that at the middle level, the same leaves and colours as at the gate. The rules (`creepPlaces.wgsl`) lay one in each small cell where a pattern of the world's own has it, so that they make floors some metres to some tens of metres wide: how much of the ground by the world's seed (`spread_of`: none on some one in eleven, floors on some; much where its gate is overgrown), in a jungle in its gaps alone, a sixth of its ground at the most, and never an ivy; none on bare rock, dry or steep ground, nor where the winter kills it, `climbCold_`; it takes the place of what small would grow there, a stone stays. It lies as its ground slopes (`sownCreeps`). Far off its picture is lit where the eye meets the ground, not as if it stood there, and is whole or not there (`made/pass_specks.wgsl`): a flat thing's picture is thin, and was a veil of dots.

## What is modular

Another thing to climb: its distance in `Stood::off`, its bare parts in `Stood::bare`.

## What must hold

- It grows on the gate's stone, off what moves and off the keys: `it_grows_on_the_stone_and_off_what_moves`.
- The more there is of it the higher it goes; the same each time; within its triangles: `it_climbs_as_far_as_there_is_much_of_it`.
- Once the gate has opened nothing is left at the horizon nor in the splash's way: `the_gate_s_first_opening_cuts_it`.
- A patch is flat, within its triangles, none like another: `its_patches_are_flat_and_few_triangles`; how many worlds have it over their ground: `so_many_worlds_have_it_over_their_ground`.
- So many worlds wear so much, no two alike: `so_many_gates_wear_so_much`, `no_two_worlds_have_it_alike`.

## Why so

Two models rather than a cut in the shaders: nothing more to work out for each pixel of every tree, and the change is never seen. Mats rather than leaves: grown leaf by leaf the most buried gate took 232,000 triangles.

## Cost

The most buried gate 10,000 triangles near (12,000 at the most over 16 worlds), 5,400 at the middle level, 1,600 far; a little, 1,200. Over the ground of a jungle as thick with it as there is, at 2560 x 1440: 0.9 ms of the land's 11.1 (a floor to the horizon, 1.7 m up; the same looking down on it), half of it its far pictures; nothing on a world that has none.

## State

Built on 2026-12-25, the owner's yes the same day; the ground's patches that evening, seen in three places of world 3000 as five worlds would have them. Seen on world 3000 as a dozen worlds would have it, from before and close to, and dialled to Chulak.
