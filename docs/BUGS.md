# Bugs

What is wrong in the game, and whether it is mended. One line each; its cause, where known, is in the [backlog](BACKLOG.md).

- [ ] an empty box: not mended.
- [x] a ticked box: mended. Under "To confirm" till the owner has seen it right in the game, then under "Done".

**Keeping it** (the owner, 2026-12-16): a bug goes in the day it is seen, with where and when; it is ticked and moved in the commit that mends it; back
to "Not mended" if it is seen again. Only the owner's word moves one to "Done".

## Not mended

**Detail changing in sight** (planned: [DETAIL_PLAN](DETAIL_PLAN.md))
- [ ] The tree line drops on far ridges, and does not follow the trees' real height · *video 1, 3:09*
- [ ] Woods from the air: slim, sparse trees near, and past some 700 m full round crowns, the far trees drawn by groups (world 3000, -41.594, 120.724, 260 m up) · *2026-12-17, since the species of each world*
- [ ] Ponds some 1.5 km wide gone between 25 and 80 km up (a taiga, world 3000, -45.952, -43.094) · *2026-12-16*

**Speed**
- [ ] 40 frames a second in flight, 20 at the worst, the limit being 60 · *video 1, 2:05, 2:22, 3:52*
- [ ] "Preparing the 3D view" for 40 s with its bar already full · *video 1, 0:03*

**Light and looks**
- [ ] Faint straight rays in the sky beside the moon · *video 1, 3:25*
- [ ] Grass by the gate as flat pale triangles in the moonlight · *video 1, 0:46, 0:59*
- [ ] Some trees pale and bright on black ground · *video 1, 2:31*
- [ ] A bluish patch some 200 m wide on the woods round the player, seen from straight above (world 3000, -10.129, -72.659, 450 and 900 m up) · *2026-12-16*
- [ ] Someone standing in the gate's shadow is still lit by the sun · *2026-12-11*
- [ ] On an airless moon by day, the land within some 100 m to 1 km of the eye dark with a sharp edge, rocks seeming to float over it (Rust game, planet-3000-7-2 and planet-3000-3-moon-3, `desk --shot`) · *2026-12-21*
- [ ] A moon's gate placed near a pole, its land dark at every hour (Rust game, planet-3000-7-2 and planet-3000-3-moon-3) · *2026-12-21*
- [ ] Reed beds, cattails, papyrus and mangrove roots drawn by nothing while 36 to 28 px across: their models listed only to 36 px (`lying.rs` `far`), their specks shown only under 28 (`givenWay` has no row for beds; today's `thingsGlsl.ts` l.141 the same); by reading, not seen (Rust and today's game) · *2026-12-22*
- [ ] No lip of soil round the rocks sunk in the Rust game's ground, where today's has one (land 16, `mounds.ts`): the near ground's parallax reads its nearest 96 from a block, `Mounds_`, that the game never fills (`Given::empty`, draw/src/given.rs l.94; filled only from today's written views, l.116); by reading, not seen (Rust game) · *2026-12-22*

**From space and high up** (seen 2026-12-13 and 14, to be looked at again: the light has changed since)
- [ ] A soft yellowish disc on the land right under one, from 1,500 km up (world 3000, -38.256, -98.498); in its light or its air, not in its ground's colour · *2026-12-16*
- [ ] At 220 km the land's relief ends at a line; a black square at the view's edge; pitch black seas · *video 2*
- [ ] From 100 to 20 km the relief is worm-like ridges all of one size · *video 2*
- [ ] From 100 to 20 km shadows are black blurred blobs with stripes · *video 2*
- [ ] 34 to 45 frames a second from 100 km down to 600 m · *video 2*
- [ ] An airless world's land is flat and without relief from 10 km up (world 126) · *2026-12-13*

**The Rust game against today's** (its tests, run with `--release -- --test-threads=1`; the same on f78374c1, before 9b's ranges)
- [ ] Its pieces of land at the 1km view not today's: the sea at -1,437 m where today's is at -1,559 (world `pieces`) · *2026-12-21*
- [ ] The moon view's card told otherwise than today's: its sea and lowest land, how far its levels reach, where its map is read (world `moment`) · *2026-12-21*
- [ ] Covers not today's at over 1 % of places (world 161, 107, 41: lava plains, high ground, ice), and more stands at a seed alone than today's (world `worlds`) · *2026-12-21*
- [ ] The moon view drawn 113 of 255 apart from today's picture, nearly every pixel (planet-3000-3-moon-3, desk `whole`) · *2026-12-21*
- [ ] The suns view drawn 48 of 255 apart from today's picture, every pixel (world 69 at 9 h, 900 m up, desk `whole`) · *2026-12-21*

