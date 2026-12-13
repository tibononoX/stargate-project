# 06. Decisions and risks

Part of [the biomes plan](../BIOMES_PLAN.md).

## Decisions

Asked of the owner with this plan, answered the same day (2026-12-12).

| | The question | The choices | The owner's answer |
|---|---|---|---|
| B1 | Which worlds have plants? Today only those whose gate stands in a living biome: a breathable desert world is all dead | Wherever the air has 10 % of oxygen or more and water is liquid, but on crystal worlds (14 % more of all worlds, 19 with those); or as the facts say now | **Air and water decide** |
| B2 | What grows on an alien world? | Its own kin in every niche, no tree of Earth's; or alien patches among Earth-like land | **"A mix of both"**: part 04 says how it is read, to be confirmed at phase 10 |
| B3 | Which phase starts? | 0 and 1 together, once the grass's rework has landed (recommended); 0 alone; 0 then the water; none yet | **None yet**: nothing starts until they say so |
| B4 | In what order for each biome? | The ground, colours and seasons of them all, then their plants (recommended); or one family at a time, plants and all | **One family at a time**: part 05 is cut so |

Left for their phases:
- **B5** (each family): its new trees and plants, shown on the 3D models page before they stand in the land.
- **B6** (phase 11): crystal worlds crystal all over, or crystal lands here and there on bare rock. 9 % of worlds.
- **B7** (the terrain rules' step 7, not this plan): by today's rule a gate in five stands on ice; whether the gate's place should shun it.

- **B8** (phase 1, with the first family): desert planets that live. A dry living world never has under 0.4 km of water, so 30 to 40 % of sea at least: no Abydos.
  A few worlds drawn with 0.01 to 0.2 km would have salt lakes and oases, no ocean. One line; worlds move.
- **B9, decided** (the owner, 2026-12-12: "Yes, lower it") and done the same day: our Earth-like worlds' land stood 1,280 m high on the whole, so a
  third of it was too cold for trees. It is worn down towards its sea as the Earth's is, 570 m now, the Earth's 660 without its ice
  (docs/terrain/2.13-land-over-the-sea.md): hot lands on 22 % of it as on the Earth, its tundra and polar desert halved.
- **B10, decided** (the owner, 2026-12-13, asked with [FLORA](../FLORA.md)): trees stand at their real height, today's four raised to 20 to 25 m in
  phase 2. "You can also vary the model's height or size to make some more or less tall": so each kind in three ages, each tree of its own size (part
  08).
- **B11, decided** (the same day): where one walks, grass comes to the thigh at most (0.5 to 0.9 m), lower round the gate; over one's head only in
  reeds, which one goes round.
- **B12, decided** (the same day: "Agreed, this is why we'll need variety"): a world has only some of the forms its climate allows, by its seed: cacti
  or hummock grass, never both; column poplars or broad ones; giant firs on one world in five; its own autumn, bark and flowers (flora/03).
- **B13, decided** (asked the same day, "What do you suggest?"; the answer "Yes, column forest"): the fungal family's name is **"Column forest"**, its look "Fungal columns" becoming
  "Living columns", "Lichen barrens" kept. It says what one sees, as its four sisters do (frond, lantern, floater, spire); "fungal" calls for the
  giant mushrooms the owner ruled out; and what the columns are drawn from was no fungus, says a 2026 study. Three texts that players read changed that day; in the code and in saved planets it stays `fungal`.

Already settled, and kept: worlds may move while this is in development (2026-12-11), so a lake's floor may; a season shown is all of them shown; new
looks are Play in 3D's own; phones wait.

- **B14, decided** (2026-12-13: "Drop them, and mark that 2D world is a separate game from now on, if we need anything from it we just duplicate it for
  the 3D version"): the 2D game is a separate game. Nothing of this plan goes into it or into the lists of `packages/shared` it reads; the names
  planned for it are dropped, a biome's names are its table's; what the 3D world needs of it is copied (CLAUDE.md, part 02).
- **B15, decided** (2026-12-13, asked "How can we make each biome have an identity and look unique?", then "Yes, plan it"): a biome stands its own way
  as well as with its own trees: its country by the land's shape, its own make-up, its trees' kinds, ages and heights by the place, its ground's own
  shapes. Part 10; phase 6b, before phase 7.

## What B1 changes

One line of `system.ts` (`planetBody`'s `life`), read in several places: the planet's card and its story ("plants and more" on a desert world); the
insects and birds a place has (`ambience/life.ts`), by its biome; the rivers' banks, held by plants and so meandering; the rain, for forests carry it
inland (`climate.ts`), so these worlds' maps change. In 3D and in the planet viewer their rain, and the valleys it digs, move a little.

## Taken over from other plans, and what stays there

| From | Taken here | Stays there |
|---|---|---|
| The land up close's phase 4, "Not done" | The covers no class names, the coast's and the water's zones, ribbons along rivers, the patches of fire (forest and savanna, forest and bog, grass and shrubs) | Wind's exposure and lee sides; the mosaic of ages and burns; the dry lands' bands; the aspect's seasons |
| The terrain plan's phase 9 | Lakes, rivers wide enough for the map, salt and gravel near | The finer streams (the land up close's phase 7); a river's sound |
| The terrain rules' section 6 (step 4) | The names; the looks listed in parts 03 and 04 | Those of part 04's "Later" |
| The terrain rules' 5.3 and section 7 (step 10) | The alien niches; soils by climate and oxygen | Rock by province (2.10); space weathering |

## Risks

- **The land is already most of a frame.** Twenty-one more rows, a few a phase, may cost more than the 0.15 ms estimated for them all: each phase is
  timed, and a fallback is ready (part 02).
- **Both sides must agree.** Each rule is written twice, for the processor and the card; each is compared at the shots' places.
- **A longer shader takes longer to compile** (13.7 s for all the programs from nothing, at the last measure; more in Firefox on Windows): timed at
  each phase.
- **Trees twice as high** are seen as big from twice as far: if their finer levels went twice as far out, four times as many would be drawn in full
  (70 of them are 2.2 ms today). Today's distances first, then measured (part 08).
- **Finished beside unfinished.** One family at a time, a savanna with its acacias will meet a jungle still of oaks for a while.
- **Colours from space move** (phase 1): the planet takes its covers' tones. Shots before and after for the owner.
- **Lakes near** (phase 4) are the first water drawn on a level of its own: the sea's code supposes one level a world.
- **The show's worlds** follow the same rules: one whose story wants desert all over, as Abydos, may need a word of its own.

## Not verified

- Every cost and time in part 05 is an estimate. Nothing was timed for this plan.
- The four biomes added (part 07) are our answer to the owner's question, not yet their decision.
- The shares were counted on cells of 100 km; wetlands, beaches, height zones are under-counted.
- Thresholds marked as ours (heath, bog's warmth, shrub steppe, sand's share of flat ground) are judgement, not research.
- The blanket bog's 160 days and 1,200 mm are known only as another page quotes them: the document itself could not be opened.
- No phone, no weak graphics card.
