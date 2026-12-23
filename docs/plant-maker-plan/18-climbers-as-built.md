# 18. Vines and lianas, as built

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). Slice 8 of [part 12](12-the-later-slices.md), built on 2026-12-23, on the owner's go for the
night, relayed. How climbers climb and hang, and what the research asked: [part 11](11-vines-and-lianas.md). Where it lives in the code:
rust/docs/systems/a-tree-meshed.md (made), trees-drawn.md (drawn), a-worlds-species.md (which trees have them).

## What there is now

- **Nine forms** (`forms::climbers`, one table, `RANGES`), each to be asked by name (`Climber::of`):

| Form | What it is | Where |
|---|---|---|
| liana | ropes from the boughs to the ground, thicker at the foot, some looped bough to bough; round, ribbon, ladder or cable; leaves over the crown | always warm: jungle, monsoon forest the most |
| twiner | thin stems wound round the trunk at the angle its thickness gives, leaves along them | mild woods, on six worlds in ten and some of their trees |
| ivy | a leafy coat on the trunk | mild woods |
| shingle climber | flat overlapping leaves pressed to the trunk | wet and always warm |
| beard lichen | strands under the boughs | cold and cool damp woods, needled trees the most |
| hanging moss | long drapes under the boughs | swamp and cloud forest trees |
| perched rosette | bird's nest ferns, bromeliads, on the trunk under the crown | wet and always warm |
| shelf fungus | brackets on old, ancient and dead trunks | any damp wood |
| aerial roots | bunches of cords hanging plumb to the ground | wet and always warm |

- **A tree kind's own**: three forms at most, by its host's sort (broad, giant, needled, mossy, swamp) and its role's place. None on palms, tree
  ferns, bamboos, cacti, a savanna's or a dry hill's trees, the tide's; none where it is dry or open; where it is cold, beards and shelves alone.
- **Each tree its own share**: its model carries all its kind may have, each thing with its number; a standing tree draws those its own chance
  allows (`climbDraw_`, from its turn and size), so trees of one model are bare, half laden and laden side by side. None on a sapling or a fallen
  tree; ivy, beards, moss and twiners from half-grown on, ropes, rosettes and shingles once grown, shelves on the old. In its pictures leaves and
  strands are thinned to the kind's mean.
- **Colours**: leaves and moss in the world's own pigment by its star, ivy and shingles green all year, others with their place's season; lichens
  and fungi in their own.
- **Counted**, of 40 worlds of seed 1 to 40: 33 have trees, 31 of them some climbed; of 670 kinds of tree, shelves on 137, rosettes 109, lianas 94,
  ivy 76, shingles 65, beards 64, aerial roots 57, moss 41, twiners 30. 91.5 of 100 twine right-handed over 540 climbers.
- **Cost**: out of its tree's own triangles (`LIMITS`), 2,548 at the most and 850 at the middle level over the 99 climbed models tested; no slot, no
  thing's number, no picture, no draw of its own. On the card: nothing that shows ([part 22](22-what-it-costs.md)).

## What differs from part 11

- **No overlay for the thinner ropes, no laden runs**: all of it is in the host's model, and the corner shader drops what a tree does not carry. It
  touches neither `forest.rs`, `pool.rs` nor `Run`, and a laden tree costs no second draw. Its price: a rope under 5 cm is in the pictures too.
- **Each tree has its own load**, which part 11 gave to ages alone.
- **The ball counts the climbers** at both levels, not without them: a liana passed the bare tree's by a hair, a dead tree's ivy at its middle level
  by a twentieth, and would have gone at the view's edge. The crown's box is its leaves' alone, as before. A climbed tree has a few leaf cards fewer,
  so its bounds move by 0.06 of its ball at the most.
- **Their tones are in the model**, not at the end of `World_`: a climber is its host's kind's, and its year goes with its material.

## Found on the way

- **Moss of one green on every world**: the mossy mound under a fallen tree's roots, and the small plants' hummock, in their own commit (BUGS.md); the
  hanging moss took the world's pigment before it was committed.
- Its shelves edge on and its rosettes inside the crown could not be seen: shelves have a rim and a hoof under them, rosettes sit on the trunk below
  the crown.

## Not done

- Veils on edge trees, stranglers, rattans, dry vines, climbers on cliffs and ruins; spans between trees (O19).
- Climbers on palms (0.16 of them carry lianas in the wild).
- A Nature Viewer page for them, the Ascended Editor's: `forms::climbers::{FORMS, Climber::of}`.
