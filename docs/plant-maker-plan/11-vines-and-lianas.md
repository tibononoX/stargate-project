# 11. Vines and lianas: what climbs trees and hangs from them

**Built 2026-12-23; as it was built, and what differs: [part 18](18-climbers-as-built.md).**
Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). As the flora wants them: [flora/12](../flora/12-jungle-low-plants.md), "What hangs on trees:
parts, not models" (`liana`, `hangingMoss`, `perchedRosette`, `brackets`, `ivy`, the moss coat); how many trees carry them in
[biomes-plan/08](../biomes-plan/08-what-grows-in-each.md) (the jungle's "one tree in two"). This part adds how climbers climb and hang, their kinds,
and how the game puts them on its grown trees. What trails on the ground is part [10](10-small-plants.md)'s; brambles are part [09](09-bushes.md)'s.
Sources: [flora/21](../flora/21-sources.md). Code read at rust-conversion's 1fb5a3c0 (2026-12-22), lines as there; nothing built or run. ~: unsure.

## What there is

- **Rust has no climbers**: nothing hangs on a tree or climbs it; the web game's, on its hand-made trees, were never brought over and are no
  measure of these (the rework, part 01). Moss on bark is paint, full at the foot and gone at 0.6 + 3·moss m (`flora.wgsl` l.564).
- **The skeleton is dropped after meshing**: `mesh::tree::made` grows a tree (`grow::one::grown`), meshes it (`tree_from`, l.289-311) and lets the
  `Skeleton` go; `Made` keeps of it only `tall`, `foot`, `perch`, `end`. The pool asks `made(&whole, 0, age).packed()` for tree 0 of each kind and
  age (`desk/src/pool.rs` l.117) and keeps a model. `tree_from` calls `Meshing::mesh` (l.234) once a level: `lay_wood`, then `woody` (l.252: the
  thin wood as tubes, `Laid.tubes`, points and radii along a line; the thick wood as tapered capsules, `Laid.segs`), then the leaves (l.253); then
  it takes the crown's box from the leaves' materials and the ball from every corner (l.295-307). The wood is drawn where laid, not where grown.

## What climbers are

- **How they climb** [F218] [F219] [F217]:

| Way | Share (central Amazon) | Supports it takes | Where favoured |
|---|---|---|---|
| Branches twining in the crowns | 0.60 | over 12 cm; crown to crown | the canopy |
| The main stem twining | 0.22 | under 16 cm | everywhere warm |
| Tendrils | 0.18 | under 7 to 10 cm | edges and gaps, where small trees are |
| Hooks and spines | 0.005 | none: leaning on one host or a few | disturbed edges (rattans, bramble) |
| Roots, sticky pads | (ivy, aroids) | any, walls too | wet, weakly seasonal places; big rough trunks |

  A searching shoot bridges 0.3 to over 3 m between supports, 0.95 on the mean. At a forest's edge 1.4 times as many stems, more of them small.
- **Twining** [F219]: 92 % twine right-handed (anticlockwise seen from above), the hand fixed by the species. The stem rises steeper on a thin
  support: 67.6 to 75.1° from the level at 1 cm, 57.6 to 68.3 at 2.1, 51.5 to 62.0 at 3.3, 50.8 to 54.9 at 4.1; its turns π·D·tan α apart, 7.6 to
  11.8 cm on a 1 cm stick. **No constant curl**: its own source rejects it. Twiners twist into ropes of up to 7 shoots (honeysuckle), 15 (hop).
- **A liana's life** [F217] [F219]: it climbs from a gap's edge on small supports, links 1.56 crowns on the mean (a 51 cm *Entada* 49), and sprouts
  again when its host falls. Its leaves lie on the host's crown; none on the hanging stems. Ropes partly taut, partly coiled; **cords hanging
  plumb are more likely aerial roots**. Ribbons, and the monkey ladder: a half-wave a node, some 5 to 7 cm, never in the first 30 to 70 cm; old
  stems 2 to 3 cm thick, parting into two wings.
- **How many** [F217] [F218] [F220]: on Barro Colorado 1,350 stems of 1 cm or more a hectare (944 rooted apart): 50 % of 1 to 2 cm, 42 % 2 to 5,
  7 % 5 to 10, 0.9 % 10 to 20, 0.05 % over 20; 74 of 5 cm or more, 8.6 of 10 cm or more (some 1 canopy tree in 20); the largest 55 cm.

| Share of trees carrying lianas | |
|---|---|
| Congo, semi-deciduous | 0.17 |
| Central Amazon, wet | 0.34 inside, 0.405 at edges |
| Barro Colorado | 0.30 to 0.50 (1967 to 1984); 0.75 in 2007, after lianas grew in number |
| Bolivian liana forest | 0.86 |
| A wet forest, by trunk: 10 to 20, 20 to 40, over 40 cm | 0.54, 0.61, 0.73 |
| Palms; a swamp forest; temperate woods | 0.16, mostly on the trunk; 0.08; ~0.25 |
| The New Forest's crown ivy, browsed | 0.04 to 0.12, the lowest 2 m bare |

  A laden tree holds 5.9 lianas (1 to 20); of laden crowns, 21, 23, 36 and 20 % are covered in the four classes from a quarter to all.
- **Climate** [F218] [F221] [F222]: more lianas with a longer dry season and less rain; root climbers where it is wet and the seasons weak. In a wet
  forest lianas keep their leaves through the dry season, in a strongly seasonal one they drop them with the trees. None in high grassland, raised
  bog, wind heath, salt meadow or open water. Ivy stops near the −2 °C winter line, climbing hydrangea takes −34 °C [F220]; a woody climber to 15 m
  in mangroves, a small clematis at the taiga's edges [F222].
- **Aerial roots and stranglers** [F221]: roots grow 9 mm a day in the wet season (over 20 when intact); from 10 m an aroid's take 1.2 years and
  18 % arrive, a *Clusia*'s 2.2 years and 87 %; their plants sit 1.6 to 22 m up, most in cloud-misted mountain forest. Strangling figs go by stages,
  a third of species to the last, the host gone.
- **Beards** [F222] [F71]: the taiga's are horsehair lichens of 10 to 15 cm and pale ones to some 40 cm; the long ones only in humid old growth and
  on coasts; Spanish moss to 6 m in warm swamps. **Ivy** [F220]: to 20 to 30 m; lobed young leaves, whole adult ones on shoots standing out in sun.

## The kinds, by how much they show

| | Kind | After | Where, how much | Made as |
|---|---|---|---|---|
| 1 | `ropeLiana` | woody twiners, tendril climbers; ribbons, ladders on one world in ~3 | jungle, monsoon forest (the most), warm evergreen forest, gallery forests, by the load above | ropes over 5 cm ~ and a leafy cloak on the crown in the mesh, the thinner ropes apart |
| 2 | `ivyCoat` | ivy, climbing hydrangea, aroids' shingles | mild woods (0.05 to 0.9 of trunks), wet jungle and cloud forest trunks | in the mesh |
| 3 | `beard` | horsehair and pale lichens, Spanish moss, mosses | taiga 10 to 40 cm, wet mild woods, warm swamps to 6 m | in the mesh |
| 4 | `perched`, `brackets` | bird's nest fern [F72], bromeliads; shelf fungi (part 05 left them here) | jungle and cloud forest forks; old and dead trunks | in the mesh |
| 5 | `aerialRoots` | aroids', *Clusia*'s, figs' roots | jungle, cloud forest's curtains | ropes hanging plumb, apart |
| 6 | `veilVine` | clematis, hop, honeysuckle, kudzu | every warm or mild wood's edge, banks, gaps | later: edge trees turned to their gap |
| 7 | `strangler`, `rattan`, `dryVine` | figs, *Calamus*, leafless desert climbers | jungle, monsoon; wet tropics; thorn scrub on 1 bush in 10 to 50 ~ | later |

## Genes, and what draws them

| Gene | Range | Drawn by |
|---|---|---|
| Way | the five above, by the shares of the place | the world; tendrils at edges, roots where wet |
| Hand | right 0.92, fixed by the species | the climber's seed |
| Twining angle | by the support's thickness, the table above | its host's wood |
| Girth | from Barro Colorado's spread (8 % over 5 cm); a species' largest 10 to 55 cm; herbs' 0.2 to 0.3 cm | the form |
| Taper | 0.7 to 1.0 from foot to crown ~: thicker at the foot | the form |
| Section | round; a ribbon; a ladder of 5 to 7 cm waves; a cable of strands | the form, one world in ~3 for the flat ones |
| Ropes a laden tree | 1 to 20, some 6 | the tree's draw |
| Load | the forest's share × a world's 0.3 to 1.5 ~, rising with the trunk; palms 0.16, on the trunk | the place's rain and dry season |
| Cloak | a quarter to all of the crown, by the classes above | the place |
| Coat | 0.1 to 1 of the trunk; an adult bush 0.5 to 2 m out above ~ | the place's wetness and light |
| Beard | 10 to 40 cm (cold), to 6 m (warm swamps) | the place's air |
| Feet, coils | 0 to 10 m out ~, within the crown's reach; 0 to 3 coils at a foot ~ | the tree's draw |
| Leaf, year | 5 to 20 cm ~ (ivy 5 to 10); evergreen, green in the dry season or bare with the trees; autumn red; flowers, pods to 2 m | the form; the place's year |

Ranges in one table (part 08). Salts 6140 to 6159, the world's forms with its seed, each tree's with its species'. They sway with the tree that bears them ([part 21](21-the-wind.md)).

## How it is made: the four questions

- **How a vine reaches a tree's skeleton.** In `Meshing::mesh`, once a level, **after `woody` and before the leaves** (`tree.rs` l.252-253), while the
  `Skeleton` and the laid wood are at hand: a new module, `forms/src/mesh/climbers.rs`. Nothing more is kept after: no skeleton in `Made` or
  `Packed`, no tree grown twice (some 50 ms); only the ropes' anchors, as `perch` is carried. Each joint tells `p`, `r`, `parent`, `main`, `sides`,
  `order`, `bare`, `broke`, `head`. Ropes hang from boughs (`order` 1) to the ground as solved curves (Methods), their feet 0 to 10 m out: two
  laden crowns in three have nothing on their own trunk [F218]. The others' ropes climb it at the wood's radius plus their own, a twiner only
  round supports thin enough for its way, at the angle their thickness gives; bare and broken joints skipped. **How a rope meets the wood**: on
  the thick wood, the nearest point on a tapered capsule (`segs`) is one formula; on the thin wood, a tube (`tubes`) is the same formula along each
  of its pieces, point to point, radius to radius; no search structure. A coat grows over both, leaves facing out.
- **Within `LIMITS`**, twigs still last (`packed.rs` l.62-64): what climbers take comes out of the leaves' cards, which count what is laid before
  them (`leaves.rs` l.152). Climbers have **materials of their own**, painted by a call of ours in `flora.wgsl`'s painted functions, put there by
  a line of `lean.mjs` (part 01): the crown's box, taken after the meshes from `mat::LEAVES` alone (l.296), leaves them out as it is; the ball
  (l.307, from every corner now) is taken without them; a foot's reach is shortened where a rope would leave that ball.
- **Off by default**: an optional `climbers` in `Matter`, read as `frond` is (`serde(default, skip_serializing_if = "Option::is_none")`), with its
  own salts: the 888 meshed and 2,891 grown trees of today's answers stay to the bit. **A world's own**: one form of each kind from its seed
  (five kinds in slice 8); each species takes them **by its role's place** (`TreePlace`, which `whole_of` is given: the mean climate and cover
  its kind was asked for), so a kind that stands in several covers carries the same masses in each (a birch's beard in a bog as in its wood ~);
  the thinner ropes apart follow each stand's own place (below). Their forms being a world's, **their tones and year are the world's numbers**,
  at the end of `World_`, filled in `numbers::with` (part 01): an evergreen ivy does not fall with its oak's leaves. **Their cost**: no slot,
  thing number or picture of their own, their triangles out of each model's `LIMITS`; the thinner ropes' overlays ~1 MB a world ~, the forms'
  numbers tens of bytes each; twice once made ahead and two held (part 01).
- **In its host's mesh, or apart.** **Masses go in the mesh**: coats, cloaks over crowns, beards, perched rosettes, brackets; **and the ropes thick
  enough to be seen past the middle level**, over 5 cm ~ (a pixel at 60 m on a view 2,560 px wide ~; 0 to 2 a laden model). They are then in the
  pool's model of their kind and age, its middle level, its far pictures, dots and groups, the woods' colour from afar and both sun maps. One
  species a kind a world and the pool's tree 0: **every tree of a kind and age carries the same**, so the load is told by ages, laden from the age
  the forest's share asks ~. **The thinner ropes go apart**: an overlay of each pool model at its two near levels, drawn for each standing tree
  whose own draw says laden (its place's hash against its place's load ~).
- **Laden runs, no bit**: the near lists are grouped by tree, level and laden, not tree and level (`desk/src/forest.rs` l.256, the shade's l.135);
  `Run` gets `laden` (`draw/src/trees.rs` l.43) and `draw_with` (l.223) draws a laden run's overlay after its model. `Stood.which` and all its
  readers stay as they are: the near passes (`trees_corners.wgsl` l.12, l.16; `trees.wgsl` l.21; `trees_early.wgsl` l.16; `shady.wgsl` and
  `shady_corners.wgsl` l.12), the runs (`forest.rs` l.127, l.238; `trees.rs` l.122, l.226), the far tiles' `stood` (`afield.rs` l.154, its kinds'
  mask l.222) and their passes (`afar_corners.wgsl` l.10, l.28; `dots_corners.wgsl` l.11; `shadow_corners.wgsl` l.10).
- **Nothing pops where the pictures take over**: the overlay's ropes, a pixel or less at 60 m, fade by their width from 2 to 1 px ~ (over the
  held width of Methods), so little is left as the middle level gives way (54 to 66 m: `LEVEL_AT`, `FADE_OVER`). A laden twin with pictures of
  its own would need `Afar`'s 217 and the per-kind tables widened: not taken. Fallback, should the model's ropes cost too much: girths capped at
  5 cm ~, none in the model.
