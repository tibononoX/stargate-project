# The DHD drawn

## Job

The DHD where it stands beside its gate, drawn as today's Play in 3D draws it (`tuner/camera/gateWorld.ts` `drawDhd`): its model in the land's light, its keys with this gate's symbols engraved, its dome, its keys' lights as they come on; its shadow.
**Not its job**: its shape ([the gate and its DHD made](the-gate-made.md)); pressing its keys, and what a key pressed does (phase 6, steps c and d: to come); its lights' glow over the picture (the bloom, step e).

## Owns

- `draw/src/dhd.rs`
- `draw/shaders/dhd.wgsl`
- `draw/shaders/pass/dhd_corners.wgsl`
- `draw/shaders/pass/dhd.wgsl`
- `draw/shaders/pass/dhdshade_corners.wgsl`
- `desk/src/dhded.rs`
- `forms/src/dhd/told.rs`
- `forms/src/dhd/told/lights.rs`
- `forms/src/dhd/picture.rs`
- `forms/src/dhd/picture/font.rs`
- `forms/src/dhd/picture/fill.rs`
- `forms/tests/dhd_told.rs`
- `forms/tests/dhd_picture.rs`
- `tools/today/symbols.mjs`

**Door**: `draw::dhd`: `Dhd` (`tell`), `put` (a uniform laid by today's name), `BLOCK`, `SYMBOLS`; `Kept::of` (its model, its symbols' picture, room for its block: made on any thread), `Scene::dhd_given` (to the scene that draws it), `dhd_has`, `dhd_told`, `dhd_cast` (onto one of the suns' maps). `desk::dhded`: `Dhded` (`new`, `beat`, `keys`, `look`, `triangles`). `forms::dhd::told`: `told` and `draws` (`Now`, `Light`, `Foot`, `Ranges`, `Kind`, `Draw`, `Room`, `Sink`, `Table`), `DhdLights` (`step`, `shine`), `Look`, `Spot`, `key_places`, `place_at`, `SPOT`, `put`, `put_whole`, `view`, `strong_of`. `forms::dhd::picture`: `symbol_picture`, `smaller`, `Picture`, `letter_outline`, `letter_turned`, `origin_lines`, `fitted`, `told_box`.

Door sum: `2ddab3df`

## In and out

In: the gate's address and point of origin (which keys it has, which symbol each bears); how its keys and dome stand (`look`: nothing dialled, till the machine says); the eye, the land's light and the light off the ground, its ground's colours (the gate's foot's), the land's height where it stands. Out: one draw of the things' pass, `dhd`; its shadow in the sun's near map.

## How it is built

**What it is told is today's, by today's names** (`forms::dhd::told`): where it is put (4.1 m west and 4.6 m south of the gate, turned 0.35, on its ground), the eye in its head's frame, each key's lights and how far down it is, each key's place, its dome, its light and its shade. Its keys' lights are kept for its life and stepped once a frame (`DhdLights`). Today's second drawing, its lights alone for the bloom (`Kind::Lights`), is told too and drawn by nothing yet.

**Its keys' symbols are one picture** (`forms::dhd::picture`, today's `symbolPicture`): 1024 by 640, eight cells by five of 128, key i in column i mod 8 and row i / 8, a byte a pixel. Today's is written by the browser's canvas in the game's own font; here the font's outlines are read (`font.rs`, its file `picture/sg1-glyphs.ttf`, a copy of `web/src/assets/fonts/sg1-glyphs.ttf`) and filled by a scanline filler (`fill.rs`), each letter turned, fitted and made solid as today's; a gate's own point of origin is its path filled. The card is given every smaller size (`smaller`).

**The program is today's, translated** (from `worlds/places/dhd`), but: where it is put is a whole matrix; it is seen from the eye (today's `u_view` is the view's matrix times where it is put); its own sun's way is in its block, not the frame's. One block (`dh`), written each frame by the uniforms' names.

**Its bronze** (`metal.wgsl` `bronze_`, [the gate's](the-gate-drawn.md)): near black, soft golden brown clouds blown over it, a fine grain; on its keys a third of that, in tones alone, their signs to be read. **Its light** is the jumper's (`metalLit_`; its gloss, the sky that way and the trees round it: [mirrored.wgsl](the-sea-seen.md)), its dome polished: no band painted along its rim or its dish, no side in one flat tone. What it is still told of its light (`u_light`, `u_shade`) is read by nothing.

**Its shadow**: its solid corners into the sun's near map, their depth alone (`dhdshade`), its keys not pressed, as today's.

**Left out when unseen**: with the gate (the same ball, its world, its chart).

## What is modular

Another gate's DHD: `Dhded::new` with its address and point of origin.

## What must hold

- What it is told is what today's tells: 60 drawings on three worlds (keys pressed and lit, the lights stepped, eyes round it, lights, whole and its lights alone), 840 uniforms, 21,420 numbers, to the bit: `the_card_is_told_what_today_s_is` (forms' `dhd_told`).
- Its symbols' picture is today's in its layout, its letters, their turns and their boxes; its edges are near, not equal (another writer of text than Windows's): 2.5 % of pixels over 8 of 255 apart, mean 1.07, none away from an edge: `the_symbols_picture_is_near_today_s`, `the_picture_s_layout`.

## Why so

The font read here, not a picture kept: each gate has its own keys and its own point of origin.

**Not today's, on purpose, since 2026-12-25**: its bronze, from the owner's photographs of a prop (the show's references, tag `DHD: its metal close up`), and its light (the owner: "the way the jumper reflects light isn't the same as the rest"). Its stand has no shade of its dish painted on it: today's darkens its upper half by 0.42 with a crisp edge, at any hour (the owner, the same day: "this weird shadow, darker half that shouldn't be here"); nor on its dish round its keys, nor at its stand's foot (the same day: "Remove both"). Its keys stay brown: the prop's blue, violet and ochre were the owner's "awful" (2026-12-08).

## Cost

One draw of some thousands of triangles; a picture of 0.9 MB with its sizes, made once a gate.

## State

Written on 2026-12-20 (phase 6, step c, its first part). Seen on world 3000 from above: it stands in the grass with its keys' symbols and its red dome, as in today's picture of the ground view. Not yet: its keys pressed (looked at, F), their glow. Eleven letters' fitted size is 1 to 2 px of 128 off today's (their ink found a pixel apart); its smaller sizes' rounding is not compared with a browser's; the symbols are read four times as sharp at a slant, as today's, where the card can.
