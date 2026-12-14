# Terrain rules: the gate placed on the planet, and what a world has

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## 0. The first rule: the planet is made, then the gate is placed on it

The owner's decision (2026-12-09): "Worlds can change, don't bend anything, just let the generation do its work and place the gate without altering
the terrain."

Today a world is made **biome first**: `seededPlanet` picks the gate's biome by its star's light, then `seededWorld` makes an air and a warmth that
suit it, and the body follows (`system.ts`). That is turned round: **the whole planet is made from its seed by the rules, then the gate is put on
it, and the gate's biome, look, rock, warmth and weather are whatever that place has.** Nothing of the land is changed to suit the gate, and no
world's gate is promised a biome any more.

- **The new order**: the stars (`seededStars`) → the orbit, its light and its tides → the body (radius, mass, core) → the air and the water the body
  can hold under that light (Jeans escape, `withinLimits`, the water layer of 2.4) → the geology (section 2) → the global map (section 9: plates,
  heights, rivers, lakes) → the climate on it (section 4) → its biomes (section 5) → the gate's place → the gate's own environment, read off its
  place. This replaces `seededPlanet`'s biome-first draw; every world's look may change (the owner: "persistence isn't mandatory yet").
- **What stays**: the seed (a player's is final), and with it the gate address and point of origin (`address.ts` `seededAddress`), the stars, and
  every draw of a seed's existing streams that the new order still makes (kept in order, as `system.ts` says).
- **Where the gate stands** (stream 2030): a draw among the map's places where a gate can stand: dry land, a slope its platform can sit on (under
  some 10° at the region's scale), never in lava or on a sea's ice; weighted towards places people could live unprotected (`survival`) where the
  world has any (a proposal: four times the weight; the builders chose kind places), and towards land near water (a coast, a river, a lake: twice).
  On a world with no such place, anywhere the gate can stand. Its own ground flat within 1° (the owner, 2026-12-10; 3.5° before), judged on its finest level as one stands on it, and nothing in front where the kawoosh comes out
  (the owner's request, 2026-12-09; docs/TERRAIN_PLAN.md phase 6). Nothing either on the puddle jumper's place beside it, its right as one comes out, its
  ramp towards the gate's front, for trying it (camera/land.ts `SHIP_SPOT`, `onShip`: the owner, 2026-12-14; docs/jumper-plan/09-flight.md): no tree,
  rock there; its grass pressed under it (turf.ts `SHIP_GRASS`).
- **The rare gates** keep the owner's odds (`UNDERSEA_ODDS`, `CAVERN_ODDS`, about 1 world in 500 each): under the sea, a place of the map's sea
  under some tens of metres of water (coral, kelp or abyss by the place's depth and warmth); in a cave, a place whose rock holds caves (3.6:
  limestone, a lava shield, ice), `icecave` where the ground there is frozen.
- **A world set by hand** (`world: 'chosen'`, the admins' full editor): what is set by hand is an input to the generation (an air set by hand is the
  air). A biome picked by hand picks the gate's place among those that have it; if the planet has none, the editor says so and offers the nearest.
- **Canon worlds** (`loreWorlds.ts`, `loreFit.ts`): a seed fits a canon world when its map has a place that fits canon (Abydos: a sand desert), and
  the gate stands there; `scripts/lore-seeds.ts` searches the seeds again under the new order.
- **Earth** is only the SGC (the owner's decision 7): no planet is made for it.

## 1. What a world already has

Under section 0's order, the biome, look, bedrock, air and warmth below become **results** of the planet, read at the gate's place; the seed, the
stars, the orbit and the body stay inputs.

| Data | Where | What it drives below |
|---|---|---|
| Surface gravity g, radius R, mass, density, iron share, escape speed | shared `system.ts` `PlanetBody` | Mountain heights, crater shapes, plate count, heat, how far a sea spreads |
| Core molten or solid, magnetic field | `PlanetBody.core`, `.magnetic` | Whether the mantle still convects; how much of the star's wind reaches the air |
| `tectonics` (a flag) | `PlanetBody.tectonics` | Replaced by the regime of section 2.3 |
| The star's age (Gyr), kind, activity, light | `stars.ts` `Star` | The planet's age; space weathering; the light plants use |
| Distance, light received, `orbit.tides`, locked | `system.ts` `Orbit` | Tidal heat; the climate's pattern |
| Tidal heat from a giant (0, 0.1, 0.45, 1) | `calendar.ts` `tidalHeat` | Heat flow, volcanism |
| Air: pressure (bar), gases (H₂O, CO₂, CH₄, O₂, SO₂, N₂, Ar), dust, haze, clouds | `environment.ts` `Atmosphere` | Erosion by water and wind, craters filtered, rust colours, the lapse rate |
| Mean warmth and the gate's | `surfaceTemperature`, `gateTemperature` | Ice, permafrost, glaciers, biomes |
| Year: length, tilt, offset | `calendar.ts` `yearOf` | Sunlight by latitude, seasons, the rain belts' swing |
| Day: game minutes, latitude, locked place | `environment.ts` `day` | The gate's place; see section 4.2 for the planet's real spin |
| Biome, look (variant), bedrock, mount, detail | `environment.ts` | Results now (section 0): read off the gate's place on the map |
| Life, habitability | `PlanetBody` | Soils, karst, colours, where plants may grow |
| Storm power, wind, rain rates | `weather.ts` | Erosion strength, dunes |
| Moons and the giant | `moons.ts`, `giant.ts` | Tides, eclipses (the climate barely) |

What is **missing**, and section 2 derives (pure functions, shared, say `geology.ts`): the planet's age, its inner heat, its water inventory, its
tectonic regime, its crust, its volcanism, its surface age, its impact history, its real spin.
