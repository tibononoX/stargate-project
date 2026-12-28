# The Tel'tak's hull, by the model's own lines

A part of [its plan](../TELTAK_PLAN.md), T4g; its sizes and its stance: [measured](measured.md). In the code: `rust/forms/src/teltak/laps.rs`, `shape.rs`, `marks.rs`, `moves.rs`.

## What the owner asked (2026-12-28)

- On a crop of the model (`teltak-wing-flows`): "And I'll need you to rework the wings and the sliding part to match the whole shape better too".
- Drawn over a picture of ours: "Also, the "shells" layers should come above one another": each shell's fore edge thin, the one below going on in under it; no upright wall under either edge.
- On a crop of the model, lines drawn over it: "And pay close attention to those lines, it shows how parts can get inside each others properly": the wing's aft half in under the lip, the brow in under the rear shell, the wing's
  fore half in the aft one with a dark gap wider at its top, the side before the wing in under the brow, the wing's root in that side's end with a dark ring round it.
- "Those are better but make it match MORE"; then, of our lines drawn over the model's picture: "That's much better, and that's w good techniic to compare our model with the ref, but make it match 1:1".
- Of a small strip over the wing's top, first: "little wings that slides inward in the bigger backward sliding parts"; then, by their second recording: "And actually, this shows the little wings I told you about are actually fixed". So it is a
  fixed part of the upper sliding panel's outer corner: it goes aft with that, and in with nothing.
- "And the black part under the upper part is actually a shadow (colored in red) / Actual lines are green": under the brow's edge nothing is dark but by the sun; the brow's lower edge, the side's round fore edge and its foot are the lines there.
- "The nose and cockpit from outside might need readjustment too / And edges of the "shells" should be a rounder/less sharp at places"; then a drawing ("And see what I meant by more rounded edges") and a sketch over our own picture ("Very rough
  sketch to correct and show you what I meant"): the brow's lip one round arch over the windshield, no point in its middle.
- Of that done, over our picture, the brow's lip drawn in green, the rear shell's whole fore edge, from its middle out to the wing, in red: "You got the green roundness right, but a similar roundess should appear on the bigger part i outlined in red".
  On the model that one is flat, thin and pointed in its middle: the owner's drawing goes before the model there.
- "Some of the sliding wing/side parts still clip into the hull or each other, mend that": at no moment of their way does a wing, a panel or a skid go through the hull or through another of them, where one could see it.
- Over a frame of their recording, the open bay's outline drawn in green (`teltak-bay-outline`): "On this one you have a very good transversal cut of the shape at the base of the shells and sliding parts": along the brow's cut edge, down round
  to its fore corner; from that a short jog aft and round, then fore and down along the nose's end to a round foot; flat, then back up along the belly's edge; the keel's line under it. The hull's cut follows that line (done).
- Of the two panels open, drawn over the show's frame and over ours: "I think the pink side part is too big, and the green one above too thin, compared to the ref": the upper one stays further fore, a broad plate over most of the lower one. With it a line
  drawn over ours, from the brow's middle out: the brow's lip comes lower the further out it is, down to the nose's own edge, its corner right over the jog there.
- "both sides do slide back"; "The two folding stacked on themselves, with their sliding "ridge"": two panels a side, an upper and a lower, each on its rail.

## How it is matched

The model's five pictures (`teltak-side` and the others of the owner's folder of references) each have their camera worked out. Our own lines are drawn over them through it, and moved by a search until each lies on the picture's edge in all of
them at once: the shell's front, the band, the lip, the ridge, the brow's edge and its outer end, the little wing's edge, the wing's front, foot, seam and aft edge, the side's lines; then the marks laid on them. Over all they were 2.6 px off and
are 1.5; most under 1.3, the wing's outline some 2. (The model's pictures show it level: ours is compared level, then tipped 4 degrees nose down.) Then the real ship, as built, is put through the same cameras beside them.

*The nose and the canopy* were matched again the same way: the windshield's foot, the apron before it, that now runs straight into the nose, the side windows' frame, the side's lower edge.

Where it departs, knowingly: both shells' fore edges are round, and the rear one's middle an arch some 0.4 of the unit aft of the model's point, as the owner drew them; the panel's seam on the brow leans in more over the hatch, whose head slides out under it (the model's own would let it through the brow); the front of the shell is a hair smoother than read, as the pictures' edge wavers
by a pixel or two.
Two more, found with the moves and the open bay: the wing's two moves overlap by 1.5 s, not 0.7, its fore half lying flatter as it goes in, or one of them would come out through the inlay or the
belly; the lower panel, open, is some 0.2 of the unit higher at its aft end than on the show's frame, where it hangs under the lip: lower, it would come out through our underside.

## How the parts lie in one another (`laps.rs`)

- *The rear shell over the brow*: its face stops a little short of its edge and rolls over to it, fuller by the band and by the lip (`face`, `rolled`, `ROLLS`, `ROLL`), thicker to its middle (`RIM`); the brow goes on in under it, its gold and its seam
  and all, and is seen there. So a round costs two rows of triangles, lit as one round thing.
- *The brow over the nose*: beside the canopy the nose goes on up in under it, out to where the hull is cut, and in under the side's edge all along their seam.
- *The little wing*: a fixed part of the upper panel, from under the brow's outer end down over the wing's top.
- *The panels*: the brow's outer foot, and the side before the wing under it, cut off along the brow's seam. Open, they are aft under the rear shell, one within the other.
- *The bay behind them* (`bay.rs`), alike to port and to starboard, but for the hatch. The hull is cut there (`shape::cut_at`) in one plane that leans in by its foot and arches by its head; round the cut a rim (`fitted`), along the brow to its
  round end, then along the nose's end (`laps::nose_end`) to its round foot; the belly keeps a sill by it (`SILL`).
- *That nothing goes through anything* is held by `forms/tests/teltak.rs`, `nothing_that_slides_goes_through_another`, at thirteen moments of either move. The ways themselves: `moves.rs`, `Slides`.
- *The wing*: one roll round its front, its tip and its foot; its fore half's aft end in a groove of the aft one; its root a pin in the socket of the side's end; its aft half's top in under the lip.

## What the owner's recordings show (2026-12-28)

Two of them, kept with the references (`clips/tel-tak-fly-by-and-landi_tel-tak.mkv`, `clips/teltak-moves-2_tel-tak-wings-landing.mkv`), read frame by frame:

- *The wings*, 4.7 s in all: the fore half slides into the aft one, 2.3 s; then both rise into the hull, 3 s, the two overlapping by 0.7 s.
- *The panels*, near the ground: both of a side go aft next to each other, 2.7 s; as it takes off they close first, 1.7 s, and only then do the wings come out. The lower one's fore end, round, is 0.5 to 0.8 m ahead of the upper one's. (Ours by the still of the bay, the owner's outline over it: from beside, their ends within a foot of each other, the lower one's ahead as one sees it from before the bay.)
- *The open bay*: near black. Two long hollows, round at their fore end, a pale rail round each, that a panel runs on; between them a band of works, a rod right along it with a coupling and two sleeves; under the lower one short uprights in pairs; two pipes
  with a cylinder each go into its fore end. A pale rim all round, as thick as the hull there. Ours: `HOLLOWS`, `RAIL`, `ROD`, `PIPES`, `UPRIGHTS`, by its proportions, our own shapes; to starboard they stop at the hatch.
