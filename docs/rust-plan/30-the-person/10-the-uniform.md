# 10. The uniform made anew

Part of [the person made anew](../30-the-person.md), in step PE2. Asked by the owner on 2026-12-31, with nine photographs: "Don't follow the old aesthetic for the uniforms, we need much more realistic and
good looking ones now". Until then PE2 kept today's uniform as plain as it was; what was made for it (garments that fit any body, sets, the order `person`) stays, under the new clothes.

## What they are held to

The owner's photographs, in the references' folder under the tag `Uniform` (`scripts/showRef.mjs --find="Uniform"`). What they show:

| | |
|---|---|
| **Jacket** | Olive green ripstop, cut wide; a standing collar with a ribbed, lighter lining, worn open over a black shirt; a zip; two large chest pockets with pointed flaps; a strip of velcro over the left one; a flap pocket on the left sleeve; ribbed cuffs, lighter; the waist gathered in an elastic band |
| **Trousers** | The same green; cargo pockets with bellows and flaps; doubled knees; bloused over the boots |
| **Vest** | Black nylon, matt, over the jacket: pouches with flaps, a zip, broad shoulders |
| **The rest** | A black belt; a holster on the right thigh, two straps; black laced boots; a soft olive cap; round patches on the sleeves |
| **What makes it real** | Folds where the cloth is long or pressed (elbows, over the cuffs and the waist, behind the knees), puckers along the seams, a double stitch, the weave from near; worn edges; soft light, no bands of tone |

Our own drawing of it, never a photograph wrapped round him, nor anybody's model.

## How it is made

`rust/tailor/`, a program of its own that is no part of the game; `node tools/garments.mjs` (from `rust/`, in a turn) runs it and packs what it writes.

1. **Cut flat** from his measures (`measured.rs`): each piece an outline, side by side (`jacket.rs`, `trousers.rs`), filled with triangles (`flat.rs`), its sides sewn to each other (`sewn.rs`).
2. **Let fall on him** (`drape.rs`): the cloth keeps its lengths, bends as cotton or nylon does, stays off him and off itself; three times, finer each time.
3. **What lies on it** (pockets, flaps, velcro, badges: `uniform.rs`), told on the flat piece, in metres; seams, stitches and puckers (`stitched.rs`); pouches, straps, the belt, the holster (`pouch.rs`, `gear.rs`), the boots and the cap (`boots.rs`, `cap.rs`) as sheets of their own.
4. **A light mesh and one picture** of all that the fine cloth has over it (`atlas.rs`, `bake.rs`): which way it looks, how shut in, how worn. The jacket is made twice, alone and pressed by the vest, with one picture for both; what the vest covers for good is left out.
5. **Bound** to the body as every garment (`bound.rs`; `forms/src/person/worn/`), so that it fits any build.
6. **Drawn as cloth** (`draw/shaders/clothes.wgsl`): the picture's folds, the weave worked out from near, a soft light with no bands.

## How it goes

- 2026-12-31: begun, and built the same day. The program sews and packs the whole uniform in a minute each for him and for her, at its finest (4.5 mm). Seen in an open copy: in the Model Viewer from
  ahead, aslant and behind, on a slim, a broad and a tall man and a broad woman; in the game by day, standing, walking and running, and from his own eyes in the Tel'tak's seat. Shown to the owner beside
  their photographs.
- 2027-01-01: its tests pass, and it is handed over. A garment more is a file of `tailor/src/` beside `jacket.rs` and a line of `GARMENTS` (`forms/src/person/worn/mod.rs`):
  [the tailor's page](../../../rust/docs/systems/the-tailor.md).
- Left as they are: his trousers end in a plain band over the boots, where the photographs show them puffing out.
- Its weight: each picture 2048 dots a side, 4 MB in the game's file (8 for the two), some 16 MB on the card. How long it takes to unpack is still to be measured, by whoever sees to the speed.
- With his arms down his shoulders stood out like pads: a sleeve's head goes over from the collar bone to the arm along more of it than his skin does (`bound.rs`, `shouldered`). A slim man's are still
  a little full, his clothes being those cut on the average man.
- git must keep `*.dots` as bytes (`rust/.gitattributes`): taken for text, they lost some.
- The pack on his back is left out: none of the photographs has one.
- What made the folds right, for whoever sews another garment: it is laid round him evenly, never in creases (`Quarter`); what it has too much of begins where it hangs (`slack`); its pieces are kept level
  while the seams close (`Drape::level`); the body it falls on is closed where its parts lie over one another (`Far::closed`); the finest step is where the small folds come from.
