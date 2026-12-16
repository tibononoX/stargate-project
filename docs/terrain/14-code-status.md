# Terrain rules: where the code stands against these rules (14)

Part of the terrain rules: [the index](../TERRAIN_RULES.md) says which section is in which file; the [S…] are in [sources.md](sources.md).

## 14. Where the code stands against these rules (2026-12-10)

The owner (2026-12-09): "check that we comply with TERRAIN_RULES.md and that the TERRAIN_PLAN.md is done". Read rule by rule against the 3D world's
code (web `src/tuner/camera/`, shared `geology.ts`, `history.ts`); the game's own worlds (the 2D scene) keep section 10's state. Kept true as the
code changes: a rule carried out, or a departure mended, leaves its list here.

**Followed** (their formulas and numbers found in the code): 2.1, 2.2 (but the dwarf's tides' share, and Io's tides, which are section 10's:
2.5 W/m² × `tidalHeat` from 0.8 up, on worlds `seededPlanet` makes volcanic under thick air, not only at 1 on an airless or thin-aired rock),
2.5's continents' share, 2.6's plates'
count, 2.7's heights, 2.12 for the kinds TERRAIN_PLAN's phase 7c lists, 3.8 to 3.11 as its phases 1 to 8 say, 4.2, 4.3, 4.4, 4.7's eight
passes and 4.8's classes (phase 7b), section 0's place for the gate on the 3D world (phase 6), section 8's rule that places come from a hash,
section 9's levels, its workers, its real heights from space, its two tests.

