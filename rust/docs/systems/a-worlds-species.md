# A world's species

## Job

What grows on a world, from its seed: each species that fills a kind's place there, all the numbers its trees are grown, meshed and coloured by (today's seeded trees: SEEDED_TREES_PLAN, in the docs at the root of the repository).
**Not its job**: growing one of its trees ([a tree grown](a-tree-grown.md)); which kind grows where, and a world's block of numbers ([a world's numbers](a-worlds-numbers.md)); where a tree stands ([where things stand](where-things-stand.md)).

## Owns

- `forms/src/lib.rs`
- `forms/src/place.rs`
- `forms/src/species.rs`
- `forms/src/builds.rs`
- `forms/src/leaf.rs`
- `forms/src/bark.rs`
- `forms/src/pigment.rs`
- `forms/src/year.rs`
- `forms/src/age.rs`

**Door**: `place`: `TreeWorld` (`of`, `light`), `TreePlace`, `Mark` (`of`), `Four`; `year`: `YearHere`, `Asks`, `Habit`, `LeafYear` (`of`, `at`), `STEPS`; `species`: `whole_of`, `Whole` (`told`), `species_of`, `Species`, `Genes` (`step`), `Build`, `Matter`, `Want`, `Sort` (`Ribbed`: a column cactus, [a tree meshed](a-tree-meshed.md)), `Form`, `Ways`, `Size`, `LeafSort`, `seed_in`, `unlike`; `builds`: `Spire`, `Frond`, `Plume`, `Forked`; `leaf`: `Leaf`, `Needles`; `bark`: `Bark`, `BarkSort`; `pigment`: `Colours`, `Guise`, `Shade`, `green_of`; `age`: `Age`, `AGES`, `Aged`, `Whole::at`, `Look`, `Whole::look` (its leaves' tones and how many are on it at a moment of its year).

Door sum: `a3fa2d69`

## In and out

In: a species' seed (`seed_in`: a world's, and its number there), the place it grows in (`TreePlace`: its year's warmth and rain at four moments, its drying, its wind, how open), its world (`TreeWorld`: gravity, air, star), and what its kind asks of it (`Want`). Out: plain values, 64 bits. Any thread; nothing kept.

## How it is built

`Mark::of`: what a world does to all its trees (how high, how stout, how far their boughs reach, how thick their bark, how burnt, mossy or dim). `whole_of`: a few free draws within what the place asks, each rule on its own stream of the seed, so that what is said of a species (`Want`) leaves its other draws as they are; what goes together in real trees goes together here (height and thickness, crown and openness, leaf and rain). In its order: how it stands among others (`Ways`), its outline (a column, an umbrella, a giant, weeping), its trunks, its genes (a crown's first, then what a pine, a bottle, a tuft, a cypress, a spire change of them), whether it sheds, its leaf (`leaf.rs`), its colours in its world's pigment (`pigment.rs`), its bark (`bark.rs`), its leaves' year step by step (`year.rs`, 96 steps). `Whole::at(age)`: what one of its seven ages is grown and meshed by (`age.rs`: its genes, its spire or its tuft, its bark at that age). `species_of` is `whole_of(..).told()`: the few numbers a world's block needs and two species are told apart by.

## What is modular

A kind of build (a conifer's, a tuft's): `builds.rs`. What a kind may ask: a field of `Want`.

## What must hold

- Of 66 worlds, every species is today's, whole (1,281 of them, each number to its last places) and at each of its seven ages (8,967), where today's answers are at hand (`species.jsonl`, `ages.jsonl`), and as far as a world's numbers need it from the kept ones: `the_plants_of_a_world_are_today_s` (in `world`).

## Why so

A crate of its own, under `world`: the land asks a species' size for its numbers; growing and meshing its trees, which the land never asks, come here too without the land's crate knowing of them.

A world's column cactus (kind 12) leaves today's game (rust/docs/recipes/leaving-todays-game.md): grown by the ribbed maker where the world has
the cacti's form (`RIBBED_ON`), its reach and foot its own, never old or dead (`APART`); `the_plants_of_a_world_are_today_s` held to a copy of the
Rust's own (`world/tests/given/ours/trees.jsonl`), which differs from today's in kind 12 alone, on worlds 6 and 66 (the plant maker's slice 2).

## Cost

[A world's numbers](a-worlds-numbers.md).

## State

Moved here from `world` on 2026-12-20; a species whole, and at its seven ages, since the same day. Its trees are grown by [a tree grown](a-tree-grown.md); meshed by [a tree meshed](a-tree-meshed.md).
