# 11. The grass: in its ground's colour, a kilometre out

Part of [the land up close plan](../LAND_UP_CLOSE_PLAN.md), between part 10's phases 2 and 3. The owner's requests, 2026-12-12: "Rework the grass
completely, make it take the color of its soil and display much further away", "Grass density needs to be at least doubled especially in far distance",
then, on the way, flat pictures for the far grass (their idea: "a simple impostor could encompass dozens if not more of grass blades"), another layer of
them farther, as much grass at every distance, and no growing or shrinking where one takes over from the other. Built that day.

## What was wrong

Blades to 56 m, all one green (the gate's), whatever grew there: over bare rock, sand and ice as over a meadow. Each corner of each blade worked out its
tuft's numbers again, some ten noises each.

## What it is

- **A tuft's numbers once** (turf.ts `TUFT_VS`): the card works them out into a buffer it then draws from (transform feedback, glProgram.ts `requestProgram`
  `feedback`), near tufts once a frame, far ones once for all.
- **Blades near, to 32 m** (turf.ts): 32 tufts a m², 6 blades each, bent within 11 m, plain farther; from 20 m fewer and wider by as much.
- **Cards past them, to 1 km** (grassCards.ts; `CARDS_FROM`, `ringOf`): tufts painted in code at load by the near blades' own rules, one picture on each card
  facing the eye. In rings, each twice as far out as the last, its cards standing for a patch twice as wide and twice as deep: as much grass on each m² at
  any distance. Single cards, not crossed ones nor pictures from every side: a tuft looks the same all round. The slider's reach melts into the ground
  over its last half.
- **One gives way to the other by dissolving** (`COMES`, `GOES`, `FADED_GLSL`: the edges' samples and a dither), each blade and card at a distance of its
  own, over a wide band where both stand; no size ever changes.
- **Its ground's colour**: each tuft takes its cover's plants' tone now (the season's), its meadow's tint, its dry patches and the ground's texture under its
  root, and the ground's own light (its slope's, in the land's bands).
- **Where it grows**: by its cover (cover.ts `GRASSY`: none on ice, bare rock, a desert), not on steep rock, under snow, under the sea.
- **Its borders the ground's** (land.ts `coversAt`, `packCovers`): a square tells its tufts its two covers and how much of the first stands at each corner;
  between them each tuft finds its own side. What grows is chosen by the land's big forms (`bigSlope`, as the card's `coversHere` since part 10's phase 1):
  by the bumps underfoot, as the grass and the trees still had it, tufts stood on a desert's bare soil and left green land bare, tens of metres off.
- **No shadows of its own**: thousands of blades in the sun's maps for nothing the eye would miss.

## Measured

On the owner's card (the Dev app, Direct3D, 1584 by 861, the gate's view, the whole frame; ±0.3 ms by what else runs): 4.4 ms before with grass to 56 m, 5.6
with those blades taken to 300 m; now, to 1 km, 4.5 to 5.3; without any, 4.5 to 4.9. Most of it is paid back by the ground it hides (the land 2.7 ms
under it, 3.3 bare). The far cards alone some 0.04 ms, where blades took 0.42. The processor: 0.2 ms a frame standing, 0.3 walking (2 at most), up to 3
while far cells are made (some 0.3 to 0.7 ms each); flying fast over new land, 4.4 ms.
Its colour against the bare ground's: 1 to 4 ΔE, 5.3 at most, where it stands over worn soil.

Checked by eye: the gate by day, by night and open; from 12 to 250 m up; a dry range, a savanna, a sea, a desert's edge, a valley at three times of its year
(under its snow, then back), the old terrain. Not checked: Firefox, its programs' compile time, a weaker card; Vulkan only before the dissolving.

## Fixed on the way, part 10's phase 2 (the ground's textures)

- **A faint weave** on bare heights some hundreds of metres off: sand's and snow's ripples were laid at every size, metres apart on the bigger two. They are
  now a hand apart, at the smallest size alone (groundPaint.ts `variantAt`).
- **Snow's texture on bare rock**: the materials' shares are now laid in the order of the colours (the rock line over the snow).
- **Grass's texture on a desert**: now sand's, its ripples seen near.

## Seen on the way

All put right the same day: mountains like cones (part 06, phase 7); the borders' teeth underfoot and the dotted seams between the land's pieces
(docs/planet-terrain-plan/06-small-steps-alone.md); land that never loaded at some places (docs/planet-terrain-plan/04-phases-5-to-8.md, phase 8).
