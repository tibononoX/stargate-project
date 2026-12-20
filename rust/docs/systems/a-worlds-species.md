# A world's species

## Job

What grows on a world, from its seed: each species that fills a kind's place there, all the numbers its trees are grown, meshed and coloured by (today's seeded trees: SEEDED_TREES_PLAN, in the docs at the root of the repository).
**Not its job**: which kind grows where, and a world's block of numbers ([a world's numbers](a-worlds-numbers.md)); where a tree stands ([where things stand](where-things-stand.md)).

## Owns

- `forms/src/lib.rs`
- `forms/src/place.rs`
- `forms/src/species.rs`
- `forms/src/builds.rs`

**Door**: `place`: `TreeWorld` (`of`, `light`), `TreePlace`, `Mark` (`of`), `Asks`, `Habit`, `Four`; `species`: `species_of`, `Species`, `Want`, `Sort`, `Form`, `Ways`, `Size`, `Guise`, `Shade`, `LeafSort`, `BarkSort`, `seed_in`, `unlike`.

Door sum: `ee078a39`

## In and out

In: a species' seed (`seed_in`: a world's, and its number there), the place it grows in (`TreePlace`: its year's warmth and rain at four moments, its drying, its wind, how open), its world (`TreeWorld`: gravity, air, star), and what its kind asks of it (`Want`). Out: plain values, 64 bits. Any thread; nothing kept.

## How it is built

`Mark::of`: what a world does to all its trees (how high, how stout, how far their boughs reach, how thick their bark, how burnt, mossy or dim). `species_of`: a few free draws within what the place asks; what goes together in real trees goes together here (height and thickness, crown and openness, leaf and rain).

## What is modular

A kind of build (a conifer's, a tuft's): `builds.rs`. What a kind may ask: a field of `Want`.

## What must hold

- Of 66 worlds, every species as far as a world's numbers need it is today's: `the_plants_of_a_world_are_today_s` (in `world`).

## Why so

A crate of its own, under `world`: the land asks a species' size for its numbers; growing and meshing its trees, which the land never asks, come here too without the land's crate knowing of them.

## Cost

[A world's numbers](a-worlds-numbers.md).

## State

Moved here from `world` on 2026-12-20, as it was: a species as far as a world's numbers need it. To come, in this order (plan, part 06): all its numbers (its boughs, leaves, bark, colours, its year, its ages), held to `species.jsonl`; its trees grown; meshed.
