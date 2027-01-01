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
- `rules/src/ring.rs`
- `rules/src/origin/mod.rs`
- `rules/src/origin/stroke.rs`
- `rules/src/origin/kinds.rs`
- `rules/src/origin/stars.rs`
- `rules/src/origin/joined.rs`
- `rules/src/origin/figures.rs`
- `rules/src/origin/pen.rs`
- `rules/src/origin/sky.rs`
- `rules/src/origin/life.rs`
- `rules/src/origin/built.rs`
- `rules/src/origin/signs.rs`
- `rules/src/origin/special.rs`
- `rules/src/origin/places.rs`
- `rules/src/origin/shown.rs`
- `rules/src/origin/crowd.rs`
- `rules/src/origin/seen.rs`
- `rules/src/origin/clean.rs`
- `rules/src/origin/glyphs.rs`
- `rules/tests/origin.rs`
- `forms/examples/origins.rs`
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

**Door**: `gate` (its `lit`: [the displays'](the-jumpers-hud-displays.md)): `sector_mesh`, `side_mesh`, `back_mesh` (`back`: `EDGE_CUTS`, `edge_cut`), `ring_mesh` (its signs: `signs::ring_signs` a gate's, from `sign_of` a letter's and `origin_sign` a point of origin's), `rules::ring` (`ring_of`, `ring_slot_of`, `ring_angle_of`, `origin_key`, `GateSymbols`), `rules::origin` (`origin_of`, `tells_of_its_world`, `by_hand`, `outline_of`, `turned_origin`, `how_alike`, `address_seed`), `blade_mesh`, `blade_edges`, `raise`, `Build`, `Mesh`, `cut_angle`, `past_edge`, `SIGN`, `part`, `moves`, `stone`, `CORNER`, `LINE`, `LIT`, `joined`, `JOINED`; its pieces for the gate's back (`frame`, `chevron`, `maze`, `rim`). `dhd`: `mesh::dhd_mesh` (its keys given: `layout::dhd_keys`, `symbols::dhd_glyphs`), `DhdMesh`, `PART`; `look`, `place`, `pose`, `rise`.

Door sum: `e2dbb6ca`

## In and out

In: for the ring, a gate's signs as outlines; for the DHD, its keys' glyphs (a gate's point of origin and address). Out: meshes as today's are kept: corners of nine 32-bit numbers (place, way out, what it is made of, its part, its number), triangles, and for the gate its engraved lines (nine numbers each); the DHD's rules as plain numbers.

## How it is built

Today's `lib/gate3d/` (`mesh.ts`, `layout.ts`, `carving.ts`, `signs.ts`, the stone's numbers of `texture.ts`) and `lib/triangulate.ts`, and `lib/dhd/` (`mesh.ts`, `layout.ts`, `symbols.ts`, `look.ts`, `place.ts`, `pose.ts`, `rise.ts`), moved line for line: every sum in today's order, in doubles, made single only where today's keeps them so. The gate is built in radii by a `Build` that takes faces, plates, bands round the middle and lines; the ring's signs are outlines grown and raised (`raise`), triangulated by ear cutting as today's.

Which signs a gate's ring bears: `rules::ring`. Its own point of origin: `rules::origin`, a picture of something, drawn from the gate's address by a seeded chance and kept unlike the other signs, any way round (docs/GATE_PLAN.md, "Each gate's own point of origin"). Another figure: a function in `sky`, `life`, `built` or `signs`, drawn with `pen`, and its line in `figures::FIGURES` (which moves every gate's sign). What a world is known for and its picture: `special`, `places`; a show world's picked by hand: a line in `shown::SHOWN`. So a sign is asked for with its gate's address and its world's seed. Not moved: the symbols' pictures (drawn by the browser's own text today); the gate's back (`models/gateBack.ts`), whose pieces are here.

## What is modular

A gate's own ring: other signs given to `ring_mesh`. A DHD's own keys: other glyphs given to `dhd_keys`.

## What must hold

- Its engraved lines as drawn (`joined.rs`): a hole's six pieces go round a circle, a corner stays one, every piece knows what it meets: `engraved_curves_are_smooth_and_meet`.
- A scale is smooth on both sides of its fold, and sharp at it: `a_scale_is_smooth_but_for_its_fold`.
- A ring bears each sign once, its own point of origin the first, each brought to the top by its own angle: `a_ring_bears_each_sign_once_its_own_first`; a gate's own point of origin is drawn from its address, as no other's: `a_point_of_origin_is_its_own_gate_s`; of many, none is like a glyph or a bent cross and few like another's: `many_gates_each_have_their_own_sign`; some one world in four has one of what it is known for: `special_places_tell_of_themselves`; those picked by hand: `the_signs_picked_by_hand_are_drawn`, `p7j_989_has_its_stripes`; the line round its pieces: `pieces_that_meet_have_one_line_round_them`.

## Why so

To the bit, as the rocks and the trees: the gate is the same gate in both games. **But its scales** (`frame.rs` `scale`, the frame's and the rim's small ones), since 2026-12-25: today's are two flat halves parted by a crest of five straight bits; here the crest is one clean bend, a sharp fold hardly worn, and each side of it a smooth slope, as on the replica's photographs (the owner: "these rectangles split in two shouldn't be ridgy"; of a first try as one pillow: "the middle line crossing it isn't sharp anymore like it should").

**Its lines drawn finer than its meshes have them** (`joined`), the meshes staying today's: today's arch of the comb is six straight strokes, each laid by itself, and where two overlapped the light was laid on twice (the owner, 2026-12-25: "less jagged"). Curved is what its builder marked so (half its width below 0) and turns by less than 63 degrees.

## Cost

A DHD told and made in 3.8 ms; the gate's meshes some milliseconds, once.

## State

Written on 2026-12-20 (phase 6, steps a and c's shapes; ported by two helpers, checked here). Drawn by nothing yet.
