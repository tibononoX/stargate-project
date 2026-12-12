# 06. Decisions and risks

Part of [the biomes plan](../BIOMES_PLAN.md).

## Decisions

Asked of the owner with this plan (2026-12-12); their answers are written here. "First" is what this plan recommends.

| | The question | The choices | The answer |
|---|---|---|---|
| B1 | Which worlds have plants? Today only those whose gate stands in a living biome: a breathable desert world is all dead | First: wherever the air has 10 % of oxygen or more and water is liquid, but on crystal worlds (14 % more of all worlds, 19 with those). Or: as the facts say now | Asked |
| B2 | What grows on an alien world? | First: its own kin in every niche, no tree of Earth's. Or: alien patches among Earth-like land | Asked |
| B3 | Which phase starts? | First: 0 and 1 together, once the grass's rework has landed. Or 0 alone; or 3, the water; or none yet | Asked |
| B4 | In what order for each biome? | First: the ground, its colours and its seasons for all of them, then their plants (phase 5). Or one family at a time, plants and all | Asked |

Left for their phases:
- **B5** (phase 5): each new tree and plant, shown on the 3D models page before it stands in the land.
- **B6** (phase 8): crystal worlds crystal all over, or crystal lands here and there on bare rock. 9 % of worlds.
- **B7** (the terrain rules' step 7, not this plan): by today's rule a gate in five stands on ice; whether the gate's place should shun it.

Already settled, and kept: worlds may move while this is in development (2026-12-11), so a lake's floor may; a season shown is all of them shown; new
looks are named in the 2D game and drawn as their nearest (decision 4 of the rules); the 2D game is a reference, not a rule; phones wait.

## What B1 changes, if yes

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

- **The land is already most of a frame.** Twenty-one more rows may cost more than the 0.15 ms estimated: a fallback is ready (part 02), measured
  first with rows that do nothing.
- **Both sides must agree.** Each rule is written twice, for the processor and the card; each is compared at the shots' places.
- **The grass takes two covers in one number, 4 bits each** in its rework of 2026-12-12: sixteen at most. Widened before phase 2, or wrong colours.
- **A longer shader takes longer to compile** (13.7 s for all the programs from nothing, at the last measure; more in Firefox on Windows): timed at
  each phase.
- **Borrowed trees.** Until phase 5 a new biome has today's plants or few: oaks in a mediterranean. B4's other order avoids it, biome by biome.
- **Colours from space move** (phase 1): the planet takes its covers' tones. Shots before and after for the owner.
- **Lakes near** (phase 3) are the first water drawn on a level of its own: the sea's code supposes one level a world.
- **The show's worlds** follow the same rules: one whose story wants desert all over, as Abydos, may need a word of its own.

## Not verified

- Every cost and time in part 05 is an estimate. Nothing was timed for this plan.
- The shares were counted on cells of 100 km; wetlands, beaches, height zones are under-counted.
- Thresholds marked as ours (heath, bog's warmth, shrub steppe, sand's share of flat ground) are judgement, not research.
- The blanket bog's 160 days and 1,200 mm are known only as another page quotes them: the document itself could not be opened.
- No phone, no weak graphics card.