**The Rust game, found by reading** (by the Ascended Editor's research, 2026-12-22; not seen in play, not run)
- [ ] Through the gate to another system's world (or one opened in place), the night sky stays the first world's: its stars carried over (desk/src/switching.rs:119-122), a seed's stars asked once (desk/src/made.rs:26, 74-81) · *2026-12-22, found by reading*
- [ ] The shadows of what stands, switched off mid-run, would freeze: `Suns::give` returns when off and only ever writes `u_shaded` 1 (world/src/moment/suns.rs:125-134); latent while `--bare` is set at start alone · *2026-12-22, found by reading*
- [ ] The star map's pointing hand never shows: egui's cursor (`set_cursor_icon`, ui/src/map/galaxy.rs:218, system.rs:312) is never read by the window · *2026-12-22, found by reading*
- [ ] Grass far from the gate grows by the gate's climate: its summer, how much colder it is now and its half of the year are read once a world, at the gate (world/src/moment/meadow.rs:22-37, under.rs:59-60), so where one lands far off it may stand in snow or be gone from green ground (Rust game) · *2026-12-22, found by reading (the plant maker's)*

## To confirm

Mended; the owner has yet to see them right in the game.

- [x] The ground gone, pale between the trees, as the jumper comes down low from space (K'Tau, -14.008, 58.507): under 1,000 m its land stayed the last picture made of it from higher up, since 4a85b2ec (2026-12-16) makes one from 700 m up · *the owner, 2026-12-17, mended the same day*
- [x] The jumper's lamps come on bright, then dim · *video 1, 1:01, mended 2026-12-16*
- [x] Powering up changes how the outside is seen · *video 1, 1:11, mended 2026-12-16*
- [x] Bands of colour in the sky · *video 1, 1:35, mended 2026-12-16*
- [x] The pilot seen only when zoomed in · *video 1, 2:06, mended 2026-12-16; not tried high up*
- [x] "MATCHING GROUND SPIN" while braking low over the land · *video 1, 2:25, 3:11, mended 2026-12-16; not tried in flight*
- [x] The night darkens while hovering with the headlight on · *video 1, 4:05, mended 2026-12-16; not tried at that place*
- [x] Cliffs in waves and teeth, their shape jumping: tears in the land, where a river was forgotten · *video 1, 4:02, mended 2026-12-16*
- [x] A jagged wall across a frozen river (world 3000, -2.797, -42.757) · *mended 2026-12-16*
- [x] Two rivers crossing over one another, and not blending where they meet · *picture, mended 2026-12-16*
- [x] A river's bed dry for a stretch, between a stream and the river it becomes (world 3000, -10.129, -72.659) · *picture, mended 2026-12-16*
- [x] Rivers pop: a thin pale band from afar, a wide bed nearer · *video 1, 2:18, mended 2026-12-16*
- [x] Brooks fade out for a stretch where the finest land ends · *2026-12-16, mended the same day*
- [x] The ground's colours and patches are lost on the way up to space · *mended 2026-12-16*
- [x] Grass does not colour the ground past where it is drawn, as the trees do · *mended 2026-12-16*
- [x] A net of wavy snow lines over high country from 1,000 km up · *2026-12-16, mended the same day*
- [x] The ground of thin woods too bright up close, darker past 200 m · *2026-12-16, mended the same day*
- [x] Trees growing in the rivers, and trees along them that are not the biome's · *picture, mended 2026-12-16*
- [x] Arms of a river running aside into the woods and stopping · *sketch, mended 2026-12-16*
- [x] A straight edge in the land's shade from 5 km to 500 m · *video 2, mended 2026-12-14*
- [x] The coolest red dwarfs far too big and bright · *2026-12-06, mended 2026-12-16*

## Done

- [x] The land goes spiky and the ground is drawn wrong as the jumper takes off and starts to fly: the cockpit's lit HUD left its picture on the texture unit (30) the land's maker reads its rivers by since bf895611 (2026-12-16), and the card refused to make each beat's first piece of land, which kept another's heights (WebGL alone: the land's rules are right) · *the owner, 2026-12-17, mended the same day, seen right by the owner the same day*

## The videos

1. The night flight over the rivers, world 3000, 2026-12-16: `debugRun-rivers-ground-night-16-12-26.mkv`.
2. From space to the ground, P3W-451, 2026-12-14.
