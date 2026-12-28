# The Tel'tak, measured

What the pictures of [its plan](../TELTAK_PLAN.md) give, and what the owner asked of each part: its shape, its hatch, its inside, its surfaces, how it lies.

The five views are of one model, each by a camera of its own: 43 points of the ship seen in two or more were picked, and the cameras and the points worked out together,
the ship the same either side. Eight starts from anywhere came to the same answer, 2 px off in the mean on pictures 1,920 wide, 10 at the worst. The edges were then
traced and cast on the shape through those cameras. They are the places of `forms/src/teltak/shape.rs`. Nobody's 3D model was opened or traced: its curves are
drawn clean, and the gold's pattern is our own.

**How big**: the pictures give its shape, not its size. **Its hatch gives it** (the owner, 2026-12-27: "You can make the ship size to be bigger if needed to fit the actual human size (the show isn't super
consistent with that, so the inside needs to fit in the outside, and the hatch being human sized should be the "reference" for size and the rest)"): its way in, from the brow down to a floor low
over the ground, is 2 m clear, which makes it 23.4 m long, 15.5 wide and 11.8 high. It is one number (`shape::SCALE`), with the rooms told so that they stay as big, in metres, as the show's sets are by the people in them.
(By the men at its hatch and the runway's horizon it was some 18 m; the card says 14.7 m.) What is laid on its hull (its engraved lines, its inlays) grows with it.

**Its nose and its canopy** (the owner, 2026-12-27: "Its nose and cockpit shape needs rework as well"): measured again on four of the five views, enlarged, 27 corners and the lines drawn on it, a pixel or two off, its
outline against the sky under a pixel. It is no tube: its sides go down in one slope from the canopy's foot to a rim low on it, the gold over that rim, flat underneath; its tip a rounded wedge, blue as far as a line from
the canopy's point down to the rim. The windshield is set back under the roof's edge, a post between its two panes; the frame runs out under it in a long point to the nose's blue. The cockpit's front, within, follows it.

**Its underside** (2026-12-27), from the two stills over the ice: their cameras fitted on the hull as it is, 5 px off, and the places seen in both told by them, the two agreeing to
some 5 cm (`teltak/low.rs`). A keel, its flanks with two barred panes each; ribbed walls behind the wings, that these hang from. Fuller than that since its floor is one and low (below): a flat pan
under the cockpit, a flat belly under the rooms, wide and low as the picture from in front has them; one of the barred panes is in the pan's side.

**It on the ground** (2026-12-27, the cameras of 37:02, 37:22 and 37:24 fitted on the hull as it is, 3 to 15 px off): all that is outboard of the hull's own cut, 2.28 either side, and before
the rear shell is one panel: the brow's foot, the side before the wing, the belly under it. It slides aft under the shell by some 2 of the pictures' unit and leaves **a bay** open: a wall with two long
dark hollows, round at their fore end, a band of works between them, a dark rim. The ribbed skirt hangs to 0.45 under the lip. By the men it then stood higher, 3 under the measures' zero: lower
than its keel, on nothing one sees. The owner's words on its skids and its floor have it lower.

**On both sides** (the owner, 2026-12-28, of a still of its port side as it stands, `teltak-port-open`: "actually, both sides do slide back, not only tied to the right side with the entrance door"; the day before they had it
to starboard alone). Then, drawn over it: "The two folding stacked on themselves, with their sliding "ridge"": two panels a side, the brow's foot and, under it, the side before the wing. Each goes aft on a rail of its own, a long slot round
at its fore end, the bay's two hollows; the lower one in behind the upper one. Back, both still show before the shell: the upper by its inlay's corner, the lower by its round fore end, below that. They go with its skids, by a key of their
own ("Its landing gear", below). To starboard its hatch is in that bay, to port the rails run on through.

**Its landing skids** (the owner, 2026-12-27: "Those vertical "teeth" parts on the rims of the tel'tak are basically its landing skids, they need to come back in when the wings are deployed"). One either side
under the lip, from the panel's end to the back corner: dark, a row of pale panes let in it, round at their tops, a rail across (S03E07, 37:01, 37:17). As it flies they are up in the hull behind the lip.
Down, they reach 1.97 under the zero, what it stands on; its keel draws up into its flat belly for it to stand so low (`low::GROUND`, `moves::KEEL`: ours, the show does not show it).

**Its wings slide** (the owner, 2026-12-27: "Tel'Tak wings don't fold, they slide inside, the front part slides in the back/longer part all while the back/longer part slides inside/up the hull"; S03E07,
37:26 to 37:29 shows it, coming out). Then: "have a little look at the retracting wings, the front one clips through the hull and wings overall needs a bit more attention". It did, by up to 0.5 of the unit
halfway: both halves went at one time, straight. Now the fore half goes first and the aft one, its sheath, sets off a quarter of the way later; both ways bow and sway, found by a search that keeps both within the
skin at every moment and out of the rooms at the end (`teltak/moves.rs`: `UP_IN`, `INTO`; the search: `wingfind.mjs`, beside the others named below). Both halves are thinner; the fore one's front edge is a smooth rounded roll, as
the show has it, that goes on from the round side before it by a dark ring at the hinge.

**Its hatch** (the owner, 2026-12-27: "that hatch is way too big and it should only have one or two steps, the inside's floor should be fairly close the ground, quite low on the ship"; "I just added new entry
hatch of the Teltak refs", S05E17, 30:11 to 30:18, by which it is shaped; last: "The hatch shouldn't shrink, it should stay the same size when open or closed. / Also, there shouldn't be any steps, the
hatch/airlock floor is at the same height as the rest of the ship inside floor"): a six-sided housing, narrow at its face and half as wide again by the hull, its sides raked between the two: plain panels of a brown gold
let in between trims of pale steel, steel by the ground, on the fore one, under its shoulder, a small gold plate with two signs, that opens it. Its face leans back over its shoulders. Its way in never changes size: it slides
straight in and out, in two halves ("The hatch's wall", below). It is out only while it is open (the owner, 2026-12-27: "The door should actually extend out only when you open it, not alongside the wings retracting"): landed, it
stays in its bay, shut, the bay open; opened, it slides out in 1.2 s, then its leaves part; shut, the other way about (`moves::goes`; "Three movements", below). Its floor is the passage's, the pod room's and the hold's: one, a step over the ground.

*Its leaves* (every edge of each shut, or daylight comes in through one; a side one has a flange within, behind the bottom one's strips) are gold and meet in an X at its shoulders' height: one either side of level slats, one over and one under of upright slats, set behind them. In the show (30:12.6 to 30:14.8) the top one and the bottom one
part down their middle and each half goes behind the side leaf by it; then those two draw aside into the housing. So do ours, in 1.2 s each: the bottom one's halves in four strips that slide one behind another, as no
wall there is as thick as a half is wide. The show has a second door at the end of the passage, as an airlock's: ours has none yet.

**Where the show's sets do not fit its ship**: its rooms are taller than the hull is there. Ours are within the hull, their floor as low as its belly lets it, that made 0.1 to 0.3 fuller under them.

**Its inside**, by the shots: from the front, the cockpit; the pod room, where the hatch is; a wall with a door in three leaves, one up, two down; the hold, with the rings' plate in its floor. Gold walls in two tiers
of signs parted by a ledge, slanting beams of stepped plates, a coffered ceiling, a dark polished floor; pods as tall ribbed cylinders, a thick pipe from the top of each into the wall. Signs and patterns are our own.

**What the move through it shows** (S04E14, 12:26 to 12:55, with the older shots beside it), and what it changes in the model:

- *The beams* lean along the ship, not across it: in the pod room one either side, its foot by the cockpit's step, its head aft. In the hold two either side, wide apart at their heads: by the door
  wall and by the aft one. Those are thick: plated on the two faces that look up and down, a dark panel between two rows of plates on the other two.
- *The hold's aft wall*: signs with a warm lamp either side, a ledge; over it rows of dark blocks hang, leaning into the room. The door's wall: signs up to a smooth gold beam over the door, dark blocks over that. Its
  side walls are plain and dark over their ledge, where three lit gold barrels lie, hooped.
- *The rings' plate*: a flat ring of a pale grey blue let into the floor, marks across it. (S04E12, 24:37 has it raised, lit blue from under: as the rings come, for later.)
- *The step* up to the cockpit is of plain grey stone. Fore of it two plated ribs a pace apart go up either wall and over, a dark panel between them.
- *The console* behind the seats: one wide desk of gold boards, its upper corners cut, a border of leaves along its top; a pointed prow in its middle over a smooth flaring foot, and on that the hood, a
  pointed shell, open aft on a green light.
- *The cockpit* is of dark panes, over and beside the windshield, parted by thin beams of a brown gold; one with a border of leaves slopes along either wall, from the ribs to the front.
- *The hatch's passage* is slatted in steel over its shoulders, in gold under them; S05E17 has the housing itself of gold slats within, lit warm from over them.

By the men on the runway its hatch would be 2.3 m high and reach 1.7 m out: ours is 2.1 m high, and reaches 1.0 m out. The camera of that shot could not be fitted on the hull to better than 14 px (its
canopy there is another model's), so nothing of the hull was moved by it.

**Its inside again** (the owner, 2026-12-27, once the model was in the viewer): "The interior of the tel'tak needs rework, the inside door should actually be in the middle, and the rooms bigger (taking more of the
internal space) / Also, I think the size of the ship is good, but the entry door needs to be a bit bigger / There's also an issue with the cockpit being waaaay too low against its windshield / And the "glyphs" of
the walls etc, are actually egyptian hieroglyphs"; then: "If you need you can scale down the ship to make the windshield fit, but make sure the interior is all contained / The inside is mostly symmetrical and sides are
mirrored with the door in the middle" (not scaled: the windshield, the rooms and the hatch would shrink with it). So: the ship's size and its hull stay; the hold's door goes to the middle of its wall; the rooms go out to the hull; the cockpit's floor goes up till who sits there
looks out of the windshield; the hatch grows; the walls' signs are drawn as hieroglyphs, by our own hand.
As laid out, in the pictures' unit (by the show's stills 2125, 2782, 2853, 3235, 4314 in the owner's folder): the windshield's sill 1.1 m over the cockpit's floor, a standing man's waist, where it was 2.1: that floor at
-0.60 (`room::UP`), a deck 1.6 m over the pod room's, whose floor stays the hatch's; a stair of eight steps goes up to it, fore of the hatch (the show has a step or two there: its hatch and its windshield do not fit one
floor in this hull). Its ceiling is up under the hull's roof. The pod room is 5.3 m wide, 4.1 long, the hold 5.4 by 4.6 (each some 4 by 4 before), as far out as the hull leaves them and the wings on their way in. The
door between them in the middle, 1.2 m by 2.3, two pods either side of it. The hatch 1.8 m wide at its shoulders, 2.1 high (1.5 by 2.0 before): higher it cannot go without moving the hull's brow. What it slides back into
stands out of the pod room's wall as an airlock; across from it, to port, an alcove of the same shape. Twenty-six hieroglyphs, in columns (`teltak/writing.rs`).

**Its lines** (the owner, 2026-12-27, a green line drawn along the bent edges of its side window): "Straight lines should be straight lines throughout the ship". So: the canopy's side is two flat plates (`shape::sides`), that
meet in one line down from the roof's corner, 8 degrees from one plane as measured; their windows lie in them, cut and sunk as flat pieces, not on a net, so that each edge is one straight line however far off one is; the
nose's top went down by up to 13 cm behind, where it stood over the canopy's foot and hid it in a bend. The underside's panes are straight between their corners. The hull's long edges, that went from one measured place to
the next with a wobble of a few centimetres, are one clean curve each, the ridge and the keel nearly straight; so are its engraved lines, seven of them straight. Mostly within 8 cm of what was measured, a few within 14.

**Its surfaces** (the owner, 2026-12-27: "I also want you to improve all the textures of the tel'tak, more detailed, use of pbr/parallax to give the hieroglyphs some depth etc, right now it looks too "cartoony""). What the
stills show, and ours has not (their lines in the owner's folder: the same as above):

- *The walls' signs* are pressed in gold, crowded, the rules between the columns raised: dark where they go in, a bright line along each edge a lamp is on. The lamps' light falls off fast along a wall.
- *The beams' plates and the desk* are satin gold, paler along their worn edges, a long soft shine on each. *The pods* are a satin blue grey steel, their seams dark. *The dark walls* are a cloudy blue green metal, scratched.
  *The floor* is dark and polished: walls, pods and lamps are seen in it, blurred.
- *The hull* is a weathered blue grey, with wide soft patches paler or a little ochre, pitted; its engraved lines are rounded and catch the light; its inlays are cut deep, old gold, dark in the grooves.
- *Its gold outside* (the owner, 2026-12-28, on a picture of ours: "The outside golden parts needs rework too, so they're more seamless, and less "rugged""): ours had each stroke round as a cord and dented all over, of a hue of its own, and cut short with
  no edge wherever a round of them met another. The model's (`teltak-side`, `teltak-back`, close up) is one smooth sheet, fine dark lines cut in it; its strokes run in bundles that bend round one another, each ends under another's edge. Ours now runs so (`inlay_`): four strokes
  abreast that go on from one square of a net to the next, whichever way each goes; flat, one gold, smooth. The plates of the other pattern lie flatter and nearly of one tone.
  Then: "There's actually two different patterns of gold outside", on two crops of the model: most of its inlays are of both, strokes above and plates below, parted by a dark line (`marks::parted`): the flank's crescent and the one down its ridge, the
  brow's large one along the seam its panel is cut by, the wing's one across both its halves; the band is of strokes alone, the one under the shell, the back's eye, gable and corners of plates.

How: each surface a real one, by how rough it is and whether it is metal, its lamps' shine worked out by that (`teltak_lit.wgsl`); the signs by their height, looked into, so that they shift as one walks by and shade themselves;
every detail gone once a pixel is wider than it. No picture of the show, none of its patterns. No polygon is made for it (the owner, the same day: "Don't actually cut the hieroglyphs in 3D polygons, use parallax or something like the
jumper's windshield rim"): the walls stay flat, the signs and the borders' leaves, that were flat pieces laid on, are in the paint alone. Its rooms stay dim by day, their gold out of the dark by its lamps
(the owner, the same day, of a brighter try: "It's fine, the darker lighting was good"): not to be made lighter.

**Its windshield and the console under it** (the owner, 2026-12-27, of a picture from by the seats: "The cockpit console is way too far from the windows / Check references for better understanding", "Or maybe it's the
windshield that is too small, I dunno", "For windshield prefer measurements from inside shots, as long as you make it fit well and good looking outside (I assume it'd end up bigger)"). Both were wrong. Measured from inside
on five stills (S03E12, 7:00.96; S04E14, 12:43.68; S05E17, 12:49.64 and 17:48.08; `teltak-cockpit`), their cameras and the glass worked out together, the same either side, 24 starts to one answer; its size by the heads of
who stands by it, 0.97 to 1.33 m for half of its top. It is of the shape it had from outside, and half as large again: 2.16 m across at its top, 1.41 at its foot, 1.23 up its post (1.39, 1.21 and 0.92 before), taken at the
smaller end so that it keeps under the brow. So the canopy is made again round it (`shape.rs`: `PANE`, its roof's corners, its side's two plates and their windows), wider at its roof, on the nose along all its foot, its roof's
edge in under the brow; from in front it is the still in the wood's, more than it was. The rooms' walls go out with it, the seats, the grips and the desk between them go 0.45 m fore.
*The console* stands right under the glass: a dark shelf from its edge in under the panes' foot, as wide as that (it stood 0.6 m behind it, a bare shelf between); its face is dark works of a machine, bars, chevrons and
frames in relief, each side the other's mirror, where ours had the walls' signs; a warm strip under the shelf's edge lights it from over it. The panes' frames are broad and gold brown, a hand wide.
*The lines above it, softer* (the owner, the same day, a line drawn over its side: "Can you "soften" the lines above the cockpit? Now that its windshield is bigger, it looks a bit too bulky"): its roof comes down on the
glass, its fore corner 0.20 m lower, so that the glass and the roof are nearly one slope up to the brow; no thick edge is left over the panes, whose size stays; the cockpit's ceiling comes down with it, 2.1 m over
its floor by the seats; under the brow's tip a step closes what the lower roof left open. Its panes' frames are cut aslant where they meet. The Model Viewer has a view from the pilot's eye, by the HUD's figures.
*Its seats and its balls* (the owner, the same day, drawn over the HUD's mockup; their picture: `teltak-seat-and-ball_tel-tak` with the references: "Seat needs to be closer to the windshields, and there's only one red ball
per seat, in the middle, coming out of the dashboard"): the seats go another 0.42 m fore, half a metre from the console's face; the four grips on posts go, and one ball a seat stands out of that face before the seat's
middle, as in S05E17 (30:08): 19 cm across, cloudy red, lit from within, in a dark cup on a short arm; its light falls on what is round it. The places are those Game - Spaceships tried in its mockup.
The pilot's seat is the one to starboard, the copilot's to port (the owner: "pilot seat is on the right side, copilot is on the left side"); the view from it, 53 degrees high and level: "That's the viewpoint we'll have in the game".
*The console's relief* (the owner, 2026-12-27: "this texture, while good, needs to be fixed to be straightened vertically"): it was stretched to the face, which narrows to its top, so its lines leaned with the sides; it is
laid by true measures now (`Fit::upright`), the leaning sides cut it, a slim lip down each.
*What is round, lit round* (the owner, 2026-12-27, over a picture of the console's hood: "Can you smooth out those kind of surfaces visually? Without adding more polygons?"): the hood (its ridge stays sharp),
the balls' cups, the hold's barrels are lit as one round thing (`Mesh::rounded`). A search of both ships for faces lit apart found no other of its round parts so: its hull is a sheet that bends, its rooms and its
seats have edges that are meant.

**Not known yet**: the belly from straight under.

**A tenth bigger, its rooms wider** (the owner, 2026-12-28, of its pod room and its port wall: "I think you need to make the Tel'Tak a little bit bigger, those are escape pods supposed to be big enough for a human, and they need to be more
spaced from the door / Also, the door frame shouldn't be mirrored on the left side / And overall the rooms needs to be wider, height is fine / There's also an issue to reach the pilot seats, I think having it a bit wider would solve it / So
yeah make the tel'tak a tad bigger overall I don't know by how much, maybe 5-10%?"). So: `shape::SCALE` 1.45 m for 1.32, 25.7 m long and 17.0 wide; its rooms out to the hull on top of that, their ceilings as high over their floors as they were, which
lets their walls lean less. The hold 6.1 m wide and the pod room 6.0 (5.4 and 5.3 before), by the hatch too (3.9), as the false doorway to port goes and the walls there run straight on; the cockpit's floor 2.9 m wide by the consoles at a
man's chest. To give the rooms that much the bay's wall stands 12 cm behind the hull's cut (16 before), its hollows 9 cm deep (13). *The way to the seats*: 65 cm by either end of the console behind them at a man's height, where nobody got past (43). The windshield, the seats and the eye keep their places in the ship, so the
view from the pilot's seat is the one settled; the deck comes up a little for the eye to stay 1.4 m over it, by ten steps. (The owner, the same day: "Also the flight deck height doesn't make sense in the show, so keep our stairs to go up to it, it's better". So the stair stays: not to be put right by the show.)

**The pods' wall: five bays between arches** (the owner, 2026-12-28, lines drawn over S03E07, 5:17: "Pay close attention to the arches separating the door from the pods and the pods from themselves / They also reach the ceiling then slant
back up again / I suppose the width of between each arches is the same, so it goes like : open pod | open pod | door | open pod | open pod"; the still is kept as `teltak-arches-drawn-over_tel-tak.webp`). Looked at again in all the shots of it (S03E07, 5:17 to 5:28; S03E12, 6:53 to 6:56), the pods were
misread until now as a barrel with a slab behind it. From either end of the row the near thing is round and the far one shows a flat face: each is a capsule parted down its middle, standing open.
- *The arches* (`pod_room::arch`): four, 20 cm wide, 1.24 m from one's middle to the next's, the outer pods between the last one and the side wall. Each goes up 25 cm fore of the wall to the ledge's height, leans out over the pods to a low
  ceiling 2.7 m up, goes level along that, then up a slope to the high one. Gold plates on its front, its sides dark. The low ceiling is in the rooms' own section (`room::SOFFIT`, `LOW`), so that the walker and the camera know it.
- *A pod* (`teltak/pod.rs`): two ribbed halves on flared feet, 53 cm between them, 2.0 m high; behind, a pale back with three petals at its neck under a lamp and gold badges down it; over it a ribbed trunk out of the wall, that ends in a hood.
  One can step in. Each lamp's light: `podFalls_`.
- *The door* is as wide as its bay lets it, 1.03 m (1.19 before), the two middle arches its posts on this side.

**The hatch's wall** (the owner, 2026-12-28, lines drawn over our pod room seen from by its pods: "The door shouldn't be that much displaced INSIDE"; "And the inside shape should match the wall, with an angle, horizontal in the middle"). The
housing slid 0.87 m straight in as one piece, into a box that stood 0.8 m out of the room's wall. The box is gone: the wall to starboard is port's mirror from end to end, upright to the ledge and leaning in over it, the ledge level across it, and the
doorway is cut in it, its shoulders at the ledge. For the housing to have room behind it, it is in two (`hatch.rs`: `frame`, `sleeve`), the fore half sliding out of the sleeve behind it as a wing's does, both leaning as the wall does. The way in is
as big as it was, shut or open. Out, it stands 0.77 m out of the bay (0.87 before; the show's reaches further yet); shut, its face stands 28 cm out of the bay's wall, under the panels, and nothing of it is in the room at any moment of its way
(`its_hatch_slides_out_whole_and_opens`).

**Nose down, and smaller** (the owner, 2026-12-28, by the runway's still and a side view of ours they drew over: "it seems the tel'tak rests on the ground with some pitch dowwn (ground being green dashed line on my drawing), which would
put the cockpit at the right height and avoid needing the stairs to the flight deck, leaving only a step to go there / The door should also be bigger in comparison with the show and the rest of the ship, meaning the ship woudl actually need to
be smaller than now"). Checked on that still (`pictures/teltak-runway-large_tel-tak-side.webp` of the owner's folder of references), not built yet: its horizon level, the men 1.8 m, the ship upright from side to side, stood where its hatch meets the ground and no part of it under the ground, four choices of its
points give its nose 3.2 to 5.0 degrees down and 1.16 to 1.19 m to the unit; the drawing alone says 4.3 degrees and some 1.2 m. They lie 25 to 28 px off the still, so it is sure to about a degree and a twentieth, no better; level, they lie farther off (28 to 37 px).
- *Its stance*: 4.25 degrees down is where its nose's foot and its lip's fore end touch the ground at once. Its floor is then level with the ground, not with its hull: turn the hull by that in `shape::placed`, and all of its inside, its flight and
  its place on the ground stay level.
- *Its size*: 1.17 m to the unit, so 20.8 m long and 8.6 m high, for 25.7 m now. Its hatch keeps its metres (2.4 m high), a quarter more of the ship than now.
- *Its floor*: 15 cm over the ground from the hold to the cockpit, one step of 20 cm fore of the pod room, where the stair was ("keep our stairs", the same day, was said of the ship standing level). What hangs under the ground so, our belly let down for the old
  floor (`low.rs`) and up to half a metre of the nose's foot, is drawn up again.
- *What fits*, by its hull's own triangles: 2.2 m clear between its seats and 1.9 m beside them; a pod room some 4.7 m wide for 6.0 now and 5.3 before that day, higher than one needs; five bays of 0.9 m. The hatch's head goes through the brow, whose cut goes higher.
- **The size in between** (the owner, 2026-12-28, shown 20.8 m: "And what if we keep SOME bit of its belly, and the 4 deg nose down, and find an in-between like 23meters long"; "Like keeping one step to get in through the hatch, then one
  sstep inside for the flight deck?"). It works, and replaces the size and the floor above: 1.296 m to the unit, 23.0 m long; its floor 22 cm over the ground, its deck 22 cm over that, each the highest step one walks up (`sim::foot`, STEP). For that the pilot's eye
  goes from 0.46 to 0.40 of the unit up, its height over its own floor staying 1.39 m: the ship tipped, the windshield's foot is then seen 18 degrees under the horizon, as now (17.5; 22 with the eye left where it is). Its pod room some 5.2 m wide; 2.3 m clear
  between its seats, 2.1 beside them. Its belly is kept down to the ground, flat there, from the hatch to where the nose lifts off it. Its hatch is 10.5 % of its length: 9.4 now, 10.9 by the still.
- **The owner's yes** (2026-12-28, a line drawn on the side view: the back's lower edge level, the skids as high from end to end under it, the edge going up to the brow fore of them): "That sounds good, while keeping the back bottom level horizontally so we keep
  the landing skids / I'd say let's try it!" So the hull tips but for the rear shell's lip and band, that stay level as they are now; the shell between them and the ridge's top takes up the difference.
- **How it is built** (from 2026-12-28): 1.296 m to the unit; its own frame is level with the ground, that stays at −1.97, and the rear shell's lower edge, its band, lip, wings, skids, keel and the
  ways these move keep the measures they have. Only what is fore of it and over it tips, in `shape.rs` (`turned`, `tips`): 4° about the ground's line, laid flat where it would be in the ground
  (`lain`). The nose, the canopy, its panes and the nose's marks tip whole; `FRONT`, `BROW`, the side's two lines by how far out they are, `RIDGE` by its height, so that each meets the level lip.
  Rooms, level: the floor −1.80 as it was (22 cm over the ground), the deck −1.63 (22 cm more), the pilot's eye 1.43 m over it. The rooms are then 5.4 m wide: five bays of 1.10 m (1.24 before), the pods' halves a little slimmer, as tall as they were.
- **Its hatch as it was** (the owner, 2026-12-28, of a first try with its head let down to pass under the brow: "The hatch we had before the rework was fine, it just needed proper placement and to not
  shrink its top"): the same metres as before, 2.41 m high and 2.32 m across its shoulders. What gives way is what is over it: the cut in the brow goes up in an arch there, as on the owner's still
  (`hatch-open` in the show's references), the brow itself 14 cm higher at the most, the bay's wall leaning in as the hatch's face does (`shape::cut_at`, `RISES`, `bay::back_at`).
- **The step to its deck further fore** (the owner, the same day, on a picture of ours: "the step to get to the flight deck should be much further away"): level with the console's ends, 2.9 m further
  than the pod room's end; the floor goes on low between the two pairs of counters, the walls' foot leaning in to it where the hull is near (`room::STEP`, `SKIRT`, `brink`).
- **Three movements** (the owner, the same day: "separate the sliding part that's in front of the hatch from the wing animation / We should have wings, sliding part and hatch separate"): its wings,
  4.7 s, in two moves ([the recordings](hull.md#what-the-owners-recordings-show-2026-12-28)); its landing gear (the next line), with the panels that slide aside, 2.6 s, that waits for no wing nor they for it; its hatch, 3.6 s, that alone waits, till the panels are aft, which wait in turn till the hatch is
  in before they slide back (`moves::{WINGS, GEAR, HATCH, goes}`, `place_of`). At first, till its gear had them, it stood landed with its side whole, one press of the use key on its side sending both, one after the other,
  and one more both back. The side sheet's inner edge goes up to the brow's lip (`SIDE_IN`, `SIDE_SEAM`): tipped whole it left 84 cm open there, the hatch seen through it shut. In the Model Viewer each has its own box to tick. When it flies (T6): whoever takes off in it shuts its hatch first; nothing here does.
- **Its landing gear** (the owner, the same day: "I would add a new binding: landing gear / Separate from wings fold / That new binding will deploy/retract the landing skids and the two side sliding parts"): one movement of its own, the skids, the keel
  they need out of their way and both sides' panels. So as it stands both its bays are open, its hatch in the starboard one, and the use key opens that hatch alone.
  *How it goes* (ours, but for the owner's words): 2.6 s, the skids and the keel first, the panels after them, since these pass where the skids were drawn up, back the other way round. Hovering, it is where the key has it (J). In flight mode it is in, and the key does nothing there but say so. Nearer the ground than a metre, or coming
  down on it sooner than it takes to come out, it comes out by itself, and stays out as long as it stands. The hatch asked open with the gear in sends that out first; the gear asked in with the hatch open shuts that first. Its wings and it wait for neither the other.

How its shells, its panels and its wings lie over and in one another: [its hull by the model's lines](hull.md). Its console, its light, its seats and the panels by its doors: [its cockpit and its light](cockpit.md).