- **What crosses between trees.** **Nothing, in this slice**: each rope is its host's, from its crown to the ground. A liana links 1.56 crowns on the
  mean, but in a closed canopy those links are up in the crowns, short and unseen from below; the loops one sees hang at gap edges and river banks.
  Those spans come later if the owner wants them (O19): one instance a rope (two anchors on two crowns' undersides, its curve, radius and seed,
  some 40 bytes) drawn from one template; its own ball (the chord's middle lowered by half the sag, half the chord plus the sag wide), filed under
  its lower anchor's tile, made on the jobs' thread with the tile; a new program, and its row in `ASKS`.
- **Its culling.** Masses and ropes are culled **with their host**: its ball, the skyline (`forest.rs`), its levels and pictures (`LEVEL_AT`,
  `PICTURED`). No new program, no new row in `ASKS`. Ropes stay inside the host's ball: a loop outside would widen its pictures' square and shift
  its levels (`forest.rs` l.233). They start under the crown, hidden in it above. Never thinner than a pixel: clamped to half a pixel, the rest
  faded by a dither the smoothing resolves, as the levels' fades are. The model's ropes cast in both sun maps as its wood does; the overlay's of
  3 cm and more in the near one, drawn there as the middle level is, by the shade list's laden runs; none in the far one.

## Where, and only where life is

| Biome | What climbs there |
|---|---|
| Jungle, monsoon forest | ropes (monsoon the most), aroid coats and roots, perched plants; veils at edges later |
| Cloud forest | root coats, curtains of aerial roots, beards; few ropes |
| Swamp forest | ropes on ~0.08 of trees |
| Mild woods, mediterranean valleys | ivy; veils on edges later |
| Temperate rainforest | beards, moss; supplejack thickets later |
| Taiga | beards only |
| Mangrove, tundra, alpine, bog, heath, salt, open water | none |

- flora/12's "never a liana on a conifer of the cold" becomes a rule of climate, not of the tree's build: none where it is too cold or too dry.
- **Never on a world without life**; beards never in dry air (the place's wetness).

## Tested

- No climber on a bare world; a kind's masses only where its role's place takes them (tested at that place), the thinner ropes on no stand in a
  biome of none or past its cold; the twining angle within the table for its support; 92 % right-handed over 1,000 seeds; ropes thicker at the
  foot; none outside the host's ball; within `LIMITS`, leaves cut to make room, and 5 ms a model ~; twigs still last; the crown's box and the
  ball the same with climbers on as off; a rope on a tube and on a capsule at the wood's radius plus its own;
- ropes over the cut in the model, so in its pictures, none under it; the overlay's ropes faded to nothing by the middle level's end;
- a laden run drawn with its overlay, an unladen one without, at both levels and in the near sun map; the far tiles' `stood` the same to the byte
  with climbers on; the trees of today's answers unchanged with climbers off; the same seed, the same climbers; two seeds apart.

## Methods (not in render-tricks/06, full)

- **The hanging curve** (read: [Catenary](https://en.wikipedia.org/wiki/Catenary), [Zucconi](https://www.alanzucconi.com/2020/12/13/catenary-1/)):
  for a span h, a rise v and a length L, solve √(L² − v²) = 2a·sinh(h/2a) for a; one root; Newton in 3 to 5 steps. Equal segments in closed form:
  x(s) = x₀ + a·asinh(s/a + sinh((x₁ − x₀)/a)). It lies in a plane: no twisting frames. Slack as a gene: sag ≈ c·√(3(L/c − 1)/8) for a chord c.
- **Climbing rules** (read: Luft's [ivy generator](https://graphics.uni-konstanz.de/~luft/ivy_generator/), its Blender port, Greene's
  [voxel space automata](https://faculty.cc.gatech.edu/~turk/bio_sim/articles/voxel_space_automata_89.pdf) of 1989, Benes and Millán's
  [climbing plants](https://www.cs.purdue.edu/cgvlab/www/resources/papers/Benes-2002-Virtual_Climbing_Plants_Competing_for_Space.pdf) of 2002,
  Knutzen and others' [ivy](https://www.cse.chalmers.se/~uffe/xjobb/iwait2009-paper.pdf) of 2009): a step = a main way, chance and a pull to
  the nearest surface, gravity after a free length, death after floating too long; branches at 35 to 40°, radius ×0.97 a segment; none where the
  light is under 0.3. Luft's and Blender's code is GPL: the method only, written again.
- **SpeedTree's vines** (read: [vine generator](https://docs.unity.com/en-us/speedtree-modeler/10/vine-generator)): drawn to a mesh, then crawling
  on it; their droop relaxed as a chain against the model and the ground, pinned at its ends.
- **Never thinner than a pixel** (Persson's "phone-wire" anti-aliasing, 2012, quoted): a radius held at half a pixel, faded by true over held width.
- **Swaying later** (read: [the hanging chain](https://scipython.com/blog/the-hanging-chain/)): a free end once in 5.23·√(L/g) (5 m: 3.7 s), a loop
  of sag d in 5.66·√(d/g); quicker on a heavy world.
- **Costs** (reckoned): a rope of 16 segments of 6 sides 192 triangles, 48 at the middle level (8 of 3); 4 ropes 768 and 192, some 6 and 5 % of
  a grown tree's 12,000 and 4,000; an ivy coat 1,500 to 2,500 ~. Far Cry 5 kept its vegetation to 10,000, 2,000 and 600 triangles a level (read:
  [80.lv](https://80.lv/articles/far-cry-games-reusable-assets-and-vegetation-workflow)); vines as props of their own broke other games' budgets
  (quoted).

## What the research corrects

- flora/12 `liana`: ropes from the crown to the ground, thicker at the foot; loops between trees at gaps and banks only; 1 to 20 ropes a laden
  tree (some 6), a rope 192 triangles near (not ~150 for 3 to 6).
- flora/12 `hangingMoss`: the taiga's beards are 10 to 15 cm (pale ones to 40), its long beards only in humid old growth and on coasts.
- flora/12, "never anything on a palm's smooth trunk but a rosette": palms carry lianas, 0.16 of them, mostly on the trunk.

## Not done here

- Veils on edge trees, stranglers, rattans, dry vines, climbers on cliffs and ruins (a thing at a cliff's top hanging down, later); spans between
  trees (O19).
