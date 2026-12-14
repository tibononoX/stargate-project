# Flying the puddle jumper: first, walking into it (Play in 3D, `web/src/tuner/camera/`, `web/src/tuner/ships/`)

Asked for by the owner on 2026-12-14: "From another branch, I want to start working on making the jumper fly." Asked what flying covers (where, the
flight model, the controls, the camera): "We need to start from scratch for flight dynamics etc. We need a test world for this, so find one, where we can
spawn on a flat terrain with little to no trees around. The jumper will need accurate physics, openable doors when looking at them and make you go through
its interior to sit on the left pilot seat. Let's do this first, for now". So the first phases are the ship in Play in 3D, solid, its doors and its seat;
flying comes after, from scratch, asked about again when we come to it. One phase at a time, each on the owner's OK.

## The test world: 18

Eighty worlds' land measured round their gates (from 20 to 200 m out: the height spread and the climate's tree share, `land.ts` `groundAt`, `woodedAt`;
the script outside the repo). Two were offered: 42, a desert, the flattest (0.57 m over a 40 m square), and 18, grassy plains, 1.26 m over it (1.8°), no
tree share anywhere within 200 m of its gate, 1.1 g, 1.7 bar, 22 % oxygen. The owner chose 18. Its flattest place for the ship (9 by 15 m, the ramp down),
clear of the gate, the DHD and where the kawoosh comes out: chart x 16, z 16, 23 m from the gate, within 14 cm. Opened at `?seed=18&jumper` (by every gate since: "By every gate" below): the jumper
parked there, its nose along the chart (square to it, so that what is solid in it is square to the walker's), the player starting by its ramp.

## Phase 1: the jumper standing in Play in 3D

- Drawn by its own renderer (`glShip.ts` `ShipRenderer`) in the trial's context, as a part of its scene: no clearing, no grass of its own, no stencil (the
  trial has none); placed by a matrix from its own frame to the chart (with the walker's `shift`); the trial's lens and depth ranges; lit by the world's
  sun (`view.light.from`) and the day's light as the land is. Its look as it is: the same shaders, only where it stands and what lights it change.
- Its shadow on the land: the ship drawn into the land's sun maps (`glTrial.ts` `shade`).
- Culled as the rest (`cull.ts`, its sphere); its level of detail by how near it is (`detail.ts` `levelFor`); its cabin only where it is seen (`seen`).
- Done: on world 18 it stands on the grass, lit and shadowed by the day, its ramp shut; nothing drawn when it is out of view.
- **Done, 2026-12-14.** `?seed=18&jumper` (camera/jumperHere.ts): parked at chart x 16, z 16, its nose north, one starting 3 m behind its ramp
  looking at it. Drawn by glShip.ts's in-world part (`inWorld`, `prepare`, `drawIn`), from glTrial.ts `parkShip`, in whichever of the scene's depth
  ranges its sphere is, culled by it as the gate is, only where the chart is the gate's and near the ground; its level of detail by `levelFor`; its
  own picture from the sun on texture unit 28, its glyphs on 29 (free in the scene). Its light: its own painterly light as in the viewer, times the
  world's light on level ground (`dayOf`: direct and ambient, light.ts), its sun as strong as the world's share of it (0.44 a clear day's, as
  the gate's `strong`); its lamps and glows not dimmed. In the viewer both are 1: its look there unchanged to the bit. Its shadow drawn into the land's
  near and far sun maps (`cast`, made again only when it moves, opens or changes level). Seen in the browser pane: from behind its ramp at 20° of sun its
  rear lit as the land is; from the side its shaded flank the same dark slate as in the viewer under that sun, a little darker (the world's light there
  0.7 of a clear day's), its shadow on the grass to the north; no WebGL error over six frames. test/jumperHere.test.ts written, not run yet (the
  owner's machine: tests on their word); tsc clean.

## Phase 2: solid, walked into

- What is solid is made from the ship's own numbers, in its own frame: the hull's outline, the cabin's floor (`FLOOR`) and walls (`room.ts` `WALL`), the
  ramp down (`RAMP`, `rampDown`: a slope along the ship), the leaning wall and its doorway (`bulkhead.ts` `PASSAGE`, 0.72 by 1.89 m), the benches, the
  seats, the console, the trays overhead (a ceiling). Turned into the walker's boxes (`lib/character/ground.ts` `Solid`: `solids` stood on, `blocks` bumped
  into, `low` ducked under) where the ship is parked. Held true to the mesh: taken from it, in columns of 4 cm.
- The walker: up the ramp, along the aft cabin, through the doorway, into the cockpit; never through the hull or a shut door. What would drop him off a floor
  is mended: the land's tiles refining re-snap him to the land (`CameraTrial.tsx`, `movedUnder`), starting on `groundAt`. The third person camera kept
  inside the hull when he is in it (`rig.ts` `room`).
- Done: walked from the grass up the ramp to the cockpit and out again, in first and third person, nothing passed through.
- **Done, 2026-12-14.** Not boxes placed by hand but the ship's own triangles (ships/solid.ts): every one sampled 2.4 cm apart into columns 4 cm
  square, in each the heights where something is, in runs (a gap over 20 cm parts two); what of them lies between a step over the ground and the head
  of one standing on its floor laid as boxes (their underside, their top, rounded out to 2 cm), the like ones side by side merged: 7,383, those
  within 2 m of him given to the walker each beat. Its floors where the mesh has them (0.181 m in its frame, its mats aft); its ramp down a slope
  fitted to its middle, from its hinge (0.185 m) to its end, a 15 cm step over the ground. The door's leaves apart, slid as the door is open; the ramp
  shut a wall in its doorway (on its way: phase 3). Made at its finest in a worker (ships/solidWorker.ts: some 3 s of the processor, the page never
  held; till then it is not solid). Parked, its ramp is down and its door open (jumperHere.ts `PARKED_LOOK`: phase 3 shuts them). The land made anew
  under him no longer drops him through its floor (CameraTrial.tsx, `onSolid`); the camera stops 0.25 m short of its walls, its shut door and its hull
  (rig.ts `Stops`, jumperHere.ts `shipRoom`, solid.ts `clearFor`: from its columns at all heights). Its parking square to the chart only (yaw 0 or π:
  the walker's boxes are square to it). Walked with the character's own steps in test/jumperSolid.test.ts and in the browser pane: from behind the
  ramp up it, along the aft cabin (its aisle 0.88 m between the benches), through the doorway, into the cockpit as far as the console between the front
  seats, through his eyes the view over the dash; out and down again. Its hull stops him from outside 25 cm off it, his head meets the rear plate where
  it leans over him. What the mesh gives and was kept: beside the front seats the vault is 1.82 m over the floor, and he stoops under it. Not done: the
  rocks of the land under it are not kept out (none at its place on world 18). test/jumperSolid.test.ts written, not run (the owner's word on tests).

## Phase 3: its doors, opened by looking at them

- The use key (F or the one picked, X on a controller: `controls.ts` `using`) acts on what one looks at (the owner's rule: no focus camera): the middle of
  the view, in first person as in third, within reach of him (some 2 m). What can be used: the ramp, from outside (its door) and from inside (the doorway
  over it); the sliding door, from both rooms. Each toggles: the ramp down or up (3 s), the door open or shut (1.1 s), as the viewer moves them.
- Looked at within reach: the hand and its name (`cursor.ts` `over`); the key's hint in the view's bottom right corner (the owner's rule).
- The ramp never comes up on someone standing on it; what is solid moves with what moves.
- Done: in through the shut ramp and the shut door by looking at each and pressing F, out the same way.
- **Done, 2026-12-14** ("Yes, phase 3"). What is looked at (jumperHere.ts `lookedAt`): the eye's way through the middle of the view, in first person
  as in third, into two boxes of the ship's own frame (`usedBy`): the ramp, all it sweeps and its doorway over it, from outside or from the aft
  cabin; the door, its doorway in the wall that leans, from either room; where the view meets it within 2 m of his eyes (`REACH`), nothing of the
  ship met before it but that part's own (its columns at all heights, the other part's moving boxes). Its key's tap is the jumper's then, not the
  DHD's; the DHD's own dot marks the middle with a hand and what it does ("Raise the ramp", "Open the door": `doesTo`; dhdHand.ts `other`); "Press F
  to raise the ramp" in the view's bottom right corner (X drawn for a controller: `.camera-trial-keys`). Each goes in its own time as the viewer
  moves them (ramp.ts `rampOn`: 3 s, the door 1.1 s), the ship drawn and solid as it is at each beat; neither closes on him: on the ramp or under its way, or in the doorway, he is told to step off or out first (`inItsWay`). The "?" of
  the interaction key says it. Seen in the browser pane: in front of the ramp, the dot, "Raise the ramp" beside it and the key in the corner; the
  owner took the pane over from there. In node: the ramp and the door found from both sides, nothing too far off, at a wall or at the hull from
  outside (test/jumperUse.test.ts, written, not run).

## Phase 4: the pilot's seat

- The left front seat (the pilot's, on his left facing the nose: `cockpit.ts` `SEATS`): looked at within reach, F sits him in it: he is turned and set
  down, a seated pose (the character has none yet: made for it), the view from his eyes; F again and he stands up by it.
- Nothing is flown from it yet.
- Done: from the grass, in through both doors, into the seat, the view the pilot's through the windshield; up and out again.
- **Done, 2026-12-14** ("Phase 4"). The pilot's: the front seat on its port side, on his left facing the nose (camera/seated.ts `PILOT`). Looked at
  from the cockpit, within reach ("Sit in the pilot’s seat"), its key sets him down into it in 0.6 s (`SIT`): his place, his hold and his feet eased
  from how he stood to how he sits; the view through his eyes (hand.ts `see`). Seated (`SEATED`, `seatOf`, every bone by the walker's own `posed`): his
  hips' joints 0.63 m over the floor on its cushion, 13 cm forward of its back's foot, his back leaning a little, his head level, his thighs along it,
  his knees just under the desk's edge before him (0.52 m, its underside at 0.64), his feet flat on the floor 40 cm ahead, his forearms over the desks;
  his eyes 1.33 m over the floor (the woman's 1.29), the camera on them wherever he looks, behind him in third person; nothing walks him. Its key again
  ("Press F to stand up" in the corner) stands him in the cockpit behind its seats by the door (`UP_AT`), the one place there clear all round of him,
  seen as he saw before. The interaction key's "?" says it. Seen in the browser pane: the owner sat in it, the view over the dash through the
  windshield, "Press F to stand up" in the corner. test/jumperSeat.test.ts written, not run (the owner's word); tsc clean.

## Put right after phase 3 (the owner, 2026-12-14, having tried it)

- "I managed to clip through the nose of the jumper as I was trying to jump on it": nothing of it could be stood on but its floors, so one who landed
  on it sank in, the walls pushing him out slowly. Now what has a metre of room over it is stood on, as it is (solid.ts `topsOf`: 2,245 tops, its hull's
  outside, a bench), and its boxes are no longer cut off over a head's height on its floor: walked and jumped at, its nose and its side are landed on,
  never gone into. Its steep faces are climbed like steps (the walker only slows on them); a face too steep to stand on would need the walker to know it.
- "The ramp animation is too slow": 3 s (ramp.ts `RAMP`, the model viewer's too).
- "The 4 cockpit seats are a little bit too small for a human": 15 % bigger across, along and up from the cushion, the cushion as high (seat.ts `GROWN`).
- "Ramp collision only switches when it's fully open, it should follow the ramp's position": on its way its plate is where it is, in 24 slices
  (solid.ts `plateOf`), its walked side stood on while no steeper than 35° (`WALKED`); steeper, a sill at the hinge keeps one on the cabin's floor
  (one stepped off its edge, fell beside it and was pushed back under it). Walked in node from inside and from behind at 15 to 90 %: never into it.

## Put right after phase 4 (the owner, 2026-12-14, with a picture of the seats behind)

- "Move the two cockpit back seats a bit further back for leg room": 12 cm, as far as the desk aft of each lets their backs go, 4 cm short of its edge
  (cockpit.ts `SEATS`, d 1.0); one sat there has his knees 2 cm short of the seat before.
- "minimize the seats width collision so the player can pass in the middle": the cockpit's seats are no longer met by their own triangles but each by
  one slim box, as wide as its cushion and its back, not its arms (solid.ts `SLIM`, `seatBoxes`): walked from the door between those behind to the
  console.
- "make each seats (including the aft benches too) seatable": every place to sit (camera/seated.ts `PLACES`): the four cockpit seats ("Sit in the
  pilot’s seat", "Sit in the co-pilot’s seat", "Sit in the seat") and three places on each aft bench ("Sit on the bench"), facing across, his hands on his
  lap there; each looked at from the aisle by it, up again in that aisle where nothing is within his reach (each searched in node). What one is within
  (the doorway, the ramp) is no longer what one looks at: from by the wall that leans, the bench there is.

## Its lamps lit as one comes in (the owner, 2026-12-14)

"When the player reaches the aft ramp entrace, the aft light turn on, when he reaches the middle door, then the cockpit light up. Move away from the
cockpit turns it off again, and leaving the aft compartment (leaving the ship) turns the aft light off again": parked, its lamps are out (jumperHere.ts
`PARKED_LOOK`); each room's lit once his feet are within 0.5 m of its way in (the ramp's hinge, the wall that leans), out again once they are 1 m back the
way he came, within the cabin's width and no higher than a step over its floor (`lampsAsked`, `LAMPS_AT`: by its side or on its roof, nothing); each
comes up and dies down in half a second (`lampsOn`, `LAMPS_TIME`: "near instant"). Walked in node with the character's own steps: the aft cabin's on at
the ramp's top, the cockpit's half a metre before the door, out a metre back from each. Seen in the browser pane: dark from outside, the aft cabin lit
and the cockpit dark through the door, the cockpit lit at its console.

Then: "once the two inside lights have been turned on, they only turn off when the player leaves the jumper. Keep their sequence however": the aft
cabin's still on at the ramp's way in and the cockpit's at its door, the cockpit's only with the aft cabin's; both stay lit going back through the ship, and
go out together once his feet are 1 m back from the ramp's way in, or out of the cabin's width or above its floor (`lampsAsked`).

Then: "the lamps will need to adapt to ambient light, so they don't burn our eyes ... (think photosentitiveness etc)", and asked which way, "Dim at night":
dimmed as a car's or a cockpit's by the light on level ground outside (`lampsDim`, `LAMPS_DIM`, applied in glTrial.ts to all their light, their tubes'
glow and the cabin's meter): full from 1000 lux (an overcast day's), down as its square root, at night a hundredth (3 lux in the cabin) under 0.1 lux.
Seen in the browser pane, world 3000 at midnight under its moon: the cabin a dim night level where undimmed it had been fully lit.

Then: "When you leave the jumper, the lights should turn off after a few seconds": once out, those that were lit stay so 3 s (`lampsKept`,
`LAMPS_AFTER`); back in before then, they stay as they were, the cockpit's too.

## Its ramp's sides, down (the owner, 2026-12-14)

"there is a problem with the ramp's collision, I keep going through it (when opened)": down, the ramp had been a slope stood on and nothing more, so one
walking into its side where it is over a step high went through it (walked in node: from port at its middle, straight across at ground height). Down,
it is now also its plate as it rests (solid.ts `solidNow`, `plateAt` at `down`), as on its way: one is stopped at its side, steps onto it where it is
low enough, walks up it and steps off its side as before (test/jumperSolid.test.ts).

Then: "Currently the open ramp is "too high" and stops the player, anything close to the ground like this shouldn't stop the player and let him "bump" up
smoothly", and "Don't put it too high, we just need to be able to walk up the ramp, not from its sides specifically". Its whole plate, down, had met him
a slice ahead of his feet: over ground a little lower than the jumper's (5 cm) it stopped him at its end. Down, only its two edges (0.1 m) and its end slice
are now in his way (solid.ts `EDGE`), and in Play in 3D he gets up without a jump onto what is up to 0.3 m over his feet, risen onto smoothly where it is
more than 5 cm (rockSolids.ts `BUMP`, `RISE` and `EASED` in onFoot.ts, Play in 3D's own copy of the 2D game's walker since 2026-12-14; the 2D game keeps its step, 0.22 m, at once).
Walked in node: up it over ground as high as its foot and up to 0.12 m lower; lower still, stopped at its end, never under it; from its side at its middle
stopped (0.37 m); kept off the aft benches (0.48 m over the floor: at 0.5 he got onto them).

## By every gate (the owner, 2026-12-14)

"Put a jumper down near all gates for testing purposes. Make an exclusion zone for trees etc, so it doesn't spawn inside one": parked by every gate in
Play in 3D, no longer only with `?jumper` (which now only starts one by it), at chart x 11, z 2, its nose towards the gate's back, its ramp towards its
front (camera/land.ts `SHIP_SPOT`): beside the gate on its right as one comes out (the DHD on its left), 3.6 m clear of where the kawoosh comes out, it and
its ramp all within 15 m of the gate, on its own ground, which every planet keeps flat (`APRON`): the land under it varies 0.4 to 14 cm on 24 worlds (2 cm
on world 18, 14 at its old place). What it covers with its ramp down and 1 m more all round, 2 m behind its ramp (`SHIP_ROOM`, `SHIP_MARGIN`, `onShip`) is
kept clear as the gate's ring and the kawoosh's way are (`clearBy`): no rock nor anything else lying about, no tree within half its crown of it; no grass
under it nor where its ramp lies, shorter beside it (turf.ts, from the same numbers). "Make jumper ramp closed by default": its ramp shut till one lowers
it (jumperHere.ts `PARKED_LOOK`). Seen in the browser pane on world 18: right of the gate, nothing in it, the grass gone under its ramp, a rock beside it
outside its margin.

## Lit as the land is (the owner, 2026-12-14)

"Yes, light the jumper properly and efficiently" (docs/real-sky-plan/05, phases 2 and 3): in Play in 3D its program is compiled with `WORLD`
(ships/glShip.ts `WORLD_FS`; the viewer keeps its own fixed day): what its colours reflect (light.ts `reflects`) under the world's light as the eye is
open, the star's on what faces it (inside where it falls past the ship, its picture from the sun), the sky's as much as a face looks up and the sunlit
ground's as much as it looks down (`open_`; inside as much as it sees through its openings), through the eye's curve once a pixel (`asSeen`, in place of
the old power): no hand-made blue, no 2D wash, no sun share. Its lamps in lux (`LAMP_LUX`, some 300 on its floor), what glows of it in cd/m² (`GLOWS`), by
the eye's exposure: bright at night, faint by day. Its glass mirrors the sky's and the ground's light and the star's glint. glTrial.ts gives it the
world's light (`WorldLight`); `shipDay` and `dayOf` are gone. In its cabin the eye is metered by its cabin's light (jumperHere.ts `cabinFor`,
glSky360.ts `room`): its lamps' and the day its openings let in, some 5 % aft, 15 % in the cockpit: it adapts indoors. No new texture read a pixel.
Seen in the browser pane: world 3000 at noon (the owner: "Its light looks fine to me"), at dusk and by moonlight, the jumper one light with the land and
the gate, blue-grey by the eye's night sight; airless P3W-451 at noon, its shade lit by the ground's light alone. Not seen: its cabin from inside by
day since the eye's metering inside (the browser pane was in the owner's hands); its frame time not measured. Its lamps come up in 100 ms, eased in and
out ("bring down the light turn on animation easeinout to 100ms": `lampsOn`, `lampsShown`).
"remove the dirt patch completely under the jumper, just leave normal grass ... bend it properly (like player's feet does)", "Make the grass bend under
the lowered ramp, on its tip only": no bare ground under it; its blades pressed as under one's feet (turf.ts `SHIP_GRASS`, `u_shipAt`): under its belly
no higher than 0.3 m, out from under it, never into its cabin; under its lowered ramp no higher than its underside there, flat at its tip alone.

## After these (each asked about first)

Flying it: its plan is [10-flying.md](10-flying.md) (2026-12-14).

Flight from scratch: the ship as a body with its mass and how it turns (its inertia), the world's own gravity, its drive and its dampers; the controls
(keyboard, mouse, Xbox), eased after the hand (Star Citizen); comfort effects on a 0 to 100 % slider; its camera; taking off and setting down; its pods
out in flight (`pods.ts` `podsOn`); how it meets the land, the trees and the gate; walking in it while it moves.

## Where it stands

Plan agreed by the owner, 2026-12-14, with world 18 ("OK, world 18"). Phases 1 to 4 done: walking into it and sitting in its pilot's seat. Flight itself next, asked about first.
