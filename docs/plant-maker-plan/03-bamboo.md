# 03. Bamboo

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). The clump as the flora wants it (size, outline, year, wind) is in [flora/11](../flora/11-jungle-trees.md)
(`bamboo`); where and how many in [biomes-plan/08](../biomes-plan/08-what-grows-in-each.md): 40 clumps a hectare over half the monsoon forest, a thin
bamboo in the cloud forest. This part adds how a bamboo is built, its kinds, and how the game makes them. Sources: [flora/21](../flora/21-sources.md).
Code read at rust-conversion's 1fb5a3c0 (2026-12-22), its lines as there; nothing built or run. ~: unsure.

## What there is

Kind 18 in the Rust game: placed in the monsoon forest alone (the top fifth of its draws, `kinds.rs` l.145, `jungleOf`), never dead, a reach of
3.9 m and a thickness of 0.4 m by hand (`BY_HAND`, `trees.rs` l.67), **and nothing drawn**: the old hand-made model was not moved (part 01) and
stays behind. This one is new, made from the world's seed and climate; the web game's is no measure of it (the rework, part 01).

## What a bamboo is

- **Some 1,670 species** [F167], from 50° N to 47° S and up to 4,300 m; none in deserts, steppe, tundra, salt or mangroves [F158] [F159]. The
  hardiest take −29 °C, many tropical ones die near freezing; moso some −15 °C ~, *Guadua* −2 [F158] [F162].
