# Render tricks, section 20: the ground wet, frozen and moving

A part of [RENDER_TRICKS.md](../RENDER_TRICKS.md), its index. For the Rust game, researched 2026-12-23 for [the ground's plan](../rust-plan/20-the-ground.md) (the
owner: "rain on the ground, puddles, eventually floods", "little details, animations"). The ground's pictures themselves are
[section 19](11-the-grounds-textures.md); snow is [section 10](02-snow.md). Marks as there: [R] read, [A] abstract, [F] failed, [M] memory.

## 20.1 Why wet ground is darker, and by how much

Two things, both of the light and neither of the colour [R, Lagarde 3a]: a film of water sends part of the light coming back out of the ground down again (past
48.75° from straight up it cannot leave the water), to be soaked up a second time; and water in the pores, nearer the grains than air is in how it bends light,
lets the light go deeper before it turns back. So wet ground is **darker, a little more saturated, and shinier**, and the more pores it has the darker it gets.

| Measured | Dry to wet | Read |
|---|---|---|
| Asphalt (by theory, checked on a road) | 0.12 of the light sent back, 0.08 wet: 0.68 of it | [R, Lagarde 3b] |
| Asphalt (Nakamae's rule of thumb) | The colour 0.1 to 0.3 of itself, the glint 5 to 10 times | [R, Lagarde 3b] |
| Many materials (Gu and others) | 0.2 to 1.0 of itself, a colour at a time | [R, Lagarde 3b] |
| A very dark ground (under 0.04) | A hair lighter wet, by the water's own glint | [R, Lagarde 3b] |
| Dry ground against its neighbours | Bare soil 0.17, desert sand 0.40, green grass 0.25, a conifer wood 0.08, fresh snow 0.80 to 0.9, melting snow 0.4, dirty snow 0.2 | [R, Wikipedia, "Albedo"] |

**Lagarde's rule** for a game (Remember Me, 2013) [R, 3b]: a material says how porous it is, 0 to 1. Wet, its colour is multiplied by a factor between 1 (no
pores: polished stone, metal) and **0.2** (all pores: dry earth, sand, concrete), by how wet it is; its gloss goes towards water's own by half of that; its bumps
stay. Porosity, when nobody paints it, is read off the roughness: the rougher, the more porous. Dearer models (a true layer of water over a true porous solid:
Jensen, Legakis and Dorsey; Weidlich and Wilkie) were left as too dear for a console; a colour's own factor a channel was left for its cost too.

**Ours today**: wet ground is 0.76 of its colour (a little bluer), whatever it is made of, and glossy; how wet is the climate's yearly rain and the water near, never
the weather. **The rule suits us as it is**, and makes materials differ at once: sand and earth go far darker than rock.

## 20.2 Puddles

