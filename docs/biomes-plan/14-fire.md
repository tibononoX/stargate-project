# 14. Fire: lava, ash, hot springs

Part of [the biomes plan](../BIOMES_PLAN.md), its phase 9: how it works. What it checked and left is in [part 09](09-what-each-phase-did.md). Code: web/src/tuner/camera/fire.ts
unless said; the rule is written twice, on the processor (`fireAt`) and on the card (`FIRE_GLSL`): a change to one is a change to the other.

## Where

The map has its volcanoes already (volcanoes.ts, TERRAIN_RULES 2.12). Its worker lists those that are live once (`liveFires`: active or dormant, on land, its arcs' and rifts' small ones too) and
hands them over with the map (`GlobeMap.fires`). Each has a number of its own; all it lays is drawn from that (`drawnOf`), so nothing is kept in any tile and every player has the same.

| What | Rule |
|---|---|
| Flows (`FLOW`) | Up to six, one a sector; from past the crater's rim, 1.5 to 22 km long, 180 m to 1.8 km wide, swaying, their edges ragged, 2 to 13 m thick with a steep front |
| Their dates | An active one's first: erupting now (6 in 100), or up to 150 years old; its others 30 to 12,000 years, as many in each tenfold; a dormant one's 500 to 20,000 |
| Ash (`ASH`) | Round an active steep cone's or caldera's vent, 0.5 to 6 km, and 2.6 times as far downwind; as old as its youngest flow |
| A lake of lava (`LAKE`) | In an erupting one's crater, 0.45 of its width |
| Hot springs (`SPRING_AT`, `POOL`) | 6 in 10, at 0.8 to 1.15 of its foot's width, the flattest of twelve places on the map's first level; a field 220 to 520 m across, eight pools; none on a world without water |

They are ground: land.ts `landOf` and terrainGlsl.ts `landAt` add a flow's height and smooth a springs' field's small hills (`levelled`). None of it round the gate, and no gate is placed on it
(`offFires`).

## What grows back (`fireShares`, cover.ts `fired`)

`returnYears`: 150 years at 24 °C and wet [S130], twice as long every 6 °C colder, up to seven times as long as it gets dry. Bare until 18 % of it, lava its first plants are on until the end,
then the country's own. Ash in half the time. Over every cover, after the chain; not under the sea; under the ice once it is 80 years old. Two covers: `fresh lava` (bare; ash too,
`ASH.share` tells it apart) and `old lava`: bush trees where it is hot, pines and birches where it is cool, ferns, tussocks, lichen. Dead trees on ash and at a springs' rim.

**No more covers have room**: 32 in five bits.

## What is painted (firePaint.ts)

Cooled crust in plates with dark cracks, greyer with its years; molten: the cracks and open pools of melt glow, as bright as they are hot (1,200 to 16,000 cd/m²), at night held under what would go white;
old rock among its plants; ash; sinter, pools teal to deep blue, their rings yellow, orange and rust out to 6 m, half as wide and pale where there is no life. A pool shrinks to nothing as its ground steepens past 10 to
18 % (`LEVEL`): no water stands on a slope.

## Its light (lavaLight.ts, lamps.ts)

The land lights itself by how far it is from molten rock. All else (trees, rocks, the player, the gate, a jumper, smoke) has up to eight lamps in the scene's block, found on a still 16 m
lattice round the eye, each easing in and out over 0.9 s so that none jumps. The eye's meter takes them in.

## What rises, what is heard (steam.ts, glSteam.ts, ventsHere.ts)

Puffs worked out from the time alone, none kept: over each pool, a geyser's column (one field in two; 4 to 12 minutes apart, 70 s, 11 to 33 m; by the server's clock), a crater's smoke lit from
below. Drawn after the sky, which takes the shadows' texture units: they are bound again first. The vents' heights are read again as the land comes finer. None under 0.03 bar. Lava and springs are heard from their side
(hearing.ts), as the 2D game's own.

## What it costs

A pixel asks only the volcanoes that lie on its piece of the land: glTerrain.ts gives each piece a bit for each of the ten nearest (`nearOf`, `fireMask_`). Without that, ten asked at every pixel
cost some 2.5 ms a frame at 2560 by 1440 with nothing there.

## Checking it

World 3000: a molten flow at 9.494, 34.439, another at 3.546, 37.968; an erupting crater at -5.016, 38.671; a fresh flow at 1.674, 37.215; an old one, hot and wet, at -4.699, 41.930,
cool at -40.235, 16.917; ash at 0.699, 40.112; springs with a geyser at -29.670, 145.367 (desert), -42.108, 14.666 (taiga).