- **A culm never thickens**: it comes up at its full width and reaches its height in one season, then branches. Asian bamboos take 60 to 120 days at
  10 to 30 cm a day [F159], moso up to 119 cm in 24 h [F158]; *Guadua* about six months at up to 21 cm a day [F162] (a grower's page: indicative).
- **Height against width**: H ≈ 3.3 · d^0.7 (H in m, d in cm at the foot, ± 40 %), a fit to the sizes below ~; × g^(-1/3) on other worlds.

| Bamboo | Height | Culm | Source |
|---|---|---|---|
| *Sasa* | 1 to 2 m | ~0.5 cm | [F168] |
| *Pseudosasa amabilis* | 4.9 m | 2.1 cm | [F160] |
| Moso | 9.7 to 17.5 m, to 28 | 9 to 11 cm, to 22 | [F158] |
| *Guadua* | 15 to 25 m, to 35 | 9 to 13 cm | [F162] |
| *Dendrocalamus giganteus* | to 30 m | 18 to 25 cm | [F159] |
| *D. sinicus* | 20 to 30 m, 46 a record | 20 to 30 cm | [F166] |

- **Internodes**: grown culms of 4.9 to 11 m have **29 to 58**, 16 to 22 cm on the mean, the longest 30 to 40 cm, at **0.4 to 0.5 of their count**;
  the longest's number rises as the culm grows (5 to 28 in moso); their lengths added up follow a skewed S (the modified Brière curve fits best)
  [F160]. The first few at the foot are short, 1 to 10 cm ~. *Guadua* has some 75 in 20 m.
- **Nodes**: *Phyllostachys* swollen, a ridge above each; the internode grooved above each branch, **on alternate sides**; branches usually three,
  the middle one small or none, the other two markedly unequal [F161]. *D. giganteus* not swollen, roots in the air at its lower nodes [F159];
  *Guadua* banded with whitish hairs when young [F162]; a white ring of wax under the node on some ~.
- **Sheaths** wrap each young internode, then fall [F159] (every *Phyllostachys* [F161]), or stay (*Sasa* ~); spotted brown or purple on moso [F158].
- **Branches** come once the height is reached: from mid-culm or its upper third in *Bambusa* and *Dendrocalamus*, several or many a node, one leading
  [F159]; moso's first at some 30 to 45 % of its height ~ [F158]; *Guadua* 4 to 12 thorny branches on its lowest quarter, 3.8 m long (to 6 to 8), then
  leafy ones from half its height [F162].
- **Leaves** 8 to 18 a twig in the clumpers of South-East Asia, 2 to 4 in moso [F159] [F158]: moso's 4 to 11 × 0.5 to 1.2 cm, *Guadua*'s 13 to 21 ×
  1.4 to 3.2, *D. giganteus*' 20 to 40 × 3 to 7 [F158] [F162] [F159]. Lit as one mass.
- **Colours**: young culms powdered white with wax; old ones grey-green; black from the second year in *P. nigra*; golden, or golden striped green ~.
- **Clumps or groves** [F159]: short necks make tight clumps; long necks open ones (*Guadua*'s 1 to 2.5 m); running rhizomes make groves of single
  culms, moso's **2,000 to 4,700 a hectare**, some 1.5 to 2.2 m apart [F165]; *Guadua* groves 3,000 to 8,000 [F162]. A tree-like clump adds 5 to 10
  culms a year (to 20), a shrubby one 50 to 100 [F159].
- **Flowering**: a whole stand flowers together every few decades, then its culms die. *Melocanna* every **48 years**, moso at **67** over three years
  [F164]; *D. strictus* 20 to 65, *P. bambusoides* some 120 [F159]. The Amazon's *Guadua* dies back in patches of **85 km²** on the mean, the largest
  6,162 [F163]: some 10 to 80 km across. One world in some is caught so: straw-yellow tracts (flora/11).
- **Under the trees**: dwarf bamboo covers the floor of 89 % of Hokkaido's forest [F168]; the Afromontane and Andean belts have their own ~.

## The kinds

**One bamboo a world** (one species a kind; slot 18, every tree slot being used: part 01), its form drawn by the seed among those its role's
place allows. **Its cost**, as any tree species': some 11 MB of pictures on the card, made with the pool on the jobs' threads (at most a tree's
76 ms an age, 0.5 s); its form's internode profile in the world's block (some 32 numbers ~); twice once made ahead and two held (part 01).

| Form | After | Culms | Built | Where |
|---|---|---|---|---|
| `thicket` | *Bambusa vulgaris*, *D. strictus* | 20 to 60, 8 to 20 m × 4 to 10 cm, a loose clump | branches at most nodes; leaves 10 to 25 cm; arch 0.2 to 0.4 of its height; drops many leaves in the dry season | monsoon forest, savanna rivers |
| `giant` | *D. giganteus*, *D. asper* | 20 to 60, 20 to 30 m × 15 to 25 cm, dense | branches from mid-culm, one leading; leaves 20 to 40 cm; huge hairy sheaths, shed; roots at the lower nodes; arch 0.1 to 0.2 | wet tropical lowlands to ~1,200 m: river banks, gaps |
| `thorned` | *Guadua* | 15 to 25 m × 9 to 13 cm, a semi-open clump | thorny low branches; leafy ones from half its height; hairy white bands when young | wet lowland forest, in tracts |
| `grove` | *Phyllostachys* | single culms 1.5 to 2.2 m apart, never a tuft; 4 to 20 m × 2 to 12 cm | two unequal branches from 30 to 45 % up, the groove alternating; leaves 4 to 13 cm, 2 to 4 a twig; arch 0.05 to 0.12 | warm wet hills; hardy to some −15 °C ~ |
| `mountain` | *Fargesia*, *Yushania*, *Chusquea* | 2 to 8 m × 1 to 5 cm, dense clumps or belts | many slender branches a node; leaves 3 to 10 cm; weeping, arch 0.3 to 0.5 | cloud forest; mountain belts |

Later, and not trees: a **dwarf carpet** (*Sasa*, 0.3 to 3 m, a floor under trees: a thing, or a cover's paint), **climbing** bamboo, fallen culms.

## Genes, and what draws them

| Gene | Range | Drawn by |
|---|---|---|
| Form | of the five above, those its climate allows | the world |
| Culms laid in the model; a grove's spacing | 6 to 8; 1.5 to 2.2 m | the form |
| Height, width | by the form; H ≈ 3.3 · d^0.7; × g^(-1/3) | the form; the clump's age; each culm of the model ± 15 % ~ |
| Internodes | 25 to 75; the longest at 0.35 to 0.5 of them; the foot's 3 to 8 short | the form; the culm's height |
| Node | plain ring, double ring and groove, hairy band, wax ring, roots | the form; the world |
| Sheath | shed or kept; its colour | the form |
| Branches | from 0.3 to 0.6 of the height; 2 unequal, several with one leading, or many alike | the form |
| Leaves | 2 to 18 a twig; 4 to 40 cm × 0.5 to 7; × 0.7 to 1.4 | the form; the world (flora/03's leaf dial) |
| Arch | 0.05 to 0.5 of the height | the form; more under rain ~ |
| Culm colour | green, golden, golden striped, black, blue-white wax | the world |
| Flowering | a world in some ~ caught dying straw-yellow, in patches tens of km across | the world |

## Where, and only where life is

- **In tracts** (2026-12-22, `world/rules/bamboo.wgsl`): two in five of a monsoon forest's trees within a tract, none out of one, one in five over all;
  tracts 100 to 400 m across. Counted: 24 to 34 clumps a hectare in them, over 25 to 41 % of the forest (biomes-plan/08 asks 40 over half; a giant's
  clump is 20 m wide). They stand as small as that forest's other trees, whose size is by how well its wood grows: a giant of 29 m some 14.
- **In cloud forests too** (2026-12-23, p3-09, the owner: "Yes, give it, is it a totally new biome? It's okay adds variety"; it is no new biome, it
  is the jungle's cool side, 16 to 21 degrees on the mean): a world has one bamboo (slot 18, every slot being taken), so it stands in the larger of
  its two forests. More cloud forest than monsoon: the `mountain` form, among the cloud forest's mossy trees and tree ferns, in the same tracts, one
  tree in five over all; its monsoon forest then has none. Told by a bit of the world's forms (`own_forms::CLOUDED`, `trees::forms_on`).
- **And in the cooler ones**: a mild wood's mountains, from 700 to 1,100 m up, never cold (its summer under 3 °C warmer than its year), 8 °C and over
  on the mean, are cloud forest too, where the Earth's mountain bamboo grows (East Africa's belts, the Andes' *Chusquea*). Both kinds of cloud forest
  count toward which forest has the bamboo, and both have it (`kinds::cool_cloud`, `cloudTreeOf`). Of 60 worlds, 16 have the mountain's bamboo, 25 the monsoon's.
  Counted on world 53 as the game lists its trees: some 46 clumps a hectare in its tracts there, 20 on a jungle's slopes, where the lowland's trees thin
  out into the cloud forest.
- **A jungle's cloud forests are on its slopes**: hardly a cell of a world's map (some 100 km wide) is cool enough on the mean, one world of sixty, while
  the card has each place's warmth at its own height. So a cell's mountains are asked at their own coolness (`trees::cooler_up`: 6.5 °C a kilometre, as
  high over the cell as it stands over its sea, half a kilometre at most), for the bamboo and for what only a cloud forest grows on its ridges: its
  lowland's trees keep the climate they had (for a day they did not, and every jungle's crowns were a little otherwise). That also gave their mossy trees
  a species on worlds that had none: 22 of 55 with jungles, whose cool slopes were counted as grown and drew nothing there.
- The `grove` in warm wet hills stays later work ("Not done here").
- Never where frost lasts for the tropical forms; never on a world without life; never in deserts, steppe, tundra, salt, mangroves [F159].

## How it is made

- **A family maker of its own**, in `forms/src/flora/`, its genes a struct of their own, not `Genes`: a culm is not a crown grown bud by bud (a
  struct over 25 fields is only said by the docs' check, part 01). Drawn from the species' seed and a salt of the plant maker's block (6040 to
  6059).
- **A clump is an assembly** ([render-tricks/06](../render-tricks/06-plants-and-stones-made.md)): **6 to 8 culms** (a grove's single ones 1.5 to
  2.2 m apart), each a `limb` tube of 6 sides (8 for the giant's), laid with their own turn, lean, height (± 15 %) and arch; branches and sprays
  from the nodes above the branch line, a branch 3 sides and 2 or 3 spans. A clump has 20 to 60 culms (the table above): the model lays the
  outer few, the inner hidden by them and the sprays ~. **One model a kind and age**, as every tree (`made(&whole, 0, age)`, `pool.rs` l.117):
  every clump of a world at an age is the same, turned (0 to 2π) and sized (to 1.27) by its stand (`woods.rs` l.103-107).
- **Rings by length and bend**, not by internode: one every ~1.2 m along the culm, closer where it arches. A ring doubled at each of 25 to 75
  nodes would be 50 to 150 spans a culm, 600 to 1,800 triangles at 6 sides.
- **As built** (2026-12-22), simpler than the paragraph below: each corner of a culm tells how many internodes lie below it, by its form's own profile
  (`mat::CULM`, 59), so that each whole number is a node, as a cactus's ribs are counted: right at both levels wherever the rings are, and no profile
  in the world's block. Painted by `draw/shaders/culms.wgsl`, called from both paints by `lean.mjs`; the node's look (ridge, groove, wax ring, hairs,
  second colour, stripes, kept sheaths) in the model's own bark numbers.
- **Nodes in paint**, relief by shading, never by moving the mesh. `u_barkC` (`flora.wgsl` l.522-527, from `Bark::of_stem`) holds one even
  spacing a model: a palm's rings, not internodes by the skewed profile. So each corner of a culm tells **its place along the culm**, 0 at its
  foot to 1 at its tip, and the side it faces, in its place on its card (two half floats of the packed corner, `packed.rs`), and its culm's count
  of internodes in its own number (a leaf's on a leaf ~). The paint finds the internode where that place falls in the form's internode lengths
  added up (some 32 numbers ~, a world's: at the end of `World_`, filled in `numbers::with`, part 01), paints the node there and the groove on
  alternate sides, wherever the rings are: the middle level, with fewer rings, keeps every node. Materials are painted in the made `flora.wgsl`,
  a copy for each pass (`paintedFlora` l.877 near, `paintedFlora_bake` l.1843 for the pictures): a call of ours at the head of each, put there
  by a line of `lean.mjs` (part 01), paints the materials numbered past the made ones. No world's number in its text: the node (ring, groove,
  band) is a world's numbers too, read there and in the pictures' bake ~.
- **Leaves**: as the trees' (cut-out, depth first, then lit once a pixel), or opaque strips of 2 to 4 triangles: both measured in the slice.
- **Its aims**, grown, each form's (a culm costs 2 × its sides × its spans; a branch 12; a spray's card 2), held to `LIMITS` (grown 12,000 full
  and 4,000 middle); the other ages within these × `LIMITS`' own ratio (young 0.3, half-grown 0.6, old and ancient 1.25, dead 0.42, ancient dead
  0.58). The middle level: culms of 3 to 6 sides over half the spans, no branches, the sprays as fewer, larger cards.

| Form | Laid, grown | Full | Middle |
|---|---|---|---|
| `thicket` | 7 culms of 6 sides × 14 spans; 12 branches a culm; 130 cards a culm | ~4,000 | ~1,500 |
| `giant` | 6 culms of 8 sides × 16 spans; 8 branches of 3 spans; 140 cards | ~4,000 | ~1,500 |
| `thorned` | 7 culms of 6 × 14; 8 thorny low branches, 8 leafy; 100 cards | ~4,000 | ~1,400 |
| `grove` | 6 single culms of 6 × 10; two branches a node, 16; 130 cards | ~3,500 | ~1,200 |
| `mountain` | 8 culms of 5 × 10; slender branches as sprays; 150 cards | ~3,200 | ~1,200 |

- **In the pool**: the maker's corners (12 floats) wrapped in `mesh::tree::Made`, `.packed()` (part 01): a `Whole` for kind 18 at seven ages (a
  shoot, young, grown, old; dead only if a flowering world's die-back is taken, below). **Its `foot`**, what stops a walker (part 08): a clump's
  radius at the ground, one post; a grove's, one post a culm ~ (`Made` told its culms' feet, `Forest::trunks` a post each: `forest.rs` is phase
  9's too, merged with care).
- **How kind 18 reaches its maker** (none of it there yet). The pool grows every kind by `made(&whole, 0, age).packed()` (`pool.rs` l.117), its
  `Whole` from `whole_of` (`species.rs` l.254) through `picked` (`trees.rs` l.219). So: a sort of its own, `Sort::Culms`, in the `Want` of kind
  18's row, put at the end of `ASKS`; `whole_of`, asked for it, draws the bamboo's genes and returns a `Whole` whose `build` is a new variant,
  `Build::Culms { culms }`, that carries them, its `Genes`' `tall`, `wide` and `foot` set from them (what `Whole::told` gives the rest of the
  game), its `Matter` as any's. `mesh::tree::made` (`tree.rs` l.48) matches `species.build`: `Culms` goes to the bamboo's maker, which returns a
  `Made` (its `Tree`: full and middle corners, crown, ball, leaf and bark numbers; its `foot`), nothing grown; the other matches on `Build`
  (`grow/one.rs`, `age.rs`) take the variant. `Build` stays `Copy` and serde-tagged (`culms`), a `Whole` comparable: `pool.rs` l.108 shares a
  species between kinds by `==`. The pool itself is unchanged.
- **The other kinds unmoved** (as for kind 12, part 04): `roles_of` as it is, kind 18's share the role's as now; kind 18 left out of
  `fewer`'s count (`trees.rs` l.244), so no other kind is folded for it; its ancient and dead shares 0, as `BY_HAND` leaves them: a dead clump
  needs `NEVER_DEAD` (`kinds.rs` l.49) and the made rule's never-dead test (`pass_grown.wgsl` l.621, by a line of `lean.mjs`) changed together:
  a flowering world's die-back is later work (below, O4). `BY_HAND`'s bamboo row goes: its reach becomes its genes' (half its
  width), which moves the monsoon's stands (said in the commit).

## Drawn, culled, tested

- **Near and middle** by corners, as trees; **far** by its pictures from 12 × 12 ways, then dots and groups; the woods' colour from afar reads its
  pictures (`crowns.rs`). A 5 cm culm is a pixel at some 60 m: the middle level keeps the culms as their sprays' mass ~.
- **Culled** with the trees (`forest.rs`, `afield.rs`): no new program; `every_renderer_asks_the_sight` passing with the trees' rows (part 08).
- **Tests**:
  - the pool's model of kind 18 at each of its seven ages is the bamboo maker's (the `Made` of `whole_of` for `Sort::Culms`, not a grown
    tree), within `LIMITS` and its form's aim at that age (above), on 200 seeds;
  - on every seed, the longest internode at 0.35 to 0.5 of the count, the foot's short; the internode a corner's place falls in, by the
    profile in the block, the maker's own, at both levels;
  - a clump never one culm alone; a grove's culms never under 1.5 m apart; one walking stopped at a clump and at a grove's culm (as
    `he_stops_at_an_ancient_trunk_as_it_is_drawn`, `desk/tests/trees.rs`);
  - **the other trees kept**: `the_plants_of_a_world_are_today_s` held to its copy of the Rust's own (part 04), made again: apart from the
    copy before in kind 18 alone, every other kind's role, share, species and whole as before;
  - none on a bare world, none where its form's cold kills it;
  - card and processor stand kind 18 at the same places (`trees_and_stones_stand_where_today_s_do`, left for kind 18 by the recipe, with a test of
    its own);
  - the same seed, the same clump; two seeds' clumps apart; its pictures' memory within 1.6 MB an age; made within 76 ms an age.

## Not done here

- **Wind**: bamboo bows deepest of all (flora/11), but no tree sways yet; it needs each culm's pivot and the smoothing told how it moved.
- **Sound**: its creak and knock, through the place's air (CLAUDE.md), with the woods' sounds later.
- Dwarf carpets, climbers, culms lying dead.
- **Later, if the owner asks** (O4, closed as later work): the `grove` in warm wet hills, once those woods' tree-choosing rules are ours, which
  moves their other trees (the `mountain` form in the cloud forest: done, 2026-12-23); a flowering world's dead clumps, with `NEVER_DEAD` and the
  made never-dead test changed together.