- **Where**: a material's own height says where its hollows are; water lies wherever the height is under a level that rises with the rain (Lagarde's "flood
  level" against the height map, and a painted mask where an artist wants one) [R, 2b]. Four stages, after Nakamae: dry; wet (darker); drenched (a film: the
  glint of water, the bumps still there); a puddle (flat as water, water's own faint mirror of 2 % seen from above, the ground under it seen through).
- **What it mirrors**: the sky, and whatever a game can afford of the rest. Ours has the sky's light, as one
  colour, and the star. This page once called that enough for a puddle; the owner has since seen that it is not (2026-12-25: "ignores completely the trees, making it look
  weird"). At the low angle one sees it from, a puddle in a wood mirrors trees, not sky. What to do about it: [section 23](15-reflections.md).
- **Rain on it**: one small picture of rings for the whole world, 256 points a side, each ring spreading from a drop's place by a clock of its own; four copies
  of it at shifted times, one more for each quarter of the rain's strength. 0.14 ms on a PlayStation 3. Shrunk by mip-maps the rings vanish: it is read only
  near [R, 2b]. For us the rings may be told from a hash a cell with no picture at all; **never regular** (the owner's rule on flashes and bands holds for
  rain's rings too), and none far.
- **Wind on it**: our look rule has water a mirror "only in a dead calm". The puddle's surface takes the sea's own small waves by the wind there
  ([the sea](../../rust/docs/systems/the-sea-seen.md)), at their smallest sizes: no second rule.
- **Its cost in a shipped game**: the whole of the rain (drops, splashes, the depth picture that keeps cover dry, the rings, drops on the lens) was 2.8 ms of a
  33 ms frame on a PlayStation 3 at 720 lines [R, 2b]; the ground's own share was the smallest part of it.

## 20.3 Drying, and the first drops

Drying is not wetting played backwards [R, 3b: Lu and others, Gu and others]: the glint goes first, the dark lingers; it goes unevenly, the tops and the
edges first, the hollows last; a puddle outlasts the wet round it. Real ground reaches its settled dampness two to three days after rain [R, Wikipedia,
"Field capacity"]; its skin dries in hours [M]. **The first drops** of a shower are the opposite case, and the cheapest detail there is: dark specks on pale dry
ground, each a drop's width, that join up within a minute [M]. A hash a cell against how wet the ground is does it, on dry porous grounds only.

## 20.4 Mud, cracks and crusts

No game trick: these are **other materials, or other states of one**, and the question is only what switches them ([the science](../rust-plan/20-the-ground/02-real-ground.md)).
Games paint mud and dry cracked earth as two materials and mix them by hand [M]. Ours has both painted already (mud, and its dried, cracked variant; earth, and
its dry, cracked one) and reads the variant by the size of the layer instead of by how dry the place is.

## 20.5 Frost and ice on the ground

Frost is a thin white on what sticks up and cools fastest (blades, edges, stones' tops), in hollows first on a still clear night [R, Wikipedia, "Frost"]; games
lay it as snow's coverage rule turned thin and rough, with the still glints of [section 10](02-snow.md) [M]. Ice over a puddle is the puddle's own flat, with a
duller mirror, white where air is caught, cracked [M]. Nothing here costs more than the snow's own rule; what it needs is the height (frost on the tops) and the
puddle's mask.

## 20.6 Footprints and tracks

The ground round the player is kept as a small picture of how far it is pressed in, drawn into as feet and wheels pass and read as a height by the ground's
relief: Batman: Arkham Origins' snow ([section 10](02-snow.md), with its cost), Horizon's Frozen Wilds [F: the studio's page is gone], Rise of the Tomb Raider
[M]. It suits a ground whose relief is by parallax, as ours: a print is a dent in the height the view already follows. **It is not built by the ground's plan**:
the owner placed it with "things that last" ([better land, 12](../rust-plan/08-better-land.md)), after the game is finished. What the ground must say for that
day is how deep each material takes a print and how long it keeps one.

## 20.7 Small movements

| What moves | How games do it | For us |
|---|---|---|
| **Rings and ruffles on puddles** | 20.2 | The ground's own, with the rain and the wind |
| **Water running down steep wet rock** | A normal picture slid down the slope, only where it is steep and wet (ATI's Toy Shop, 2006 [M]) | Cheap, near only, in heavy rain; last in the plan |
| **Glints in sand, snow and frost** | Journey's sand: a diffuse light with more contrast, a rim, a sea-like sheen and a glitter of single grains, its ripples by how steep the dune is and how it faces [R, Zucconi's account, part 1; the glitter's method was not read] | Still glints, each fixed to its grain, as the snow's rule has them: never a sparkle that swims |
| **Sand, dust and snow blown along the ground** | Sheets of streaks drawn over the ground, by the wind [M] | The weather's (its phase 9), not the ground's: the ground only says how easily each material lifts |
| **Leaves and twigs moving** | Small things scattered and pushed [M] | The owner's no to small debris as things; none |
| **Heat shimmer** | The picture bent over hot ground [M] | The weather's (its phase 11) |
| **A wetting front, a drying edge** | The state itself moving (20.3) | Free: it is what the states do |

## 20.8 What a flood asks

A flood is water's surface over the land, not a state of the ground: it needs the water's height over a district and where it has spread, which is the water's
own work ([water and rivers](../../rust/docs/systems/water-and-rivers.md)). The ground's part is small and is the same as a puddle's, at a larger size: what its
bed is made of; that it is soaked for days after; and what the water leaves when it goes (a skin of silt, pale and smooth, that cracks as it dries; a line of
drift at the highest reach) [M].

## Sources

- Lagarde, "Water drop" 2b ("Dynamic rain and its effects"), 3a and 3b ("Physically based wet surfaces"), 2013: seblagarde.wordpress.com. Read 2026-12-23; the
  papers he cites (Lekner and Dorf; Twomey, Bohren and Mergenthaler; Nakamae; Jensen, Legakis and Dorsey; Gu and others; Lu and others) were not opened.
- Zucconi, "Journey sand shader", part 1 (2019): alanzucconi.com. Wikipedia's "Albedo", "Frost", "Field capacity".
