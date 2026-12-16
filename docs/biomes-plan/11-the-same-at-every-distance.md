# 11. What grows, the same at every distance

Part of [the biomes plan](../BIOMES_PLAN.md). The owner's rule (2026-12-14; terrain rule 9, decision 12; LOOK_RULES "What grows, in 3D"): each grass
type and each tree has its own far forms, made from it: a grass type its own cards, its blades gathered into them and the cards into larger ones farther
off; a tree its own octahedral impostor, the trees gathered into chunks farther off, as the grass is; their leaves' colours and accents (heads, straw,
flowers, fruit, autumn colours) through every level, in their season.

## Where it stood (2026-12-14)

- **Grass** (turf.ts, grassCards.ts): blades to 32 m in three bands, then cards in rings each twice as far and twice as wide, each of more tufts
  (4, 16, 44, 120 a picture), to the grass's reach (200 to 1000 m by the setting), then the ground's painted blades and its colour. The cards' pictures
  were one set for all grass types, a meadow's blades in one grey tone: a type changed only its cards' height, how many there were and one tint over
  a whole card; no straw blade, no seed head in them.
- **Trees** (forest.ts, trees/glTrees.ts, canopy.ts): each kind's own octahedral impostor (12 by 12 views), baked in full leaf; full model to 18 m,
  middle to 60, impostor to 400, then a dot each, one view of its far picture, to the trees' reach (3 to 8 km), the land's painted woods past it.
  An impostor keeps its kind's mean tint and its leaves' share; flowers and fruit only on the models; a dot its wood's leaves alone. Nothing gathers
  trees together: a dot a tree to 8 km. The land's painted woods are one mean of a woods' four trees, in its covers' canopy tone.

## The phases

1. **Each grass type's own cards** (done 2026-12-14): its pictures painted by its own numbers (GRASSES: its blades' width and lean, its bunches, how
   thick it grows, its seed stems with their heads, its dead blades), 224 pictures in all (7 types, 4 kinds, 8 of each; some 10 MB); a third channel
   says how straw each pixel is, so each blade keeps its colour, a head its pale panicle; far off, where the pictures melt into one colour, that colour
   what it is seen as, read in the game (grassSeen.ts, 2026-12-16; at first its pictures' own straw on the whole, half of what one sees). Painted a grass type a beat as the world loads (66 ms each; 460 all at once).
2. **Trees' colours through every level**: an impostor and a dot their kind's own tint, its leaves' share, its flowers and its fruit (their colour and
   share, sprinkled over its leaves' pixels as its models have them), its autumn's colour; the land's painted woods each cover's own trees, not the
   woods' four. *Impostors and dots done 2026-12-14* (treeYear.ts `kindYears`, `YEAR_PIXEL_GLSL`: a leaf's pixel a fruit, a flower, a leaf or fallen
   by the models' own rule, in cells of 35 cm, a dot's in sixteenths of it; a dot's leaves its kind's tint). *The painted woods done the same day*
   (canopy.ts CROWN_SHARES, measured at world 3000's test places, and coverCrowns: each wooded cover's own trees' crowns, their tints now, their
   flowers over them; a beach's as the woods'). Phase 2 done.
   *The near impostors sharpened the same day* (each tree stretched to fill its pictures, baked twice as fine, its three pictures read by their depth):
   pictures at 96 px (140 MB more) and the middle level drawn farther (the trees' time 4.8 ms against 1.75) measured, and the owner kept it as is.
3. **Trees gathered farther off** (done 2026-12-14, forestGroups.ts): past where their dots are some 7 px apart the trees thin out, each by its own chance,
   and each left stands for its neighbours, drawn as a group of 4, 16 or 64 of its wood's trees (as many trees on the whole), every one left a real tree
   where it stands; the groups' pictures baked once from the trees' far pictures, each cover's, led by a broadleaf or a conifer as the tree left is, seen
   from four heights, each pixel's kind kept so that each keeps its year (11 layers of the far pictures, 17 MB). World 3000 from 500 m up: the trees'
   time 1.35 ms against 1.6.

Each phase compared before and after from the same places (a meadow, a steppe, a savanna, woods, an evergreen forest), and its cost measured.
