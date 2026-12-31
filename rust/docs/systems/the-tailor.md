# The tailor

## Job

What the person wears, made: flat pieces cut to their measures, sewn, let fall on them; what lies on the cloth; a light mesh and one picture of all the fine cloth has over it. A program of its own, run by hand, never shipped.

**Not its job**: a garment worn, put on another body, drawn ([the person](the-person.md)).

## Owns

- `tailor/src/atlas.rs`
- `tailor/src/bake.rs`
- `tailor/src/body.rs`
- `tailor/src/boots.rs`
- `tailor/src/bound.rs`
- `tailor/src/cap.rs`
- `tailor/src/drape.rs`
- `tailor/src/flat.rs`
- `tailor/src/gear.rs`
- `tailor/src/jacket.rs`
- `tailor/src/look.rs`
- `tailor/src/main.rs`
- `tailor/src/measured.rs`
- `tailor/src/pouch.rs`
- `tailor/src/sewn.rs`
- `tailor/src/sheet.rs`
- `tailor/src/stitched.rs`
- `tailor/src/trousers.rs`
- `tailor/src/uniform.rs`
- `tailor/src/v.rs`
- `tailor/src/vest.rs`
- `tailor/src/whole.rs`
- `tools/garments.mjs`: runs it for him and for her, packs what it writes

**Door**: none: a program. `node tools/garments.mjs [him|her] [folder]`, from `rust/`, in a turn; in the folder go its pictures.

Door sum: `0`

## In and out

In: the looks of `HIM` or `HER` and `body.pack` (`forms::person::made`); how fine, in mm (4.5). Out: `forms/src/person/worn/man.pack`, `man.dots`, `woman.pack`, `woman.dots`; quick pictures of the whole, front, side, back and near (`look.rs`).

## How it is built

1. **Him** (`body.rs`): his body, how far any place is from it (`Far`, a lattice; what a 13 mm ball cannot get into from outside is closed); his measures (`measured.rs`).
2. **Cut flat** (`jacket.rs`, `trousers.rs`, `vest.rs`): each piece an outline in metres, which side is sewn to which; filled with triangles (`flat.rs`), joined (`sewn.rs`).
3. **Let fall** (`drape.rs`, `whole.rs`): laid round him evenly, its seams drawn together, then its weight; three times, finer each time. The jacket twice: as it hangs, and pressed by the vest.
4. **What lies on it** (`uniform.rs`, `stitched.rs`): pockets, flaps, velcro, badges, zips; seams, stitches, puckers. Pouches, straps, belt, holster (`pouch.rs`, `gear.rs`), boots, cap: shapes, no cloth that falls.
5. **Baked** (`atlas.rs`, `bake.rs`): each sheet's place on a picture of 2048 dots a side; at each dot which way the fine cloth looks beside the light mesh, how open it is to the sky, how worn.
6. **Bound** (`bound.rs`): what each corner bends with, which three corners of the skin hold it.

## What is modular

A garment: its file with a `Pattern` (or its shapes), its sheets in `whole.rs`, its name in `main.rs`; then [the person](the-person.md)'s list. A cloth is a `Cloth` (its weight, how it bends). What a sheet is made of is a `Stuff`, which `draw/shaders/clothes.wgsl` weaves.

## What must hold

- Sheets lie apart on the picture (`sheets_lie_apart`), a piece is filled whole (`a_piece_is_filled`), a pouch folds as a box (`a_box_folds`).
- What it writes fits any build, no garment further under the skin than as it was cut: `no_garment_is_under_the_skin`, `the_uniform_goes_on_every_build`.
- `HIM`, `HER` or `body.pack` changed: it is run again.

## Why so

The owner, 2026-12-31, with photographs of the show's uniforms: "we need much more realistic and good looking ones now". Cloth that falls bunches where cloth does. Nobody's model, and no photograph wrapped round him ([the plan](../../../docs/rust-plan/30-the-person/10-the-uniform.md)).

## Cost

About a minute for each of the two. In the game: 260 KB of meshes and 4 MB of picture each.

## State

Since 2026-12-31: the uniform, and the same without its vest and cap. On a slim build the shoulders are a little full; the trousers end in a plain band over the boots, where the show's puff out.
