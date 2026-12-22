# 05. Mushrooms

Part of [PLANT_MAKER_PLAN](../PLANT_MAKER_PLAN.md). The mushroom as the flora wants it is in [flora/07](../flora/07-woods-low-plants.md) (`mushroom`: 5 to 25 cm,
**a hand at most, the owner's rule: no giant mushrooms**; domes, plates or funnels, 3 to 7 together; from the first autumn rains to the first frosts);
the alien ones, lit bells and puffballs, in [flora/20](../flora/20-alien-plants.md); brackets on trees in [flora/12](../flora/12-jungle-low-plants.md).
This part adds how a mushroom is built, its kinds, and how the game makes them. Sources: [flora/21](../flora/21-sources.md). Code read at
rust-conversion's 1fb5a3c0 (2026-12-22), its lines as there; nothing built or run. ~: unsure.

## What there is

One thing kind, `mushroom` (17): five fly agarics in a cluster (`n: 5.0`, `Cap::Dome`), red with white spots, 8 to 17 cm (`forms/src/flora/kinds.rs`
l.75; `things.rs` `sized` l.55), seen in autumn alone. Its maker (`makers.rs` l.211-247) knows three cap profiles (dome, plate, funnel) and one stem:
as thick as a quarter of the cap's width at its foot (0.24), 0.17 under the cap. That is over twice a fly agaric's (~0.1), four times a parasol's,
yet under a cep's least (0.25): too stout for most, too slim for a cep. No gills, ring, age or way of clustering. Like every plant among the
things it is **the same on every world**: `sprigs::made()` takes no seed. **Its triangles, from the code**: a dome cap of 4 bands of 10 sides,
80 (a band's side is one quad, two triangles: `parts.rs` `turned` l.223); a stem of 2 bands of 6, 24; so **104 a mushroom, 64 at the middle
level** (6 and 4 sides), 520 and 320 for the five. flora/07's "126" counts three plate caps' quads, not triangles.

## What a mushroom is

- **How a cap opens** [F180]: a bud of a few millimetres takes days; the fruit body then swells with water, often overnight. Caps go from an egg to
  convex to flat, then turn up at the rim; some keep a boss in the middle. Shapes: convex, bell, conical, flat, funnel, depressed. A parasol's stem
  reaches its height before its cap opens. An ink cap goes from a cylinder to a bell, its gills to black ink, in about **1 to 3 days** [F184].
- **Under the cap** [F180]: gills free of the stem, joined to it, or running down it; short gills between the long; chanterelles have blunt ridges,
  boletes pores. The gills' colour follows the spores: white in the fly agaric and the parasol, white to pink to black in the ink cap.
- **The veil's remains** [F181]: the fly agaric's warts stay as big as they were while the cap grows, so they spread apart, and rain washes them off;
  a skirt round the stem; a bulb with 2 to 4 ruffs at its foot.
- **Proportions**, the stem's height and thickness to the cap's width:

| Mushroom | Height : cap | Thickness : cap | Sizes | Source |
|---|---|---|---|---|
| Typical *Mycena* | 1.5 to 2.5 | 0.05 to 0.1 | cap 2 to 5 cm (*M. chlorophos*, a thread stem, is the exception) | [F182] |
| Sulphur tuft | ~1.5 | ~0.12 | cap 2 to 8 cm, in tufts | [F181] |
| Fly agaric | 0.7 to 1.2 | ~0.1 | cap 5 to 30 cm, stem 5 to 20 × 1 to 2 cm | [F181] |
| Parasol | 1.2 to 1.6 | ~0.06 | cap to 25 cm, stem 12 to 40 cm | [F181] |
| Cep | ~1 | 0.25 to 0.5, wider at the foot when young | cap 8 to 30 cm; grows 21 mm a day, stops under 40 % humidity | [F181] |

- **Together** [F181] [F184]: the cep alone or two or three; the fly agaric in groups of every age, and in rings; the sulphur tuft in big tufts on
  stumps; *Mycena* in troops on wood; ink caps on lawns and verges; puffballs and parasols in groups and rings; brackets in tiers.
- **Fairy rings** [F185]: often over 10 m across; they widen **0.1 to 0.35 m a year**, by how wet the year is; the largest, near Belfort, some 300 m
  in radius and over 700 years old. Some 60 species make them. A band of dead grass, a band of lush dark green beside it.
- **Where** [F181]: those that live with trees stand by their trees (the fly agaric by pine, spruce, birch, oak; the cep by pine, spruce, fir, oak,
  beech); those that rot wood on stumps and logs; morels in spring after a fire [F184]. They fruit after rain, then as the ground cools; their timing
  follows warmth more than rain ~ [F186].
- **How long**: ink caps a day to three; most capped kinds some 5 to 10 days ~; chanterelles weeks; brackets years (*Fomes* to 30) [F183].
- **Brackets** [F183]: *Ganoderma* plates 3 to 30 cm, *Fomes* a hoof 5 to 45 cm, *Laetiporus* sulphur-orange shelves 5 to 60 cm in tiers.
- **Glow** [F131] [F186]: over 125 species, a steady green of 520 to 530 nm; the caps and gills, the gills alone, or the wood (foxfire). The same
  kind glows in one place and not in another: on one world and not the next.

## The kinds

**A world's own kinds**, as many as its places call for, **four at most** (part 08): one or two for its woods, by their trees; one for its
meadows; one that rots wood. Kept apart in looks ([render-tricks/06](../render-tricks/06-plants-and-stones-made.md), 14.13), all within a hand,
each drawn among the forms below. **Their cost**: a kind 0.7 MB of specks, a mushroom 104 triangles, the four made in some 5 ms ~; each kind's
numbers tens of bytes in the world's block; twice once made ahead and two held (part 01).

| Kind | After | Drawn | Where |
|---|---|---|---|
| `agaric` | fly agaric | cap 8 to 20 cm, warts, a skirt, a bulb; red, orange or yellow; groups of every age | by its trees: woods, taiga |
| `bolete` | cep | a bun 8 to 25 cm, pores, a stout swollen stem; alone or 2 to 3 | by conifers, oaks, beeches |
| `funnel` | chanterelle, *Clitocybe* | 3 to 15 cm, ridges running down; yellow, grey or white | woods, mossy ground |
| `parasol`, `inkCap`, `puffball` | parasol, shaggy ink cap, puffball | a drumstick, then a flat scaly plate; a shaggy white bell; a white pear 3 to 9 cm | meadows, verges; in groups and rings |
| `woodTuft` | sulphur tuft, *Mycena* | tufts of small caps | old woods' floor, where dead wood lies ~ |

Brackets on trunks are the climbers' (part 11); on stumps, which stay today's (part 01), later. Later too: morels, corals, jelly ears,
stinkhorns; the alien bells and the column forest (flora/20) with other numbers.

## Genes, and what draws them

| Gene | Range | Drawn by |
|---|---|---|
| Form | its silhouette among bell, convex, flat, funnel, conical, bun; with a boss or not | the world, kept apart from its other kinds |
| Age | egg, convex, flat, upturned | each mushroom; groups of every age |
| Cap | 2 to 25 cm; **never over a hand** | the form |
| Stem | height 0.7 to 2.5 of the cap, thickness 0.05 to 0.5 | the form (the table above) |
| Underside | gills (free, joined, running down), pores, ridges; their colour by age | the form |
| Veil | warts, a skirt, a bulb with ruffs, or none | the form |
| Colours | brown, red, orange, yellow, white, violet; spots or none | the world (flora/07) |
| Together | alone, a few, groups of every age, tufts, troops, rings | the form |
| How many | by wetness and the trees near | the place |
| Glow | none, or a world's one hue | the world (the glow phase) |

## Where, and only where life is

- By their trees, where the made `keptAt` keeps today's (`treePlacesGlsl.wgsl` l.179: in any cover with woods, by its trees' share); in
  meadows; where dead wood lies ~; never on bare ground, sand, ice or salt, never in deserts.
- In their season: from the first rains of autumn to the first frosts in a land with winters; after rain in a warm one ~. Their year as every plant's.
- **Never on a world without life**: a mushroom lives on plants, alive or dead.

## How it is made

- **A maker of its own**, grown from the Rust one (`makers.rs` `mushrooms`, l.227): a cap and stem turned from a profile (`parts.rs` `turned`,
  l.223), **morphed between a few silhouettes** by the seed and bent by its age (Desbenoit's way, [render-tricks/06](../render-tricks/06-plants-and-stones-made.md));
  proportions from the table, not one ratio. Gills, pores, warts, scales, **the agaric's skirt and its bulb's ruffs** painted by our things'
  programs (part 01), not modelled, with no seam in a made file; the bulb is the stem's foot point swollen. **Within 104 triangles a mushroom**
  (64 at the middle level), as today's: a profile of five points turned on 10 sides, 6 at the middle level.
- **A world's own**: its kinds from the world's seed, climate and woods, salts 6060 to 6079, each kind's seed by `seed_in`, their ranges in one
  table; made with the world's numbers, their models and specks on the jobs' threads at the switch. Today's `mushroom` row of `flora/kinds.rs` leaves
  the game. Their thing numbers 17, then free ones; their numbers (sizes, ball, scale, season) at the end of `World_`, read by our things'
  programs (slice 2's); placed by our `mayBe`, `ofCover`, `keptAt`, `sizeIn` and `roomOf` (slice 2's, part 01).
- **Rings** in meadows: a placement of our `mayBe`, its radius from its age at 0.1 to 0.35 m a year, its arc broken where the ground changes ~;
  the grass's dark band in the paint later.

## Drawn, culled, tested

- **Models to 22 px** (a 10 cm cap at some 6 m, as today's things: `lying.rs` `far` l.278), **then specks until they are under a pixel** (`gone`,
  as today's specks: they fade from 1.4 to 0.9 px, `pass_specks_corners.wgsl` l.45; a 10 cm cap at some 95 to 145 m ~, a 25 cm one at the small
  things' 250 m, `FAR`): no reach of their own. Then nothing (too small to colour the ground).
- **Culled** by our things' programs (slice 2's), with their rows in the sight's `ASKS`: no program of their own; `every_renderer_asks_the_sight`
  passing.
- **Tests**:
  - no cap over 25 cm, no stem out of its form's proportions, on 1,000 seeds;
  - none out of their season, none on a bare world, none on sand, ice or salt;
  - a world's kinds apart in their looks, four at most;
  - the same seed, the same mushrooms; two seeds apart;
  - a ring's radius within 0.1 to 0.35 m a year of its age;
  - each mushroom within 104 triangles and 64 at its middle level, counted on its mesh, the agaric's skirt and ruffs in its paint; a thing of
    n mushrooms within n times those; its kinds made within 5 ms ~;
  - today's tests let go for kind 17 (part 01's table: its rows of the plants' and the things' tests, where it stands), held for the rest;
    `the_card_answers_as_the_processor` for our rules, given the mushrooms' numbers.

## Not done here

- The glow (its own phase, with the alien worlds'); brackets on trunks (part 11).
- Spores puffing when touched, ink caps melting as one watches: the cap's age moves with the year's day, not before one's eyes.
