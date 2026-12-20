# The gate and its DHD made

## Job

The Stargate's own shape and the DHD's, as today's game makes them: the gate's ninth of frame and inner rim with its chevron (drawn nine times round), its symbol ring with a gate's own signs raised on it, a blade of its iris; the DHD's dish, keys, dome, legs and cover, its keys' places, how it is lit, where it stands by its gate, how one stands at it.
**Not its job**: drawing either (phase 6, steps b and c: to come); the gate's machine, what dials and locks ([the gate's machine](the-gates-engine.md)); where the gate stands ([the gate's place](the-gates-place.md)).

## Owns

- `forms/src/gate/mod.rs`
- `forms/src/gate/build.rs`
- `forms/src/gate/layout.rs`
- `forms/src/gate/carving.rs`
- `forms/src/gate/drawn.rs`
- `forms/src/gate/signs.rs`
- `forms/src/gate/triangulate.rs`
- `forms/src/gate/frame.rs`
- `forms/src/gate/maze.rs`
- `forms/src/gate/chevron.rs`
- `forms/src/gate/rim.rs`
- `forms/src/gate/ring.rs`
- `forms/src/gate/blade.rs`
- `forms/tests/gate.rs`
- `forms/src/dhd/mod.rs`
- `forms/src/dhd/layout.rs`
- `forms/src/dhd/shell.rs`
- `forms/src/dhd/head.rs`
- `forms/src/dhd/stand.rs`
- `forms/src/dhd/mesh.rs`
- `forms/src/dhd/symbols.rs`
- `forms/src/dhd/look.rs`
- `forms/src/dhd/place.rs`
- `forms/src/dhd/pose.rs`
- `forms/src/dhd/rise.rs`
- `forms/tests/dhd.rs`

**Door**: `gate`: `sector_mesh`, `ring_mesh` (its signs given: `signs::sign_of` a letter's, `origin_sign` a point of origin's), `blade_mesh`, `blade_edges`, `raise`, `Build`, `Mesh`, `cut_angle`, `past_edge`, `SIGN`, `part`, `moves`, `stone`, `CORNER`, `LINE`, `LIT`; its pieces for the gate's back (`frame`, `chevron`, `maze`, `rim`). `dhd`: `mesh::dhd_mesh` (its keys given: `layout::dhd_keys`, `symbols::dhd_glyphs`), `DhdMesh`, `PART`; `look`, `place`, `pose`, `rise`.

Door sum: `efb98847`

## In and out

In: for the ring, a gate's signs as outlines; for the DHD, its keys' glyphs (a gate's point of origin and address). Out: meshes as today's are kept: corners of nine 32-bit numbers (place, way out, what it is made of, its part, its number), triangles, and for the gate its engraved lines (nine numbers each); the DHD's rules as plain numbers.

## How it is built

Today's `lib/gate3d/` (`mesh.ts`, `layout.ts`, `carving.ts`, `signs.ts`, the stone's numbers of `texture.ts`) and `lib/triangulate.ts`, and `lib/dhd/` (`mesh.ts`, `layout.ts`, `symbols.ts`, `look.ts`, `place.ts`, `pose.ts`, `rise.ts`), moved line for line: every sum in today's order, in doubles, made single only where today's keeps them so. The gate is built in radii by a `Build` that takes faces, plates, bands round the middle and lines; the ring's signs are outlines grown and raised (`raise`), triangulated by ear cutting as today's.

Not moved: which signs a gate's ring bears and its own point of origin's outline (today's shared `ring.ts` and `origin.ts`, 464 lines: `ring_mesh` and `dhd_glyphs` take them given; `rules::glyphs` has ids, letters and slots only); the symbols' pictures (drawn by the browser's own text today); the gate's back (`models/gateBack.ts`), whose pieces are here.

## What is modular

A gate's own ring: other signs given to `ring_mesh`. A DHD's own keys: other glyphs given to `dhd_keys`.

## What must hold

- The gate's nine meshes (its sector, a blade, its pieces as the back calls them, six rings: Earth's, one of a shared point of origin, Abydos's, three of their own) are today's to the bit, corners, triangles and lines: `the_gate_s_meshes_are_today_s`; its forty signs and its measures: `the_ring_s_signs_are_today_s`, `the_gate_s_measures_are_today_s`.
- The DHD's 23 meshes (twenty sets of keys, three covers) are today's to the bit: `the_dhd_s_meshes_are_today_s`; its rules over 334 askings, all but 33 numbers to the bit, those one last place off (V8's sine and ours part there; no single number moved): `the_dhd_s_rules_are_today_s`.

## Why so

To the bit, as the rocks and the trees: the gate is the same gate in both games.

## Cost

A DHD told and made in 3.8 ms; the gate's meshes some milliseconds, once.

## State

Written on 2026-12-20 (phase 6, steps a and c's shapes; ported by two helpers, checked here). Drawn by nothing yet.