**Mended on 2026-12-10** (the owner: "fix the five"): a giant's moon's tides are counted in its volcanoes' heat (2.2's Q: the map passed none;
`globeMap.ts` `heat`; the 3D planet viewer's "Its inner heat" says the same number); the tropics' edge is held to 90° (4.3: it was held to 75°; `climate.ts` `tropicsOf`); the stored copy of a few worlds
(section 9); this section and sections 8's and 11's notes. Some 28 worlds in 100 moved with the first two (564 of seeds 1 to 2,000: giants' moons, slow spinners, locked worlds); seed 3000 did not.
Then, the owner's word: each plate's pole on stream 2003 (section 8's note), one speed a plate. Every world with plates moved: seed 3000's sea
some 200 m lower against its land, a little less land, its ranges and rivers elsewhere, and the gate of Play in 3D, placed by the same rules, from
woods at 8° S by water to a salt flat at 21° S, 1,225 m up (livable, 15 °C, 260 mm of rain: a steppe's basin floor).

**Mended on 2026-12-12** (the owner: "start the work on the rules to fix"): the seasons go by how long the year is, and the hottest are held (4.7,
pass 3); a locked world is made round its sun, in rings (4.5), its sky's sun over the same place as its climate's (checked to a tenth of a degree); a
world without seasons no longer shows its south in its winter's colours (cover.ts `southLater`). Bare ground ends where summers reach 3 °C, not 4
[S142], one number everywhere (biomes.ts `BARE_UNDER`). Every world's climate moved with the first: seed 3000 (a year of 412 days) hardly, worlds with
years of weeks or ages a lot. Then, on their word ("fix it now"), **the dry season** (4.7-dry-season.md): hardly a drop on the land the rain belt has
left, a quarter more under it, dry winters in the continents' hearts, deserts' hearts dry all year, belts that bend along their way. And **the land's
height** (2.13; the owner: "Yes, lower it"): continents that stood like tables over a low sea worn down towards it as the Earth's are, 1,760 m high on
the whole before, 680 now, the Earth's 660; no coast moved. Every world with water moved. The same evening **the coasts** (2.14; the owner: some go deep at
once, others go shallow for kilometres, "we need both to be computed properly"): each from what its plates do there, its continents spread until its
water fills the basins between them, its ocean floors by their age, its shelves built of what its land sends down. It mended 2.5's sea floor and most of
2.4's sea level (below), the ocean ridges' height added twice, and one noise read in the same place by every world. Every world with plates moved.

**Mended on 2026-12-13** (the owner: "Yes, fix all six", faults seen on 48 worlds side by side): **the sea's year and its ice** (4.9-sea-ice.md),
measured on the Earth's sea: frozen seas swing as land does and melt in their summers, their ice lasting by their year; warm worlds' poles gentler,
cold worlds' harsher; at the Earth's warmth 2.8 % of the sea frozen all year (the Earth 2.5, ours 10 before), none on warm worlds. Salt flats on their
hollows' floors alone (3.11); no lakes on a world of lava (2.3's Io: its water is steam); the sea let into a bay a lake held back (2.14). From afar,
Play in 3D's planet in its season, its sun in its sea where it is, its deserts without specks. Every world with water moved a little.

**Departures, each waiting for the owner's word:**

| Rule | It says | The code |
|---|---|---|
| 9, the same for everyone | Decisions on rounded values, the same in every browser | Nearly: the seven stored worlds' small maps (32 cells a face) and their processor's tiles are the same in Node, Chrome and Floorp; at the game's 96 cells seed 3000 differs in Chrome by one cell of 55,296, a tenth of a degree (section 9's note): the engines' own sines and powers are a last digit apart, and a value on a rounding's edge tips. The finer tiles made on the graphics card (docs/GPU_TERRAIN_PLAN.md) agree with the processor's to millimetres on average, but not to the last cell: single cells tens of metres to some kilometres apart where a rule jumps (a plate's edge, a stream's cell, a shore). |
| 9 and decision 9, the map's size | Some 128 cells a face; 128 to 512 to choose from; open | 96 cells a face (some 104 km on an Earth). |
| 9, its budget | Under a second in a worker | Some 1.2 s on the owner's machine (its valleys made twice, for the canyons). |
| 2.4, the sea's level | The lowest land filled until its volume is the world's water; its share a result | Its share from a formula (`seaShare`), its level set to give that share; then its ocean floors made as deep as hold that water (2.14). |
| 4.1 and 4.7 pass 3, the warmth by latitude | `T_mean + ΔT × (s − 1) / 0.48`: 1.5 × ΔT from equator to pole; ΔT × (1 − 0.2 × sea share), held to 2 to 90 °C | `gateTemperature`: `ΔT × (1/3 − sin² φ)` by the tilt, 1 × ΔT from equator to pole (two thirds of the rule's); `zonalOf`: the sea's share as Earth's is to Earth's, held to 0.1 to 1.5 times. |
| 2.3, the regime | The first rule that holds: Io, dead, plates, Venus, a still lid, ice; water between −30 and 60 °C | Ice is asked before dead; water counts from −50 to 80 °C and from 0.05 bar. |
| 2.7, a range's age | Each belt its own (stream 2006), worn by its rain's `τ` | One draw a world: young or worn. |
| 2.8, hot spots | `45 × R² × Q` | Held to 80. |
| 2.9, craters | Counted by each place's age, the system's rate, the air and the wear | Play in 3D's (docs/CRATER_PLAN.md, craters.ts): each place's age by its regime and its height over its plains, not by its own history; the wear and the air's cut between the rule's Earth and Mars estimated; a plates world's big ones kept to its continents, its small ones by its sea floors' age. |
| 8, the salts | Each its own meaning | Several numbers used twice, by hashes of different kinds or of one kind on cells that never have both; a few past 2,099 (section 8's note). |
| 4.8, the classes | Köppen's, with their letters for the rain's season and the summer's heat | Fifteen: Cs, Cw, Cfa, Cfb, Db and Dc stand for the finer ones. |
| 0, where the gate stands | Never in lava | Done 2026-12-16: none within 60 m of a live volcano's lava, ash or hot springs (camera/fire.ts `offFires`, place.ts). |

**Not started:**
- **Section 0 for the game's worlds** (section 11's step 7): `seededPlanet` still draws the biome first; `yearOf` still raises a seasonal
  biome's tilt to 12° (4.8); `weather.ts` takes its averages from the biome, not the gate's cell; the rare gates, the worlds set by hand and the
  canon worlds are not placed on a map.
- **The land**: flood basalts (stream 2008), fields of small vents, maars, tuyas, mud volcanoes (2.12; its flows, its ash, its hot springs and geysers are drawn near one since 2026-12-16: biomes-plan/14);
  the supercontinent phase (2.6, stream 2005); the rock of each province (2.10, stream 2011); regolith and weathering (2.11); dunes (3.4), karst
  (3.5), caves by their province (3.6), frost polygons (3.3: Play in 3D's land alone has them, relief.ts FROST); fold belts and stretched crust (3.8).
- **The climate**: the day's swing (4.7 pass 3); the ice line's jump to a frozen world (pass 2); the clouds for the
  3D sky (pass 6).
- **Biomes and colours**: section 6's names in the shared lists (step 4); 5.3's alien niches; section 7's colours by rock, weathering and oxygen
  (step 10). Planned: docs/BIOMES_PLAN.md (2026-12-12). And 5.1's "a world without complex life has no forest, grass": the 3D world paints them
  there all the same (its part 01).
- **Tools and tests**: the atlas (step 3); the shares against Earth's (5.2, 4.8); section 12's worlds as tests (the airless 531 and 771, the Mars
  161, the Titan 107, the locked 132 and 15, the tilted 99, the heavy 88: of them only 3000, 78, 68, 99, 41, 107 and 161 are made in the tests, and but for
  161's dry seas, test/cameraMap.test.ts, and the regimes of 41, 107 and 161 in the stored copy, none is checked against what the table says it
  should be).
