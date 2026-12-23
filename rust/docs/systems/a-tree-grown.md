# A tree grown

## Job

One tree of a species, by its own number, at an age: its wood, joint by joint (where each bends, forks or ends, how thick), as today's game grows it; then what age has taken from it.
**Not its job**: a species' numbers ([a world's species](a-worlds-species.md)); its surface, its leaves, its triangles ([a tree meshed](a-tree-meshed.md)); where it stands ([where things stand](where-things-stand.md)).

## Owns

- `forms/src/grow/mod.rs`
- `forms/src/grow/one.rs`
- `forms/src/grow/crown.rs`
- `forms/src/grow/crown/shrub.rs`
- `forms/src/grow/spire.rs`
- `forms/src/grow/plume.rs`
- `forms/src/grow/aged.rs`
- `forms/src/grow/breaks.rs`
- `forms/src/grow/order.rs`
- `forms/src/grow/sag.rs`
- `forms/tests/grown.rs`
- `forms/tests/sag.rs`

**Door**: `grow::one`: `grown`, `grown_in`, `Grown`; `grow::sag`: `sagged`; `grow`: `Skeleton`, `Joint`, `Props`, `Lies`, `At`, `V3` and its sums (`add`, `sub`, `mul`, `dot`, `cross`, `unit`, `rot`), `outline_at`; `grow::breaks`: `Cut` (`at`, `far`); `grow::shrub`: `Bush` (how one shrub grows), `grow`.

Door sum: `c732485d`

## In and out

In: a species whole (`Whole`), the tree's number in it (0: the species as it is described), its age; for the game, its world's gravity (g, `grown_in`). Out: a `Skeleton` (its joints from its foot, each with its parent, the next on its own line and the shoots that leave there; where it is broken; if it lies, where) and how many tries it took. Any thread; nothing kept; some 50 ms a tree.

## How it is built

`one::grown`: the species' numbers at that age, then this tree's own (so much taller, broader, more bent, by its seed); grown by its build, checked (`stands`), grown again with other draws when the check finds a fault, six times at most; then aged.

- **A crown** (`crown.rs`, Palubicki's way, 2009): its free room is some thousands of points in its outline, kept in cells. Its bare stem first. Then year after year: the room near last year's wood is taken; each bud is given the free points it sees nearest; how much each joint has over it is summed down to the foot, and the tree's vigour shared back up, more to the leader; buds with enough grow by one to five joints, turning to their room, up, and a little at random; each shoot's end shades a widening pyramid under it, and boughs left in the dark fall. In the end boughs alone low on the trunk, and long ones all but bare, go.
- **A shrub** (`crown/shrub.rs`, the Rust game's alone: [a world's bushes](plants-made.md)): a crown's own room, buds, shared vigour and shade, but from the foot and of any size, a mat's as a hazel's: its joints are as long as its room asks, some 500 a shrub. Its stems, one to forty, sprout by the golden angle round its foot over the years, each going its own way (up, out in a vase, arched over, along the ground) till it is in its crown's room, then a bud among the others; some die, lose their tops and stay bare, most live. So many of a year's shoots end, in a flower mostly, and those beside them go on (`forks`): a manzanita's crooks, an elder's forks. Shorn to a slope and leaning to its lee, or bitten level but for the leader that got away. Its skeleton's first joint is nothing, each stem's foot a joint without a parent.
- **A spire** (`spire.rs`): a straight stem, rings of boughs as long as its outline asks there, sagging, their ends turned up, twigs to both sides.
- **A palm, a tree fern** (`plume.rs`): a stem as thick all along, its tuft's place at its end; a **forked tree**: each end divides in two or three, again and again.
- `finished` (`mod.rs`): the living joints alone, their lines eased, each as thick as what it bears asks (the pipe model), a swollen trunk's own shape; what the check reads.
- **Sagging boughs** (`sag.rs`, the Rust game's alone: `grown_in`, by its world's gravity; `grown` is today's, none): a crown's, before age takes any of it. Each joint of a bough turned down about the one before it as a beam bends: the wood it bears beyond, times how far out that hangs, times its length, over its radius to the fourth; half kept, the rest straightened again by the tree; 0.2 rad a joint at most, 0.3 rad a bough from the trunk out. Its trunks and its leader stand; a spire's boughs, a palm's or a tree fern's fronds hang as their builders made them. Joints are moved, never added or taken.
- **Aged** (`aged.rs`): an ancient one loses one to three great boughs and bears dead wood at its top; a dead one loses boughs and twigs by how long it has been dead, then its trunk stands whole, is snapped (its top by it, or hanging), split down its middle, fallen, or a stump. `breaks.rs`: what a break takes off the wood's surface.

Every sum is in today's order and by today's functions (`base::sums`: `power`, `length`): a tree is a long chain of small choices, and one last place may tip one. Today's rounded turn (6.28) is kept (`ROUND`). `order.rs` puts a list in order as the browser's `sort` does, asking the same pairs in the same order: an ancient tree's dying boughs are sorted by a rule that draws from the seed at each asking, so any other way of sorting leaves another tree.

## What is modular

A build: a file here and its arm in `one::grown`. A fate of dead wood: an arm of `Fate` in `aged.rs`.

## What must hold

- 2,891 trees of 1,281 species (each as described; one species in eight at all seven ages, three trees of it) are today's: what each skeleton tells of itself, the sums of its joints and sixteen joints whole, to the last places: `a_species_trees_are_grown_as_today_s`, where today's answers are at hand (`tools/today/answers/main.ts trees`, then `grown`).
- The browser's sort leaves any list in order: `any_list_comes_out_in_order`.
- A broad crown's longest level bough sinks its tip 0.97 m by 1 g as the middle one of 40 (22 of them 0.5 to 1.5 m, none 3 m), 0.47 m by 0.5 g, 1.25 m by 2 g: `a_broad_crown_s_longest_level_bough_sinks_by_its_world_s_gravity`; an upright one 0.12 m: `an_upright_bough_barely_sinks`; its trunk stands, its joints are the same: `its_trunk_stands_as_it_grew_and_its_joints_are_the_same`; a spire, a palm and a tree fern are as they were: `a_spire_a_palm_and_a_tree_fern_are_as_they_were`; the same seed, the same tree, and none by no gravity: `the_same_seed_twice_the_same_tree_and_none_by_no_gravity`; old, dead, fallen and broken ones grow and mesh: `old_dead_fallen_and_broken_trees_still_grow_and_mesh`.

## Why so

Held to today's joint for joint, not to a likeness: the trees' look was tuned by eye on these very skeletons, and any drift would have to be judged tree by tree.

## Cost

Some 50 ms a crown on one thread (measured over the test's 2,891), nearly all of it each bud looking at the free points round it; a spire or a palm far less. As today's. `forms` is built at full speed in tests too (`Cargo.toml`), or its test takes minutes.

## State

Written on 2026-12-20; the shrubs on 2026-12-23. Meshed by [a tree meshed](a-tree-meshed.md); not yet called by the game.
