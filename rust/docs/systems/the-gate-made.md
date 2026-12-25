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
- `forms/src/gate/joined.rs`
- `forms/src/gate/maze.rs`
- `forms/src/gate/chevron.rs`
- `forms/src/gate/rim.rs`
- `forms/src/gate/ring.rs`
- `forms/src/gate/blade.rs`
- `forms/tests/gate.rs`
- `forms/src/gate/back/mod.rs`
- `forms/src/gate/back/side.rs`
- `forms/src/gate/back/collar.rs`
- `forms/src/gate/back/panel.rs`
- `forms/src/gate/back/carving.rs`
- `forms/tests/gate_back.rs`
- `forms/tests/ring_signs.rs`
- `rules/src/ring.rs`
- `rules/src/origin/mod.rs`
- `rules/src/origin/stroke.rs`
- `rules/src/origin/kinds.rs`
- `rules/src/origin/stars.rs`
- `rules/src/origin/parts.rs`
- `rules/src/origin/seen.rs`
- `rules/src/origin/clean.rs`
- `rules/src/origin/glyphs.rs`
- `rules/tests/origin.rs`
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

**Door**: `gate` (its `lit`: [the displays'](the-jumpers-hud-displays.md)): `sector_mesh`, `side_mesh`, `back_mesh` (`back`: `EDGE_CUTS`, `edge_cut`), `ring_mesh` (its signs: `signs::ring_signs` a gate's, from `sign_of` a letter's and `origin_sign` a point of origin's), `rules::ring` (`ring_of`, `ring_slot_of`, `ring_angle_of`, `origin_key`, `GateSymbols`), `rules::origin` (`origin_of`, `turned_origin`, `address_seed`), `blade_mesh`, `blade_edges`, `raise`, `Build`, `Mesh`, `cut_angle`, `past_edge`, `SIGN`, `part`, `moves`, `stone`, `CORNER`, `LINE`, `LIT`, `joined`, `JOINED`; its pieces for the gate's back (`frame`, `chevron`, `maze`, `rim`). `dhd`: `mesh::dhd_mesh` (its keys given: `layout::dhd_keys`, `symbols::dhd_glyphs`), `DhdMesh`, `PART`; `look`, `place`, `pose`, `rise`.

Door sum: `a6ad8475`

## In and out

In: for the ring, a gate's signs as outlines; for the DHD, its keys' glyphs (a gate's point of origin and address). Out: meshes as today's are kept: corners of nine 32-bit numbers (place, way out, what it is made of, its part, its number), triangles, and for the gate its engraved lines (nine numbers each); the DHD's rules as plain numbers.

## How it is built

Today's `lib/gate3d/` (`mesh.ts`, `layout.ts`, `carving.ts`, `signs.ts`, the stone's numbers of `texture.ts`) and `lib/triangulate.ts`, and `lib/dhd/` (`mesh.ts`, `layout.ts`, `symbols.ts`, `look.ts`, `place.ts`, `pose.ts`, `rise.ts`), moved line for line: every sum in today's order, in doubles, made single only where today's keeps them so. The gate is built in radii by a `Build` that takes faces, plates, bands round the middle and lines; the ring's signs are outlines grown and raised (`raise`), triangulated by ear cutting as today's.

Which signs a gate's ring bears and its own point of origin's outline are today's shared `ring.ts` and `origin.ts` (`rules::ring`, `rules::origin`: a sign drawn from the gate's address by a seeded chance, kept unlike the others and unlike itself turned). Not moved: a point of origin as a path of text (`originPath`); the symbols' pictures (drawn by the browser's own text today); the gate's back (`models/gateBack.ts`), whose pieces are here.

## What is modular

A gate's own ring: other signs given to `ring_mesh`. A DHD's own keys: other glyphs given to `dhd_keys`.

## What must hold

- Its engraved lines as drawn (`joined.rs`): a hole's six pieces go round a circle, a corner stays one, every piece knows what it meets: `engraved_curves_are_smooth_and_meet`.
- A scale is smooth on both sides of its fold, and sharp at it: `a_scale_is_smooth_but_for_its_fold`.
- The gate's nine meshes but its sector (a blade, its pieces as the back calls them, six rings: Earth's, one of a shared point of origin, Abydos's, three of their own) are today's to the bit, corners, triangles and lines: `the_gate_s_meshes_are_today_s`; its forty signs and its measures: `the_ring_s_signs_are_today_s`, `the_gate_s_measures_are_today_s`.
- Which signs a ring bears, their slots and angles, and the origins' keys over 202 gates are today's to the bit, and twenty rings' meshes made through them: `rings_and_points_of_origin_are_today_s`, `the_rings_of_gates_are_today_s`. A point of origin's outline over 4,202 addresses has today's shapes, holes and corners every time; 399 have numbers one to three last places off (1,651 of 151,172, 3.6e-14 at the most: V8's sine and cosine and ours part on some 0.9 % of what they are asked; with V8's own swapped in all were to the bit). None tipped a choice here; one could: `more_points_of_origin_are_today_s`.
- Its side and its back (today's `tuner/models/gateBack.ts`: `side_mesh`, 3,565 triangles and 176 lines; `back_mesh`, 4,070 and 3,278) are today's to the bit, but three of the side's 70,911 corner numbers, 4.7e-14 off: `the_gate_s_side_and_back_are_today_s`.
- The DHD's 23 meshes (twenty sets of keys, three covers) are today's to the bit: `the_dhd_s_meshes_are_today_s`; its rules over 334 askings, all but 33 numbers to the bit, those one last place off (V8's sine and ours part there; no single number moved): `the_dhd_s_rules_are_today_s`.

## Why so

To the bit, as the rocks and the trees: the gate is the same gate in both games. **But its scales** (`frame.rs` `scale`, the frame's and the rim's small ones), since 2026-12-25: today's are two flat halves parted by a crest of five straight bits; here the crest is one clean bend, a sharp fold hardly worn, and each side of it a smooth slope, as on the replica's photographs (the owner: "these rectangles split in two shouldn't be ridgy"; of a first try as one pillow: "the middle line crossing it isn't sharp anymore like it should").

**Its lines drawn finer than its meshes have them** (`joined`), the meshes staying today's: today's arch of the comb is six straight strokes, each laid by itself, and where two overlapped the light was laid on twice (the owner, 2026-12-25: "less jagged"). Curved is what its builder marked so (half its width below 0) and turns by less than 63 degrees.

## Cost

A DHD told and made in 3.8 ms; the gate's meshes some milliseconds, once.

## State

Written on 2026-12-20 (phase 6, steps a and c's shapes; ported by two helpers, checked here). Drawn by nothing yet.
