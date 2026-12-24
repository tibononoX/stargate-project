# A world's species

## Job

What grows on a world, from its seed: each species that fills a kind's place there, all the numbers its trees are grown, meshed and coloured by (today's seeded trees: SEEDED_TREES_PLAN, in the docs at the root of the repository).
**Not its job**: growing one of its trees ([a tree grown](a-tree-grown.md)); which kind grows where, and a world's block of numbers ([a world's numbers](a-worlds-numbers.md)); where a tree stands ([where things stand](where-things-stand.md)).

## Owns

- `forms/src/lib.rs`
- `forms/src/place.rs`
- `forms/src/species.rs`
- `forms/src/climbers/mod.rs`
- `forms/src/builds.rs`
- `forms/src/leaf.rs`
- `forms/src/bark.rs`
- `forms/src/pigment.rs`
- `forms/src/year.rs`
- `forms/src/age.rs`
- `forms/src/names/mod.rs`
- `forms/src/names/trees.rs`
- `forms/tests/names.rs`

**Door**: `place`: `TreeWorld` (`of`, `light`), `TreePlace`, `Mark` (`of`), `Four`; `year`: `YearHere`, `Asks`, `Habit`, `LeafYear` (`of`, `at`), `STEPS`, `through` (a year smooth through its four moments, step by step); `species`: `whole_of`, `Whole` (`told`), `species_of`, `Species`, `Genes` (`step`), `Build`, `Matter`, `Want`, `Sort` (`Ribbed`: a column cactus, `Culms`: a bamboo, [a tree meshed](a-tree-meshed.md)), `Form`, `Ways`, `Size`, `LeafSort`, `seed_in`, `unlike`; `builds`: `Spire`, `Frond`, `Plume`, `Forked`; `leaf`: `Leaf`, `Needles`; `bark`: `Bark`, `BarkSort`; `pigment`: `Colours`, `Guise`, `Shade`, `green_of`, `mosses` (the two on a world's stones); `age`: `Age`, `AGES`, `Aged`, `Whole::at`, `Look`, `Whole::look` (its leaves' tones and how many are on it at a moment of its year); `names`: `named`, `Told`, `Family`, `Trait`, `PLAINEST`, `Name`, `STEMS` (the namer every family names its own by); `names::trees`: `names_of`, `traits_of`, `ENDINGS` (a species' Latin and plain names, the Ascended Editor's Nature Viewer's list).

Door sum: `e4ee9e15`

## In and out

In: a species' seed (`seed_in`: a world's, and its number there), the place it grows in (`TreePlace`: its year's warmth and rain at four moments, its drying, its wind, how open), its world (`TreeWorld`: gravity, air, star), and what its kind asks of it (`Want`). Out: plain values, 64 bits. Any thread; nothing kept.

## How it is built

`Mark::of`: what a world does to all its trees (how high, how stout, how far their boughs reach, how thick their bark, how burnt, mossy or dim). `whole_of`: a few free draws within what the place asks, each rule on its own stream of the seed, so that what is said of a species (`Want`) leaves its other draws as they are; what goes together in real trees goes together here (height and thickness, crown and openness, leaf and rain). In its order: how it stands among others (`Ways`), its outline (a column, an umbrella, a giant, weeping), its trunks, its genes (a crown's first, then what a pine, a bottle, a tuft, a cypress, a spire change of them), whether it sheds, its leaf (`leaf.rs`), its colours in its world's pigment (`pigment.rs`), its bark (`bark.rs`), its leaves' year step by step (`year.rs`, 96 steps). `Whole::at(age)`: what one of its seven ages is grown and meshed by (`age.rs`: its genes, its spire or its tuft, its bark at that age). `species_of` is `whole_of(..).told()`: the few numbers a world's block needs and two species are told apart by.

**What climbs it** (`climbers/mod.rs`, docs/plant-maker-plan/11-vines-and-lianas.md, 18; the door `climbers`: `climbers` (a kind of tree's own by its `Host` and its place), `Climbers`, `Climber` (`of`: a form by its name), `Form`, `FORMS`, `RANGES`, `twining`; `climbers_in`, `Climber::of_in`: the same from a table of ranges told (`Climbing`), as the Ascended Editor saved them): three forms at most in `Matter.climbers`, of nine: lianas, twiners, ivy, shingle climbers, beard lichens, hanging moss, perched rosettes, shelf fungi, aerial roots. Its greens and its year are a tree's of its place. Laid by [a tree meshed](a-tree-meshed.md).

**Its names** (`names/trees.rs`, the web's tree maker's `names.ts`, its lists as they are; told to the namer every family names its own by, `names/mod.rs`, each family in its file from its own genes: grass and the plant maker's next families to come, the plant maker, 2026-12-22): a genus of an invented stem drawn by the world's seed and its kin (its form, its make of leaf), ending as its form's do, and what sets it most apart (`traits_of`, the strongest first: its colours, its leaves, its bark, its build); plainly, that and its form. The first comer of a world's species takes a name, the next of its kin its next trait, its traits all taken, another genus.

## What is modular

A kind of build (a conifer's, a tuft's): `builds.rs`. What a kind may ask: a field of `Want`.

## What must hold

- Of 66 worlds, every species is today's, whole (1,281 of them, each number to its last places) and at each of its seven ages (8,967), where today's answers are at hand (`species.jsonl`, `ages.jsonl`), and as far as a world's numbers need it from the kept ones: `the_plants_of_a_world_are_today_s` (in `world`).

- Every species of a world has its two names, each Latin one its own in its world, of its form's ending and its traits: `every_species_has_its_names`; kin share a genus, each by its own trait: `kin_share_a_genus_each_by_its_own_trait`; however many share a trait or tell none, each is named its own way: `every_one_is_named_its_own_way`.

## Why so

A crate of its own, under `world`: the land asks a species' size for its numbers; growing and meshing its trees, which the land never asks, come here too without the land's crate knowing of them.

A world's column cactus (kind 12) leaves today's game (rust/docs/recipes/leaving-todays-game.md): grown by the ribbed maker where the world has
the cacti's form (`RIBBED_ON`), its reach and foot its own, never old or dead (`APART`); `the_plants_of_a_world_are_today_s` held to a copy of the
Rust's own (`world/tests/given/ours/trees.jsonl`), which differs from today's in kind 12 alone, on worlds 6 and 66 (the plant maker's slice 2).

A monsoon forest's bamboo (kind 18) leaves it too (the plant maker's slice 3, docs/plant-maker-plan/03-bamboo.md): today's Rust stood a reach and a
thickness by hand and drew nothing. Now one of five forms by its seed and its place, a clump a tree, never old nor dead (`APART`), by its own maker
(`forms::flora::culms`, `numbers::bamboo`); in tracts, not sown evenly (`world/rules/bamboo.wgsl`), one in five of the forest's trees over all as
before, so that every other kind keeps its share. On a world with more cloud forest than monsoon forest it is the mountain form, among the cloud
forest's trees, the jungle's and the mild woods' high ones alike (`cloudTreeOf`), and its monsoon forest has none (`own_forms::CLOUDED`, its land's and not its seed's: `trees::forms_on`). A jungle's ridges are asked again
at their own coolness (`trees::cooler_up`) for what only a cloud forest grows, its mossy trees, its tree ferns and that bamboo; all else at its cell's mean.
`the_plants_of_a_world_are_today_s` was held to the Rust's own copy, apart in kinds 12 and 18 alone (it fails since the climate's mending, ticket 46); `trees_and_stones_stand_where_today_s_do` passes as written (99 of 14,149 trees of another kind, all in monsoon forests).

## Cost

[A world's numbers](a-worlds-numbers.md).

## State

2026-12-22: `Sort::Culms`, `Build::Culms` and `Form::Clump`: a bamboo, its genes its own maker's (`flora::culms`), its form by its place's cold, warmth and rain; its plain name a bamboo's, by its culms' colour first (`names/trees.rs`, `traits_of_bamboo`).

Moved here from `world` on 2026-12-20; a species whole, and at its seven ages, since the same day. Its trees are grown by [a tree grown](a-tree-grown.md); meshed by [a tree meshed](a-tree-meshed.md).
