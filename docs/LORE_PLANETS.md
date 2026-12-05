# Canon planets (lore data)

The Stargate franchise's planets that have a Stargate, gathered on 2026-12-05 so they can become native worlds of the game
with their canon gate addresses reserved (the owner's decision of that day). The data is in
[`packages/shared/src/lore.ts`](../packages/shared/src/lore.ts) (`LORE_PLANETS`); this page is the same as a table, with
where it comes from and what was left out. Nothing is wired into the game yet. Facts only, in our own words: no wiki
prose is copied.

## In short

- **236 worlds with a gate**, out of GateWorld's 310 planet pages: 183 in the Milky Way,
  47 in Pegasus, 2 in Ida, 4 in Destiny's galaxies.
- **105 have a canon address** of some kind; **72 have six known Milky Way glyphs** (stored
  as game letters), and **50 of those can be reserved as they are**.
- **55 are flagged** (`problems`): partial, 8-chevron, other galaxies' glyphs, sources that disagree, the same
  address as another world, or an address the game's rules refuse (`checkAddress`).
- **15 have a point of origin** that is one of the game's glyphs (Earth 1, Abydos 40, and 13 others).
- **150 biomes are guesses** (marked \* below): GateWorld says nothing about those worlds' land.
- **Every glyph name maps**: none of the 38 constellations is missing. What can't map is other galaxies' glyph sets and
  the point-of-origin symbols unique to one gate (see below).
- The game's built-in Earth (`bZEjKc`) and Abydos (`aGOfLd`) already have exactly their canon addresses, which confirms
  the glyph mapping.

## Sources and what each gave

| Source | What it gave |
|---|---|
| [GateWorld Omnipedia, Category:Planets](https://www.gateworld.net/wiki/Category:Planets) | The list (310 pages, 31 of them redirects), the names, and what is said of each world's land, sky and air. **No addresses**: the Omnipedia names no glyph anywhere (its search finds no constellation name; its "Address" article only explains how addresses work). Its automated-fetch answer was HTTP 403, so the pages were read in the app's browser, through the wiki's own API, 50 pages per request. |
| [Stargate Wiki](https://stargate.fandom.com) (English), planet infoboxes | Most addresses: glyph numbers in templates (`sgad` Milky Way, `sgaad` Pegasus, `Sgaud` Destiny; `qu` for a glyph never seen; pictures for Earth's and Abydos's glyphs), and some points of origin. Its Milky Way numbers 1 to 39 are the game's glyph ids. |
| [RD Anderson, "Glyphs & Addresses"](https://www.rdanderson.com/stargate/glyphs/index.htm) | 36 addresses read off the screen, as the same numbers. Its glyph names are exactly the game's `LABELS` (Bootes, Scorpio, Cra, Mic, Capricorn, Pisces Austrinus): the game's glyph table most likely came from this page. |
| [Stargate Wiki (French), "Adresse"](https://stargate.fandom.com/fr/wiki/Adresse) | A table of addresses with points of origin as glyph numbers, the list Jack O'Neill wrote with the Ancients' knowledge ("The Fifth Race"), and a few Pegasus and Destiny addresses. |
| [Stargate Initiative, Planets](https://www.stargateinitiative.com/en/base-de-donnees/planetes) | No addresses. 78 entries (some are not planets: Area 51, Cheyenne Mountain, the galaxies); a Climate only for Abydos (desert), Lantea (oceanic) and Praclarush Taonas (volcanic surface), which agree with the biomes here. Some entries mix worlds up (Velona is given Latona's Sentinel), so it was only a cross-check. |

When sources disagree on an address, the majority wins, then the Stargate Wiki; the entry is flagged
`sources_disagree` and `addressNote` gives every reading.

## Glyph names

GateWorld names no glyph, so the mapping goes through the glyph numbers the other sources use, which are the game's ids.
Where the usual (Stargate Wiki) name differs from the game's `LABELS`, it is given.

| Id | Letter | Game label | Stargate Wiki name | | Id | Letter | Game label | Stargate Wiki name |
|---|---|---|---|---|---|---|---|---|
| 1 | `A` | Earth | point of origin of Earth (Giza) | | 21 | `U` | Pisces |  |
| 2 | `B` | Crater |  | | 22 | `V` | Andromeda |  |
| 3 | `C` | Virgo |  | | 23 | `W` | Triangulum |  |
| 4 | `D` | Bootes | Boötes | | 24 | `X` | Aries |  |
| 5 | `E` | Centaurus |  | | 25 | `Y` | Perseus |  |
| 6 | `F` | Libra |  | | 26 | `Z` | Cetus |  |
| 7 | `G` | Serpens Caput |  | | 27 | `a` | Taurus |  |
| 8 | `H` | Norma |  | | 28 | `b` | Auriga |  |
| 9 | `I` | Scorpio | Scorpius | | 29 | `c` | Eridanus |  |
| 10 | `J` | Cra | Corona Australis | | 30 | `d` | Orion |  |
| 11 | `K` | Scutum |  | | 31 | `e` | Canis Minor |  |
| 12 | `L` | Sagittarius |  | | 32 | `f` | Monoceros |  |
| 13 | `M` | Aquila |  | | 33 | `g` | Gemini |  |
| 14 | `N` | Mic | Microscopium | | 34 | `h` | Hydra |  |
| 15 | `O` | Capricorn | Capricornus | | 35 | `i` | Lynx |  |
| 16 | `P` | Pisces Austrinus | Piscis Austrinus | | 36 | `j` | Cancer |  |
| 17 | `Q` | Equuleus |  | | 37 | `k` | Sextans |  |
| 18 | `R` | Aquarius |  | | 38 | `l` | Leo Minor |  |
| 19 | `S` | Pegasus |  | | 39 | `m` | Leo |  |
| 20 | `T` | Sculptor |  | | 40 | `n` | Abydos | point of origin of Abydos (no number on the wikis) |

- **Not mappable, and not in the game**: Pegasus's own 36 glyphs (Subido, Bydo, Robandus…) and Destiny's; such addresses
  are kept in `canon` as written (`Pegasus …`, `Destiny …`) with `address: null`.
- **Points of origin**: every gate has its own symbol on its DHD. The wikis show some as one of the 39 glyphs (Chulak 7,
  Tollan and Tollana 2, P2X-416 and Tagrea 25, P3X-562 14, P3R-233 21, P4M-328 33, P7S-441 29, Pangar 18, Icarus 30, the
  Tok'ra homeworld 11, the medieval planet 15): those are `poo`. P7J-989's is a symbol of its own: `poo: null`.

## Flags (`problems`)

| Flag | Meaning | Worlds |
|---|---|---|
| `duplicate_address` | same address as another world | Abydos, Altair, Hanka, Juna, P3X-116, P4G-881, P5C-353 |
| `partial` | some glyphs were never seen | Alpha Site, Heliopolis, P3S-114, P3X-234, P3X-584, P4M-523, P6G-452, PX3-595, Halla |
| `repeated_glyph` | a glyph appears twice | BP6-3Q1, Khonsu's planet, Vorash |
| `sources_disagree` | sources disagree | Cimmeria, Edora, Land of Light, P3X-888, Proclarush |
| `exclusive_glyph` | uses Earth's or Abydos's glyph | Hathor's planet, M4C-862, Madrona, Orban, P9J-333, Vyus |
| `poo_in_address` | its point of origin is also in the address | Pangar |
| `other_galaxy` | another galaxy's glyphs | Asuras, Athos, Dagan, Eldred's planet, Ford's outpost, Genii homeworld, Hoff, Lantea, Lucius's planet, M1B-129, M4D-058, M4F-788, M4X-337, Olesia, Planet of the Cloister, Proculus, Sateda, Taranis, Wraith homeworld, Halla, Othalla, Cloverdale planet, Lime planet, Pulsar planet, Water planet |
| `eight_chevrons` | 8 chevrons (another galaxy) | Lantea, Halla, Othalla |

Notes for the integration:
- **Same address twice**: Abydos's address is also given to P4G-881 and P5C-353, Juna's to Altair, Hanka's to P3X-116:
  most likely the same dialling footage reused. Reserve it once (Abydos, Juna, Hanka) and give the others a seeded address.
- **Partial addresses** can still collide with `matchDestinations`' substring rule: where known, the Alpha Site's glyphs
  match Vorash's, P6G-452's match Abydos's (see `addressNote`).
- **Earth and Abydos** are built in already (Abydos with seed 12487): keep them as they are.

## Seeds

The list has no seeds: they are found when it is integrated (a seed the players never roll whose world has the entry's
`biome`). What canon says to match besides the biome is in the data: `hostile` (an air that can't be breathed: Altair,
Castiana, Euronda, Kallana, P3R-233, P3W-451, P3Y-229, P5C-353, PGG-002, Tollan, the Water planet), `moons` (Abydos 3;
M35-117 5; Zaddik's planet at least 2; Delmak, Hathor's planet and P4S-237 at least 1) and `suns` (a double star:
Chulak, P9Q-281).

## Milky Way (183)

| Name | Address | PoO | Canon glyphs | Biome | Flags | Notes |
|---|---|---|---|---|---|---|
| [865](https://www.gateworld.net/wiki/865) |  |  |  | plains\* |  | Partial designation; SGC personnel brought aid and vaccines to its people. |
| [Abydos](https://www.gateworld.net/wiki/Abydos) | `aGOfLd` | 40 | 27-07-15-32-12-30 | desert | `duplicate_address` | Desert, maybe pole to pole, under three moons; the city of Nagada lies a few kilometres from the gate. Destroyed by Anubis. Same address as P4G-881, P5C-353 (probably the same dialling footage reused). |
| [Alaris](https://www.gateworld.net/wiki/Alaris) |  |  |  | plains\* |  | Visited by SG-12; caught in the same time loop as P4X-639. |
| [Alpha Site](https://www.gateworld.net/wiki/Alpha_Site) |  |  | 29-05-36-06-23-? | forest\* | `partial` | The first Alpha Site, P3X-984: the SGC's fallback base, moved once its location leaked. Where known, its glyphs match Vorash. |
| [Altair](https://www.gateworld.net/wiki/Altair) | `cHRVDY` |  | 29-08-18-22-04-25 | rocky (hostile) | `duplicate_address` | P3X-989. A disaster spread radiation over the surface; an android keeps the underground machine halls running. Same address as Juna (probably the same dialling footage reused). |
| [Apophis's training camp](https://www.gateworld.net/wiki/Apophis's_training_camp) |  |  |  | forest\* |  | A mock army camp where Apophis trained humans to pass for SGC teams. |
| [Argos](https://www.gateworld.net/wiki/Argos) |  |  |  | mediterranean |  | P3X-8596. Pleasant weather and scenery, clean water, tempting food; the people build and dress as ancient Greeks did. |
| [Arkad's planet](https://www.gateworld.net/wiki/Arkad's_planet) |  |  |  | forest\* |  | Base of the Jaffa warlord Arkad. |
| [Arkhan's planet](https://www.gateworld.net/wiki/Arkhan's_planet) | `damiUP` |  | 30-27-39-35-21-16 | plains |  | A village whose region was threatened by a flood; Ancient ruins nearby; Maybourne became its king. |
| [Baal's outpost](https://www.gateworld.net/wiki/Baal's_outpost) |  |  |  | rocky\* |  | A fortress of Baal said to be impregnable. |
| [BP6-3Q1](https://www.gateworld.net/wiki/BP6-3Q1) | `cdmJcf` |  | 29-30-39-10-29-32 | forest\* | `repeated_glyph` | An advanced people wiped out; giant stinging insects fly its skies. |
| [Burrock's homeworld](https://www.gateworld.net/wiki/Burrock's_homeworld) | `HUMPDY` |  | 08-21-13-16-04-25 | forest |  | Rainy, with silt hills; the gate is in thick woods cut by streams, some 3 km from the town. |
| [Cal Mah](https://www.gateworld.net/wiki/Cal_Mah) |  |  |  | forest\* |  | "Sanctuary": a refuge for rebel Jaffa, later bombarded from orbit by Yu. |
| [Cartego](https://www.gateworld.net/wiki/Cartego) |  |  |  | forest\* |  | The Byrsa live at the foot of a mountainside full of caves, where they hide when the Goa'uld come. |
| [Castiana](https://www.gateworld.net/wiki/Castiana) | `cCFILP` |  | 29-03-06-09-12-16 | rocky (hostile) |  | Ancient name Taoth Vaclarush. Perhaps inhabited once; its air is now toxic. |
| [Chulak](https://www.gateworld.net/wiki/Chulak) | `IBWOkT` | 7 | 09-02-23-15-37-20 | forest |  | Broadleaf woods over hills of river silt, under two suns (a binary star). |
| [Cimmeria](https://www.gateworld.net/wiki/Cimmeria) | `KiVQFZ` |  | 11-35-22-17-06-26 | taiga\* | `sources_disagree` | A Norse people under Asgard protection; Thor's Hammer guards the gate. Sources differ: Stargate Wiki 11-35-22-17-06-26; Stargate Wiki (fr) 35-33-28-38-29-Abydos. Kept 11-35-22-17-06-26. |
| [Counterstrike planet](https://www.gateworld.net/wiki/Counterstrike_planet) |  |  |  | plains\* |  | A late-medieval people converted to Origin; wiped out by the Dakara weapon. |
| [Dakara](https://www.gateworld.net/wiki/Dakara) | `PbCHgD` |  | 16-28-03-08-33-04 | rocky\* |  | Legendary birthplace of the Jaffa; a temple holds the Ancients' superweapon. |
| [Dar Eshkalon](https://www.gateworld.net/wiki/Dar_Eshkalon) |  |  |  | plains\* |  | Site of a Free Jaffa summit bombed by Arkad's agent. |
| [Delmak](https://www.gateworld.net/wiki/Delmak) |  |  |  | rocky |  | Dark, much of it built over by the Goa'uld; the prison moon Ne'tu circles it. |
| [Earth](https://www.gateworld.net/wiki/Earth) | `bZEjKc` | 1 | 28-26-05-36-11-29; Pegasus 26-27-16-12-30-31-03; Destiny 10-15-20-26-28-13-18-06 | forest |  | Home of the Tau'ri; the gate is under Cheyenne Mountain. |
| [Edora](https://www.gateworld.net/wiki/Edora) | `bmiIOC` |  | 28-39-35-09-15-03 | forest | `sources_disagree` | P5C-768. Broadleaf woods and lakes, naquadah in the soil; its orbit crosses an asteroid belt, bringing meteor showers. Sources differ: Stargate Wiki + Stargate Wiki (fr) 28-39-35-09-15-03; RD Anderson 28-38-35-09-15-03. Kept 28-39-35-09-15-03. |
| [Erebus](https://www.gateworld.net/wiki/Erebus) | `TIGERS` |  | 20-09-07-05-18-19 | volcanic |  | Ha'tak shipyard and Jaffa labour camp; furnaces fed by underground volcanism, toxic fumes, sparse plants. |
| [Euronda](https://www.gateworld.net/wiki/Euronda) | `daIGRP` |  | 30-27-09-07-18-16 | rocky (hostile) |  | The Eurondans filled their own air with poison to kill their enemies and live in bunkers; a large sea supplies heavy water. |
| [Galar](https://www.gateworld.net/wiki/Galar) | `RgDNUP` |  | 18-33-04-14-21-16 | plains\* |  | Technologically advanced Galarans; they kept their working gate a secret. |
| [Hadante](https://www.gateworld.net/wiki/Hadante) |  |  |  | rocky |  | A prison world: exiles of the Taldur live in dim caves below ground; some throw themselves into the gate's unstable vortex. |
| [Hak'tyl (I)](https://www.gateworld.net/wiki/Hak'tyl_(I)) | `HiTebd` |  | 08-35-20-31-28-30 | forest |  | Green broadleaf woods everywhere; the Hak'tyl resistance hid its village a short walk from the gate. |
| [Hak'tyl (II)](https://www.gateworld.net/wiki/Hak'tyl_(II)) |  |  |  | forest\* |  | Second world chosen for the Hak'tyl resistance; given up once Moloc found it. |
| [Hak'tyl (III)](https://www.gateworld.net/wiki/Hak'tyl_(III)) |  |  |  | forest\* |  | Third world settled by the Hak'tyl resistance. |
| [Hanka](https://www.gateworld.net/wiki/Hanka) | `UMZQEk` |  | 21-13-26-17-05-37 | forest\* | `duplicate_address` | P8X-987. Nirrti's experiment killed everyone but Cassandra; now empty. Same address as P3X-116 (probably the same dialling footage reused). |
| [Hathor's planet](https://www.gateworld.net/wiki/Hathor's_planet) | `DAMOej` |  | 04-01-13-15-31-36 | rocky\* | `exclusive_glyph` | Hathor's base, a landed pyramid ship; a large moon orbits close by. |
| [Hebridan](https://www.gateworld.net/wiki/Hebridan) | `bfgeiP` |  | 28-32-33-31-35-16 | beach |  | Blue seas and tall towers; wealthy, advanced Hebridans and Serrakin. |
| [Heliopolis](https://www.gateworld.net/wiki/Heliopolis) |  |  | 27-07-?-?-?-? | beach | `partial` | PB2-908, "Ernest's planet": meeting place of four great races; its gate later fell into the ocean. Where known, its glyphs match Abydos, P4G-881, P5C-353. |
| [Icarus planet](https://www.gateworld.net/wiki/Icarus_planet) |  | 30 |  | rocky |  | P4X-351, 21 light years from Earth; its naquadria core powered Icarus Base. Destroyed. |
| [Jamala's planet](https://www.gateworld.net/wiki/Jamala's_planet) |  |  |  | desert |  | Its sun's radiation is harsh; a Goa'uld sun shield once turned the sky orange; the people sheltered in valley caves. |
| [Juna](https://www.gateworld.net/wiki/Juna) | `cHRVDY` |  | 29-08-18-22-04-25 | forest | `duplicate_address` | P3X-729. Deciduous plants, many of them dead or dying; ruled by Heru'ur, then Cronus. Same address as Altair (probably the same dialling footage reused). |
| [K'Tau](https://www.gateworld.net/wiki/K'Tau) | `RBdLZg` |  | 18-02-30-12-26-33 | plains\* |  | A Norse people under Asgard protection; their sun was shifting towards the infrared. |
| [Kallana](https://www.gateworld.net/wiki/Kallana) | `FPHCZY` |  | 06-16-08-03-26-25 | rocky (hostile) |  | Crushed into a singularity to power the Ori Supergate. Destroyed. |
| [Kheb](https://www.gateworld.net/wiki/Kheb) | `ZiFHWN` |  | 26-35-06-08-23-14 | forest |  | Fertile broadleaf woods; its only known building is a temple; Oma Desala lived there for a time. |
| [Khonsu's planet](https://www.gateworld.net/wiki/Khonsu's_planet) | `figidh` |  | 32-35-33-35-30-34 | jungle | `repeated_glyph` | Teeming with plants and animals; water and land mixed; tall shade trees under a bright sun; a pyramid outpost. |
| [Korra's planet](https://www.gateworld.net/wiki/Korra's_planet) |  |  |  | heath |  | Mountains and tall hills with caves; uninhabited. |
| [Kresh'ta (planet)](https://www.gateworld.net/wiki/Kresh'ta_(planet)) |  |  |  | forest\* |  | Where rebel Jaffa leaders were ambushed and killed. |
| [KS7-535](https://www.gateworld.net/wiki/KS7-535) |  |  |  | ice |  | A frozen planet. |
| [Land of Light](https://www.gateworld.net/wiki/Land_of_Light) | `ZBWXJf` |  | 26-02-23-24-10-32 | forest | `sources_disagree` | P3X-797. A dark side (where the gate is) and a light side; a virus there turns people primitive. Sources differ: Stargate Wiki + Stargate Wiki (fr) 26-02-23-24-10-32; RD Anderson 26-02-?-38-10-32. Kept 26-02-23-24-10-32. |
| [Langara](https://www.gateworld.net/wiki/Langara) | `YCKLUP` |  | 25-03-11-12-21-16 | plains\* |  | Three rival nations in an industrial age; the gate is in Kelowna; naquadria. |
| [Latona](https://www.gateworld.net/wiki/Latona) | `PhbLDG` |  | 16-34-28-12-04-07 | forest |  | P2A-018. Overcast, many trees, old buildings left to decay; guarded by the Sentinel. |
| [Lizan's planet](https://www.gateworld.net/wiki/Lizan's_planet) |  |  |  | plains\* |  | A smuggler's trading post. |
| [M4C-862](https://www.gateworld.net/wiki/M4C-862) | `KNYSjA` |  | 11-14-25-19-36-01 | forest | `exclusive_glyph` | A moon, mostly deciduous with patches of rock; firefly-like light beings; odd magnetic polarity. |
| [Madrona](https://www.gateworld.net/wiki/Madrona) | `afhjnc` |  | 27-32-34-36-Abydos-29 | plains | `exclusive_glyph` | PX7-941. The Touchstone keeps the weather fit for farming; without it, ice-age storms of snow and lightning. |
| [Martin's homeworld](https://www.gateworld.net/wiki/Martin's_homeworld) | `XLfGKh` |  | 24-12-32-07-11-34 | rocky |  | Its cities were left as rubble by the Goa'uld; only birds remain. |
| [Medieval Christian planet](https://www.gateworld.net/wiki/Medieval_Christian_planet) |  | 15 |  | forest\* |  | A medieval village ruled by a canon with a weather-control ring; preyed on by Sokar's Unas. |
| [Nassya](https://www.gateworld.net/wiki/Nassya) |  |  |  | forest\* |  | A small village by a large body of water near the gate; evacuated during a Goa'uld attack. |
| [Nem's planet](https://www.gateworld.net/wiki/Nem's_planet) |  |  |  | geothermal |  | One of four worlds round a gas giant; pockets of volcanic gas; a sea near the gate. |
| [Nox homeworld](https://www.gateworld.net/wiki/Nox_homeworld) | `ISZQVE` |  | 09-19-26-17-22-05 | forest |  | Thick broadleaf forest that the Nox live in without harming; big flying Fenri. |
| [Orban](https://www.gateworld.net/wiki/Orban) | `elnWJf` |  | 31-38-Abydos-23-10-32 | plains\* | `exclusive_glyph` | Descendants of Teotihuacan people; technologically advanced. |
| [Osric's planet](https://www.gateworld.net/wiki/Osric's_planet) | `dShIgR` |  | 30-19-34-09-33-18 | forest\* |  | Hiding place of the Sangraal, reachable only by gate. |
| [P26-007](https://www.gateworld.net/wiki/P26-007) | `DRVXMb` |  | 04-18-22-24-13-28 | plains\* |  | Logged in the SGC dialing computer. |
| [P2A-270](https://www.gateworld.net/wiki/P2A-270) |  |  |  | rocky\* |  | Near P3W-451's black hole; never visited. |
| [P2A-347](https://www.gateworld.net/wiki/P2A-347) |  |  |  | rocky |  | Hot bare rock, almost lifeless; a Talthun sleeper ship crashed there. |
| [P2A-463](https://www.gateworld.net/wiki/P2A-463) |  |  |  | plains\* |  | Its writing resembles the Latonans'. |
| [P2A-509](https://www.gateworld.net/wiki/P2A-509) |  |  |  | plains\* |  | Scheduled for an SG-3 survey. |
| [P2C-257](https://www.gateworld.net/wiki/P2C-257) |  |  |  | rocky\* |  | A Goa'uld mining settlement, close to Earth. |
| [P2M-903](https://www.gateworld.net/wiki/P2M-903) |  |  |  | heath\* |  | Baal's Ha'tak sat on a pyramid by a hillside, half a mile from the gate. |
| [P2R-866](https://www.gateworld.net/wiki/P2R-866) |  |  |  | plains\* |  | Converted to Origin; its animals taken over by extradimensional parasites. |
| [P2X-338](https://www.gateworld.net/wiki/P2X-338) | `TUESDY` |  | 20-21-05-19-04-25 | desert |  | Over 130 °F in the shade; a ziggurat stands near the gate. |
| [P2X-374](https://www.gateworld.net/wiki/P2X-374) |  |  |  | forest |  | Hilly, rough ground near the gate, with trees enough to hide many people. |
| [P2X-416](https://www.gateworld.net/wiki/P2X-416) |  | 25 |  | forest |  | Optrica / Bedrosia: broadleaf woods, blue skies and great rock outcrops; two peoples share it. |
| [P2X-555](https://www.gateworld.net/wiki/P2X-555) | `bHPgMe` |  | 28-08-16-33-13-31 | plains\* |  | SG-1's destination when a solar flare threw them back to 1969. |
| [P2X-787](https://www.gateworld.net/wiki/P2X-787) |  |  |  | plains\* |  | SG-13 met an odd life form there. |
| [P2X-885](https://www.gateworld.net/wiki/P2X-885) |  |  |  | desert |  | 130 °F in the shade; ten thousand poor villagers share a single well. |
| [P2X-887](https://www.gateworld.net/wiki/P2X-887) |  |  |  | forest\* |  | Anubis's outpost, an underground complex. |
| [P3C-117](https://www.gateworld.net/wiki/P3C-117) |  |  |  | plains\* |  | A routine SG-5 survey. |
| [P3C-249](https://www.gateworld.net/wiki/P3C-249) |  |  |  | plains\* |  | A rebel Jaffa world. |
| [P3C-599](https://www.gateworld.net/wiki/P3C-599) |  |  |  | forest\* |  | Once listed as P3W-924: where Ma'chello slept among his inventions. |
| [P3K-447](https://www.gateworld.net/wiki/P3K-447) |  |  |  | rocky\* |  | Primitive cave dwellers. |
| [P3L-997](https://www.gateworld.net/wiki/P3L-997) |  |  |  | beach |  | A decaying orbit: quakes, rogue waves and wild weather; the gate's city ended up under water. |
| [P3R-112](https://www.gateworld.net/wiki/P3R-112) | `faeibd` |  | 32-27-31-35-28-30 | plains\* |  | Where Baal's clones were found poisoned. |
| [P3R-118](https://www.gateworld.net/wiki/P3R-118) |  |  |  | ice |  | Ice and snow everywhere, with killing windstorms; its people live in a bio-dome and underground. |
| [P3R-233](https://www.gateworld.net/wiki/P3R-233) |  | 21 |  | rocky (hostile) |  | Once advanced, wiped out by the Goa'uld; a radioactive surface; home of the quantum mirror. |
| [P3R-272](https://www.gateworld.net/wiki/P3R-272) |  |  |  | rocky\* |  | The gate stands in a dark, windowless Ancient room holding a repository of knowledge. |
| [P3R-636](https://www.gateworld.net/wiki/P3R-636) |  |  |  | desert\* |  | Naquadah mines worked by freed slaves; a pyramid ship. |
| [P3S-114](https://www.gateworld.net/wiki/P3S-114) |  |  | ?-?-?-15-12-? | plains\* | `partial` | Baal's world, run for him by a Tok'ra spy; poisoned by the Trust. |
| [P3S-452](https://www.gateworld.net/wiki/P3S-452) |  |  |  | rocky\* |  | A Goa'uld stronghold with refined naquadah. |
| [P3W-451](https://www.gateworld.net/wiki/P3W-451) | `SHDkZP` |  | 19-08-04-37-26-16 | rocky (hostile) |  | At the edge of a black hole; time runs slow there. |
| [P3X-116](https://www.gateworld.net/wiki/P3X-116) | `UMZQEk` |  | 21-13-26-17-05-37 | forest\* | `duplicate_address` | SG-1 fled Tanith there; a crashing Al'kesh split the gate in two. Partial readings agree with it: RD Anderson 21-13-26-17-?-?. Same address as Hanka (probably the same dialling footage reused). |
| [P3X-118](https://www.gateworld.net/wiki/P3X-118) | `IZhkQU` |  | 09-26-34-37-17-21 | plains\* |  | Possible home of the mimetic aliens; off-limits. |
| [P3X-234](https://www.gateworld.net/wiki/P3X-234) |  |  | 19-20-?-?-06-? | plains\* | `partial` | Manually dialled by Teal'c after leaving Thor's ship. |
| [P3X-289](https://www.gateworld.net/wiki/P3X-289) |  |  |  | rocky\* |  | The People of the Link; their gate was a museum piece. |
| [P3X-298](https://www.gateworld.net/wiki/P3X-298) |  |  |  | desert\* |  | A fragment from Egypt's pre-dynastic period was found there. |
| [P3X-367](https://www.gateworld.net/wiki/P3X-367) |  |  |  | taiga |  | Alebran's people among tall conifers; Nirrti's genetic experiments. |
| [P3X-403](https://www.gateworld.net/wiki/P3X-403) |  |  |  | rocky\* |  | A huge naquadah deposit (over 53,000 tonnes), mined long ago by Unas slaves whose descendants guard it. |
| [P3X-421](https://www.gateworld.net/wiki/P3X-421) |  |  |  | plains\* |  | A primitive people who once worshipped the Goa'uld. |
| [P3X-439](https://www.gateworld.net/wiki/P3X-439) |  |  |  | forest\* |  | An Ancient colony: a headless colonnade with a repository less than a kilometre from the gate. |
| [P3X-474](https://www.gateworld.net/wiki/P3X-474) |  |  |  | rocky\* |  | On the galaxy's outskirts; uninhabited. |
| [P3X-562](https://www.gateworld.net/wiki/P3X-562) | `CbIiXO` | 14 | 03-28-09-35-24-15 | crystal |  | Home of the Unity crystal beings, mostly shattered by Jaffa; pollen-coloured dust covers the ground. |
| [P3X-584](https://www.gateworld.net/wiki/P3X-584) |  |  | 14-?-?-?-?-? | rocky\* | `partial` | Anubis's underground lab by the gate; its DHD demands a code or diverts travellers. |
| [P3X-595](https://www.gateworld.net/wiki/P3X-595) |  |  |  | plains\* |  | Visited in SG-1's first month (a memorable local drink). |
| [P3X-666](https://www.gateworld.net/wiki/P3X-666) | `PRKWNS` |  | 16-18-11-23-14-19 | plains\* |  | Relics of a long-dead Ancient city. |
| [P3X-775](https://www.gateworld.net/wiki/P3X-775) |  |  |  | beach |  | Island states ruled by the Taldur; Linea's plague killed half the people. |
| [P3X-888](https://www.gateworld.net/wiki/P3X-888) | `TRKmJf` |  | 20-18-11-39-10-32 | forest | `sources_disagree` | A lush deciduous world, thought to be where the Goa'uld and the Unas evolved; larval Goa'uld still swim its waters. Sources differ: Stargate Wiki 20-18-11-39-10-32; RD Anderson 20-18-11-38-10-32. Kept 20-18-11-39-10-32. |
| [P3Y-229](https://www.gateworld.net/wiki/P3Y-229) |  |  |  | rocky (hostile) |  | Collapsed into a singularity to power the second Ori Supergate. Destroyed. |
| [P3Y-294](https://www.gateworld.net/wiki/P3Y-294) |  |  |  | plains\* |  | Its people own a beam weapon; they cut ties with Earth. |
| [P4A-771](https://www.gateworld.net/wiki/P4A-771) |  |  |  | plains\* |  | Jaffa keep the gate under heavy guard. |
| [P4C-452](https://www.gateworld.net/wiki/P4C-452) |  |  |  | rocky\* |  | Rendezvous point for the Prometheus. |
| [P4C-796](https://www.gateworld.net/wiki/P4C-796) |  |  |  | plains\* |  | Scheduled for an SG-2 survey. |
| [P4C-970](https://www.gateworld.net/wiki/P4C-970) |  |  |  | plains\* |  | Locked out of the SGC computer; probably the Aschen homeworld. |
| [P4F-221](https://www.gateworld.net/wiki/P4F-221) |  |  |  | rocky\* |  | An SGC mining team worked there. |
| [P4G-881](https://www.gateworld.net/wiki/P4G-881) | `aGOfLd` |  | 27-07-15-32-12-30 | swamp | `duplicate_address` | A primordial world with plenty of sun and oxygen, like Earth 250 million years ago; no intelligent life. Same address as Abydos, P5C-353 (probably the same dialling footage reused). |
| [P4M-328](https://www.gateworld.net/wiki/P4M-328) |  | 33 |  | plains\* |  | A feuding, technologically sophisticated people; its DHD was lost and rebuilt for a museum. |
| [P4M-399](https://www.gateworld.net/wiki/P4M-399) |  |  |  | rocky\* |  | A small planet on the galaxy's outskirts. |
| [P4M-523](https://www.gateworld.net/wiki/P4M-523) |  |  | 19-21-02-16-?-? | rocky\* | `partial` | Named in a training simulation; probably uninhabited. |
| [P4S-161](https://www.gateworld.net/wiki/P4S-161) |  |  |  | plains\* |  | A Jaffa resistance meeting place, poisoned by the Trust. |
| [P4S-237](https://www.gateworld.net/wiki/P4S-237) | `dmklac` |  | 30-39-37-38-27-29 | rocky |  | Rugged land with pipes from a naquadah refinery below; Lord Mot came with the full moon. |
| [P4S-559](https://www.gateworld.net/wiki/P4S-559) |  |  |  | plains\* |  | Daniel brought artifacts back from it. |
| [P4X-131](https://www.gateworld.net/wiki/P4X-131) |  |  |  | plains\* |  | Full of artifacts of an unknown culture. |
| [P4X-233](https://www.gateworld.net/wiki/P4X-233) |  |  |  | plains\* |  | A Goa'uld ring platform. |
| [P4X-347](https://www.gateworld.net/wiki/P4X-347) |  |  |  | beach |  | Sandy shores under a dim sky; colossal statues line the sea; a Goa'uld pleasure den. |
| [P4X-639](https://www.gateworld.net/wiki/P4X-639) | `DIbLUP` |  | 04-09-28-12-21-16 | plains\* |  | Its sun throws off mass ejections; tornado-like anomalies and geomagnetic storms power an Ancient time machine. |
| [P4X-650](https://www.gateworld.net/wiki/P4X-650) | `geakih` |  | 33-31-27-37-35-34 | rocky\* |  | The later Alpha Site, built into a mountainside, 640 light years from Earth. |
| [P4X-884](https://www.gateworld.net/wiki/P4X-884) |  |  |  | forest\* |  | Togar's base; SG-1 had been told it was a hot sunny beach. |
| [P5C-353](https://www.gateworld.net/wiki/P5C-353) | `aGOfLd` |  | 27-07-15-32-12-30 | rocky (hostile) | `duplicate_address` | Airless and lifeless, pocked with craters; one building held the Orb. Same address as Abydos, P4G-881 (probably the same dialling footage reused). |
| [P5C-629](https://www.gateworld.net/wiki/P5C-629) |  |  |  | plains\* |  | Planned test site of the Seeker project. |
| [P5R-357](https://www.gateworld.net/wiki/P5R-357) | `QTlhif` |  | 17-20-38-34-35-32 | rocky\* |  | Said (as a ruse) to have been abandoned by Baal when its naquadah mines ran dry. |
| [P5S-117](https://www.gateworld.net/wiki/P5S-117) | `ibWZYa` |  | 35-28-23-26-25-27 | forest |  | Green and fertile; one of Baal's main mining sites. |
| [P5S-381](https://www.gateworld.net/wiki/P5S-381) |  |  |  | forest\* |  | Given to the Enkarans, then terraformed by a Gadmeer ship. |
| [P6G-452](https://www.gateworld.net/wiki/P6G-452) |  |  | 27-07-15-32-12-? | plains | `partial` | Lucian Alliance fields of kassa; a day's hyperspace from Earth. Where known, its glyphs match Abydos, P4G-881, P5C-353. |
| [P6J-908](https://www.gateworld.net/wiki/P6J-908) |  |  |  | jungle\* |  | An alien plant brought back from it overran the SGC. |
| [P6Y-325](https://www.gateworld.net/wiki/P6Y-325) |  |  |  | plains\* |  | The primitive Lasarians. |
| [P7J-989](https://www.gateworld.net/wiki/P7J-989) |  |  |  | forest |  | Its people ruined it and hid in virtual reality; the Keeper's gardens made it green again. Its DHD shows a point-of-origin symbol of its own, not one of the game's glyphs. |
| [P7S-441](https://www.gateworld.net/wiki/P7S-441) |  | 29 |  | forest |  | Lush plants and tall mountains; an old watch post on a cliff. |
| [P7X-009](https://www.gateworld.net/wiki/P7X-009) |  |  |  | rocky\* |  | The Prometheus's first destination, never reached. |
| [P7X-377](https://www.gateworld.net/wiki/P7X-377) |  |  |  | rocky\* |  | A pyramid over 1,000 m tall, full of lepton radiation, holding a crystal skull. |
| [P89-534](https://www.gateworld.net/wiki/P89-534) |  |  |  | plains\* |  | Where SG-11 went missing. |
| [P8F-809](https://www.gateworld.net/wiki/P8F-809) |  |  |  | plains\* |  | Visited by SG-3. |
| [P8T-365](https://www.gateworld.net/wiki/P8T-365) |  |  |  | plains\* |  | Mostly Jaffa; under the Ori. |
| [P8T-474](https://www.gateworld.net/wiki/P8T-474) |  |  |  | plains\* |  | Visited by Ori Priors. |
| [P8X-362](https://www.gateworld.net/wiki/P8X-362) |  |  |  | rocky\* |  | Promising mineral scans. |
| [P8X-412](https://www.gateworld.net/wiki/P8X-412) |  |  |  | desert\* |  | A small naquadah mining outpost once ruled by Qetesh. |
| [P8X-873](https://www.gateworld.net/wiki/P8X-873) |  |  |  | plains |  | Grassland, once Goa'uld-held, where Amonet left captured Abydonians. |
| [P9C-882](https://www.gateworld.net/wiki/P9C-882) |  |  |  | plains\* |  | Freed from the Goa'uld, then defended against the Ori. |
| [P9G-844](https://www.gateworld.net/wiki/P9G-844) | `BSdYLO` |  | 02-19-30-25-12-15 | forest\* |  | Sodan homeworld: the Mountains of Dor Tanak; an Ancient transporter. |
| [P9G-844 neighbor](https://www.gateworld.net/wiki/P9G-844_neighbor) |  |  |  | plains\* |  | Near the Sodan world, which trades there. |
| [P9J-333](https://www.gateworld.net/wiki/P9J-333) | `ndlbef` |  | Abydos-30-38-28-31-32 | forest\* | `exclusive_glyph` | Converted to Origin; its animals taken over by extradimensional parasites. |
| [P9Q-281](https://www.gateworld.net/wiki/P9Q-281) |  |  |  | desert |  | No native life; a second sun rises and heats the planet to 200 °F. |
| [P9X-391](https://www.gateworld.net/wiki/P9X-391) |  |  |  | desert |  | Sandy and windy; Ancient ruins. |
| [Pangar](https://www.gateworld.net/wiki/Pangar) | `ROKDSe` | 18 | 18-15-11-04-19-31 | plains\* | `poo_in_address` | The Pangarans make tretonin from symbiotes; once Ra's, where Egeria was held. |
| [PAS-A81](https://www.gateworld.net/wiki/PAS-A81) | `BQhRiY` |  | 02-17-34-18-35-25 | plains\* |  | Logged in the SGC dialing computer. |
| [PGG-002](https://www.gateworld.net/wiki/PGG-002) |  |  |  | rocky (hostile) |  | Consumed by a black hole to power an Ori Supergate. Destroyed. |
| [PJ2-445](https://www.gateworld.net/wiki/PJ2-445) | `KIRSTY` |  | 11-09-18-19-20-25 | plains\* |  | Wide open land; simple humanoids live in groves of igloo-like caves, bound to an odd plant. |
| [Planet of Camelot](https://www.gateworld.net/wiki/Planet_of_Camelot) | `TBiHZO` |  | 20-02-35-08-26-15 | forest\* |  | PX1-767: King Arthur's Camelot and Merlin's library. |
| [Planet of the Linvers](https://www.gateworld.net/wiki/Planet_of_the_Linvers) |  |  |  | rocky |  | Dark; old Goa'uld walls enclose the place where the Linvers died. |
| [Planet of the water lifeforms](https://www.gateworld.net/wiki/Planet_of_the_water_lifeforms) |  |  |  | beach |  | The gate lies under the surface of the liquid life form, among Ancient ruins. |
| [Praxeon](https://www.gateworld.net/wiki/Praxeon) |  |  |  | rocky\* |  | Baal built his time machine there; less than a day from Earth by hyperspace. |
| [Proclarush](https://www.gateworld.net/wiki/Proclarush) | `iCehEQ` |  | 35-03-31-34-05-17 | volcanic | `sources_disagree` | "Lost in fire": overrun by volcanism; ruins of the Ancient city Taonas. Sources differ: Stargate Wiki 35-03-31-34-05-17; RD Anderson 35-03-31-29-05-17. Kept 35-03-31-34-05-17. |
| [PT1-AA1](https://www.gateworld.net/wiki/PT1-AA1) | `THkeDa` |  | 20-08-37-31-04-27 | plains\* |  | Logged in the SGC dialing computer. |
| [PWW-98C](https://www.gateworld.net/wiki/PWW-98C) |  |  |  | plains\* |  | Logged in the SGC dialing computer. |
| [PX3-595](https://www.gateworld.net/wiki/PX3-595) |  |  | ?-31-24-?-?-? | forest\* | `partial` | The primitive Tiernods hide from predators with an Asgard cloak kept in a cave. |
| [PX3-808](https://www.gateworld.net/wiki/PX3-808) |  |  |  | desert\* |  | An archaeological dig. |
| [PX7-455](https://www.gateworld.net/wiki/PX7-455) |  |  |  | plains\* |  | Never visited in this reality. |
| [PX9-757](https://www.gateworld.net/wiki/PX9-757) | `cMQljJ` |  | 29-13-17-38-36-10 | forest |  | Dense forest; Apophis built a prototype ship there. |
| [PXY-887](https://www.gateworld.net/wiki/PXY-887) |  |  |  | taiga |  | Salish people in a wooded land, with a trinium mountain and a river. |
| [Reese's homeworld](https://www.gateworld.net/wiki/Reese's_homeworld) | `UCfPNE` |  | 21-03-32-16-14-05 | rocky\* |  | An advanced people destroyed by Reese's Replicators. |
| [Revanna](https://www.gateworld.net/wiki/Revanna) | `kIRWZV` |  | 37-09-18-23-26-22 | plains |  | Grassland and deciduous woods; a Tok'ra base destroyed by Zipacna. |
| [Rogue N.I.D. planet](https://www.gateworld.net/wiki/Rogue_N.I.D._planet) | `lbOiCS` |  | 38-28-15-35-03-19 | rocky |  | Dark and empty; the rogue NID used a vast stone ruin on a rocky peak. |
| [Sahal](https://www.gateworld.net/wiki/Sahal) | `cRSTUV` |  | 29-18-19-20-21-22 | rocky\* |  | Ancient name Valos Cor. Stone ruins, abandoned some 40,000 years ago. |
| [Sartorus](https://www.gateworld.net/wiki/Sartorus) |  |  |  | plains\* |  | A Free Jaffa settlement levelled by a Prior. |
| [Shavadai homeworld](https://www.gateworld.net/wiki/Shavadai_homeworld) |  |  |  | plains |  | Simarka: rich, fertile land of horse-riding tribes. |
| [Tagrea](https://www.gateworld.net/wiki/Tagrea) | `ERUSGl` | 25 | 05-18-21-19-07-38 | desert |  | P3X-744. Industrial Tagreans; desert plains and the wastelands of Anhur, where the gate lay buried. |
| [Tartarus](https://www.gateworld.net/wiki/Tartarus) | `gbWZPe` |  | 33-28-23-26-16-31 | rocky |  | Anubis's Kull base; deep chasms. |
| [Tegalus](https://www.gateworld.net/wiki/Tegalus) |  |  |  | plains\* |  | Two nations in a 1920s-like industrial age, wrecked by war. |
| [Tevaris's planet](https://www.gateworld.net/wiki/Tevaris's_planet) |  |  |  | plains\* |  | Visited by a Prior who turned out to be Daniel. |
| [Tok'ra homeworld](https://www.gateworld.net/wiki/Tok'ra_homeworld) |  | 11 |  | plains\* |  | A glittering Tok'ra city (in the timeline of "Continuum"). |
| [Tollan (planet)](https://www.gateworld.net/wiki/Tollan_(planet)) | `FgakKR` | 2 | 06-33-27-37-11-18 | volcanic (hostile) |  | The first Tollan home, made uninhabitable when its orbit shifted; massive volcanism. |
| [Tollana](https://www.gateworld.net/wiki/Tollana) | `DcHVRY` | 2 | 04-29-08-22-18-25 | plains\* |  | The second Tollan home; settled by ship, the Nox built its gate; destroyed by Anubis. |
| [Utopian planet](https://www.gateworld.net/wiki/Utopian_planet) | `CORKNJ` |  | 03-15-18-11-14-10 | heath\* |  | P5X-777: a Furling building on the edge of a huge precipice, with an arch to the moon. |
| [Vagonbrei](https://www.gateworld.net/wiki/Vagonbrei) | `CHBLSd` |  | 03-08-02-12-19-30 | forest\* |  | A village of corpses killed by a sleeping sickness. |
| [Velona](https://www.gateworld.net/wiki/Velona) | `CJINjS` |  | 03-10-09-14-36-19 | rocky\* |  | P4X-636: an advanced people wiped out by the Ancients. |
| [Vis Uban](https://www.gateworld.net/wiki/Vis_Uban) | `diamUP` |  | 30-35-27-39-21-16 | forest\* |  | The last Ancient city, never finished; Shamda's people live nearby. |
| [Volia](https://www.gateworld.net/wiki/Volia) |  |  |  | plains\* |  | P3A-194: Volians of Celtic descent in an industrial age, conquered by the Aschen. |
| [Vorash](https://www.gateworld.net/wiki/Vorash) | `cEjFWF` |  | 29-05-36-06-23-06 | desert | `repeated_glyph` | A desert world, Tok'ra base; destroyed with its star. |
| [Vyus](https://www.gateworld.net/wiki/Vyus) | `CANDIE` |  | 03-01-14-04-09-05 | plains\* | `exclusive_glyph` | An industrial-age city with airships in its sky; the Vorlix memory plague. |
| [Yu's homeworld](https://www.gateworld.net/wiki/Yu's_homeworld) |  |  |  | forest\* |  | A palace in ancient Chinese style with mountains on the horizon. |

## Pegasus (47)

| Name | Address | PoO | Canon glyphs | Biome | Flags | Notes |
|---|---|---|---|---|---|---|
| [177](https://www.gateworld.net/wiki/177) |  |  |  | plains\* |  | Simple, friendly villagers with Genii spies among them. |
| [Asuras](https://www.gateworld.net/wiki/Asuras) |  |  | Pegasus 01-06-25-34-16-30 | rocky\* | `other_galaxy` | The world the Ancients set aside for the Asurans. |
| [Athos](https://www.gateworld.net/wiki/Athos) |  |  | Pegasus 10-07-34-26-28-20 | forest\* | `other_galaxy` | Athosian homeland, agrarian; ruins of an Ancient city near the village. |
| [Belkan](https://www.gateworld.net/wiki/Belkan) |  |  |  | plains\* |  | A busy trading post. |
| [Dagan](https://www.gateworld.net/wiki/Dagan) |  |  | Pegasus 15-03-24-15-05-31 | plains\* | `other_galaxy` | The Daganians; old name Sudaria; a monastery and Quindosim ruins. |
| [Dorandan homeworld](https://www.gateworld.net/wiki/Dorandan_homeworld) |  |  |  | rocky\* |  | Project Arcturus ran out of control there; its people were wiped out. |
| [Eldred's planet](https://www.gateworld.net/wiki/Eldred's_planet) |  |  | Pegasus 02-08-11-32-05-? | forest\* | `other_galaxy` | Villages around a mostly buried Ancient city ship that fires drones. |
| [Ford's outpost](https://www.gateworld.net/wiki/Ford's_outpost) |  |  | Pegasus 09-18-12-18-21-? | forest | `other_galaxy` | Plenty of plants and a cave network near the gate. |
| [Genii homeworld](https://www.gateworld.net/wiki/Genii_homeworld) |  |  | Pegasus 36-15-13-24-03-23 | plains\* | `other_galaxy` | Farmers on the surface, a nuclear-age city in bunkers below. |
| [Hoff](https://www.gateworld.net/wiki/Hoff) |  |  | Pegasus 31-24-09-26-15-05 | plains\* | `other_galaxy` | A city of book archives; the Hoffans' anti-Wraith drug. |
| [Jenev](https://www.gateworld.net/wiki/Jenev) |  |  |  | plains\* |  | Polite people who want nothing to do with Atlantis. |
| [Keturah's planet](https://www.gateworld.net/wiki/Keturah's_planet) |  |  |  | forest\* |  | Poor villagers, culled by the Wraith. |
| [Lantea](https://www.gateworld.net/wiki/Lantea) |  |  | 19-21-02-16-15-08-20; Pegasus 11-17-13-22-09-01 | beach | `eight_chevrons` `other_galaxy` | Ocean world; Atlantis rose to its surface. |
| [Lucius's planet](https://www.gateworld.net/wiki/Lucius's_planet) |  |  | Pegasus 01-23-30-32-20-18 | plains\* | `other_galaxy` | Lucius Lavin's village, some way from the gate. |
| [M1B-129](https://www.gateworld.net/wiki/M1B-129) |  |  | Pegasus 23-32-30-01-18-20 | forest | `other_galaxy` | Forest around the gate; a Wraith lab in a cave. |
| [M1K-439](https://www.gateworld.net/wiki/M1K-439) |  |  |  | jungle |  | Many waterfalls; considered for an Alpha Site. |
| [M1M-316](https://www.gateworld.net/wiki/M1M-316) |  |  |  | jungle |  | Lush and seemingly empty, until a dinosaur-like beast appeared. |
| [M35-117](https://www.gateworld.net/wiki/M35-117) |  |  |  | beach |  | New Lantea, where Atlantis was moved; five moons, often only two in sight. |
| [M3A-716](https://www.gateworld.net/wiki/M3A-716) |  |  |  | tundra\* |  | On the outer edge of Pegasus, near the gate bridge. |
| [M3B-242](https://www.gateworld.net/wiki/M3B-242) |  |  |  | rocky\* |  | On the outer edge of Pegasus, near the gate bridge. |
| [M3D-293](https://www.gateworld.net/wiki/M3D-293) |  |  |  | heath\* |  | On the outer edge of Pegasus, near the gate bridge. |
| [M3E-265](https://www.gateworld.net/wiki/M3E-265) |  |  |  | plains\* |  | On the outer edge of Pegasus, near the gate bridge. |
| [M3R-428](https://www.gateworld.net/wiki/M3R-428) |  |  |  | rocky\* |  | Uninhabited; its gate orbits in space. |
| [M3X-387](https://www.gateworld.net/wiki/M3X-387) |  |  |  | forest\* |  | A fear-feeding creature came back from it. |
| [M4D-058](https://www.gateworld.net/wiki/M4D-058) |  |  | Pegasus 34-09-13-25-21-23 | plains\* | `other_galaxy` | Hallonans and Geldarans, run as an Ancient experiment from Atlantis. |
| [M4F-788](https://www.gateworld.net/wiki/M4F-788) |  |  | Pegasus 07-13-21-?-?-05 | rocky\* | `other_galaxy` | Uninhabited; first link of the gate bridge to Midway. |
| [M4H-212](https://www.gateworld.net/wiki/M4H-212) |  |  |  | plains\* |  | Full of Genii spies. |
| [M4X-337](https://www.gateworld.net/wiki/M4X-337) |  |  | Pegasus 02-05-15-08-31-33 | rocky | `other_galaxy` | A barren planet. |
| [M5S-224](https://www.gateworld.net/wiki/M5S-224) |  |  |  | swamp\* |  | Home of fog-like non-corporeal beings; its gate draws power from them. |
| [M6H-491](https://www.gateworld.net/wiki/M6H-491) |  |  |  | plains\* |  | The only place the herbs for Lucius's potion grow; three Wraith hives moved in. |
| [M6R-125](https://www.gateworld.net/wiki/M6R-125) |  |  |  | rocky\* |  | On the outer edge of Pegasus; backup link of the gate bridge. |
| [M6R-867](https://www.gateworld.net/wiki/M6R-867) |  |  |  | rocky\* |  | Almost levelled by the Wraith; some warehouses still stand. |
| [M7G-677](https://www.gateworld.net/wiki/M7G-677) |  |  |  | forest\* |  | Villages under an Ancient shield that stops Wraith technology. |
| [M85-393](https://www.gateworld.net/wiki/M85-393) |  |  |  | desert |  | Seen only at night; the daytime heat would be a real problem. |
| [M8R-169](https://www.gateworld.net/wiki/M8R-169) |  |  |  | ice |  | Its ocean lies under thick ice. |
| [Manaria](https://www.gateworld.net/wiki/Manaria) |  |  |  | plains\* |  | Refuge from a hurricane on Lantea; Satedans live there. |
| [New Athos](https://www.gateworld.net/wiki/New_Athos) |  |  |  | plains\* |  | The second Athosian home. |
| [Olesia](https://www.gateworld.net/wiki/Olesia) |  |  | Pegasus 01-08-02-32-09-21 | beach | `other_galaxy` | A beautiful world; a prison island in a great ocean. |
| [Orin's planet](https://www.gateworld.net/wiki/Orin's_planet) |  |  |  | forest\* |  | Culled by a Wraith armada. |
| [P3M-736](https://www.gateworld.net/wiki/P3M-736) |  |  |  | jungle |  | A UV index near 1,000 by day; dense flowering foliage holds so much light it blurs scanners at night. |
| [P3X-447](https://www.gateworld.net/wiki/P3X-447) |  |  |  | plains\* |  | A Wraith hive landed there. |
| [Planet of the Cloister](https://www.gateworld.net/wiki/Planet_of_the_Cloister) |  |  | Pegasus 31-13-08-07-34-02 | forest\* | `other_galaxy` | A time-dilation field (250 to 1) inside a crater; a refuge for those seeking ascension. |
| [Proculus](https://www.gateworld.net/wiki/Proculus) |  |  | Pegasus 09-09-08-31-15-? | mediterranean | `other_galaxy` | Mild and well watered; protected by Chaya; its gate orbits the planet. |
| [Sateda](https://www.gateworld.net/wiki/Sateda) |  |  | Pegasus 01-21-18-15-20-34 | rocky\* | `other_galaxy` | Ruins of an advanced society culled by the Wraith. |
| [Taranis](https://www.gateworld.net/wiki/Taranis) |  |  | Pegasus 02-09-05-09-18-07 | geothermal | `other_galaxy` | An Ancient shield ran on a super-volcano's heat, which erupted from overuse. |
| [Wraith homeworld](https://www.gateworld.net/wiki/Wraith_homeworld) |  |  | Pegasus 26-12-01-24-24-08 | forest | `other_galaxy` | Rings of gas round the planet tint its light blue; trees grow on a half-buried hive ship; the gate orbits in space. |
| [Zaddik's planet](https://www.gateworld.net/wiki/Zaddik's_planet) |  |  |  | forest\* |  | Villages, mountains and wilderness; at least two moons; the gate is in high orbit. |

## Ida (the Asgard galaxy) (2)

| Name | Address | PoO | Canon glyphs | Biome | Flags | Notes |
|---|---|---|---|---|---|---|
| [Halla](https://www.gateworld.net/wiki/Halla) |  |  | 28-02-22-03-27-09-? | rocky\* | `eight_chevrons` `partial` `other_galaxy` | An Asgard world given over to a time-dilation trap for the Replicators. |
| [Othalla](https://www.gateworld.net/wiki/Othalla) |  |  | 11-27-23-16-33-03-09 | plains\* | `eight_chevrons` `other_galaxy` | An Asgard world in the Ida galaxy, reached with an 8-chevron address. The French wiki reads the last glyph (09) as a point of origin; it is the 8th chevron's glyph, dialled from Earth. |

## Destiny's galaxies (Stargate Universe) (4)

| Name | Address | PoO | Canon glyphs | Biome | Flags | Notes |
|---|---|---|---|---|---|---|
| [Cloverdale planet](https://www.gateworld.net/wiki/Cloverdale_planet) |  |  | Destiny 01-13-17-19-?-? | jungle\* | `other_galaxy` | Aggressive half-plant, half-animal creatures spread spores. |
| [Lime planet](https://www.gateworld.net/wiki/Lime_planet) |  |  | Destiny 07-08-14-17-32-?-33 | desert | `other_galaxy` | Desert with a dry lake bed full of lime; a dust-devil life form. |
| [Pulsar planet](https://www.gateworld.net/wiki/Pulsar_planet) |  |  | Destiny 04-17-23-32-36-? | rocky | `other_galaxy` | A desolate world near a pulsar. |
| [Water planet](https://www.gateworld.net/wiki/Water_planet) |  |  | Destiny 15-31-08-22-35-29 | ice (hostile) | `other_galaxy` | Frozen waste: thin air of ~95% CO₂, −47 °C by the gate, ammonia in the ice, frequent quakes. |

\* biome guessed: the pages say nothing of the land.

## Other canon addresses (no GateWorld world)

Addresses the sources give for places GateWorld has no planet page for. They are not in `LORE_PLANETS` (nothing is known
of the worlds), but they could be reserved too.

| Place | Source | Glyphs | Letters | Flags |
|---|---|---|---|---|
| Clava dream 1 | RD Anderson | 14-21-16-11-30-07 | `NUPKdG` |  |
| Clava dream 2 | RD Anderson | 26-20-35-32-23-04 | `ZTifWD` |  |
| Destroyers (Ha'tak) | RD Anderson | 03-32-16-08-10-12 | `CfPHJL` |  |
| P34-353J | RD Anderson | 38-09-28-15-35-03 | `lIbOiC` |  |
| P9C-372 | RD Anderson | 25-08-18-29-04-22 | `YHRcDV` |  |
| PB5-926 | RD Anderson | 12-36-23-18-07-27 | `LjWRGa` |  |
| Unnamed planet (Unending) | RD Anderson | 09-18-27-15-21-36 | `IRaOUj` |  |
| PX3-29A ("The Fifth Race" list) | Stargate Wiki (fr) | 13-24-28-04-36-04 | `MXbDjD` | repeated_glyph |
| P2J-3X1 ("The Fifth Race" list) | Stargate Wiki (fr) | 22-04-08-32-Abydos-18 | `VDHfnR` | exclusive_glyph |
| P5D-64Z2 ("The Fifth Race" list) | Stargate Wiki (fr) | 32-14-15-35-31-08 | `fNOieH` |  |
| PF4-8T2 ("The Fifth Race" list) | Stargate Wiki (fr) | 06-38-36-34-33-35 | `Fljhgi` |  |
| P6T-9DA ("The Fifth Race" list) | Stargate Wiki (fr) | 17-37-02-10-26-05 | `QkBJZE` |  |
| PN7-F4E ("The Fifth Race" list) | Stargate Wiki (fr) | 14-27-23-03-31-15 | `NaWCeO` |  |
| P4F-08T ("The Fifth Race" list) | Stargate Wiki (fr) | 37-07-?-20-09-30 |  | partial |

The "Clava Thessara Infinitas" addresses are from implanted dreams and the "Destroyers" one is a Ha'tak, not a planet.
The French wiki also gives Athos: Pegasus 10-7-34-26-28-20; Hoth (the ice planet of "Water"): Destiny 15-31-8-22-35-29; Desert planet ("Air"): Destiny 7-8-14-17-32-?-33; Tropical planet ("Time"): Destiny 3-34-12-7-19-10-17; Planet ("Intervention"): Destiny 4-17-23-32-36-? (other galaxies' glyphs).

## Left out

GateWorld pages that are the same world as another entry: Aschen homeworld (P4C-970), Sudaria (Dagan), Taoth Vaclarush (Castiana), Valos Cor (Sahal), Terra (Earth), PX7-377 (P7X-377);
plus 31 redirects (for example Bedrosia and Optrica to P2X-416, Simarka to the Shavadai homeworld).

Worlds without a known Stargate, or only mentioned:

| Page | Why |
|---|---|
| Adara II | No Stargate: reached by Asgard ship (the Stargate Wiki lists it off the gate network). |
| Ardena | Not known to have a Stargate (the Talthuns flew there). |
| Celestis | In the Ori galaxy; no Stargate shown. |
| Crashdown planet | Reached by shuttle; no Stargate. |
| Eden | Reached by shuttle; no Stargate known. |
| Enkaran homeworld | Off the gate network (Stargate Wiki). |
| Gadmeer homeworld | Destroyed long ago; no Stargate known. |
| Ne'tu | A moon reached by ship and rings; off the gate network. |
| Orilla | No Stargate shown; the Asgard came by ship. |
| Serita | Destroyed before the series; no Stargate known. |
| Talthus | Off the gate network (Stargate Wiki). |
| Tichenor moon | A ship rendezvous; no Stargate known. |
| Tobin (planet) | A ship rendezvous ringed by mines; no Stargate known. |
| Utopian moon | Reached through a Furling arch, not a Stargate. |
| Ver Omesh | Only in the Book of Origin. |
| Ma'chello's homeworld | Destroyed; not even certain which world it was. |
| Adora | Only mentioned. |
| Amon Shek | Only mentioned. |
| Amra | Only mentioned. |
| Belote | Only mentioned. |
| Belsa | Only mentioned. |
| Cerador | Only mentioned. |
| Co'rak | Only mentioned (bombarded from orbit). |
| Edowin | Only seen from space. |
| Entak | Only mentioned. |
| Goronak | Only mentioned. |
| Jebanna | Only mentioned. |
| Katana | Only mentioned. |
| Malkshur | Only mentioned. |
| Marloon | Only mentioned. |
| Meronat | Only mentioned. |
| Oran | Only mentioned. |
| Reetalia | Only mentioned. |
| Rolan | Only mentioned (a convoy destroyed nearby). |
| Selenis | Only mentioned. |
| Serras-Dia | Only mentioned. |
| Valon | Only mentioned. |

## In the game (2026-12-05)

The owner's choices, wired in by `packages/shared/src/loreWorlds.ts`, `loreFit.ts`, `loreSeeds.ts` and
`server/src/db/lore.ts`:

- **Which worlds:** the Milky Way's (182), Earth aside (the game's own home). The other galaxies later.
- **Seeds:** each world's seed gives the world canon shows (`loreFit.ts`): its biome, breathable air or not, its
  moons and suns where canon counts them, a gas giant only where canon has one, a Sun-like star over the worlds people
  live on, a black hole for P3W-451, the Land of Light locked to its star with its gate on its night side. Found once
  by `scripts/lore-seeds.ts` (four each, from 1,700,000,000 up; the first free one used).
- **New kinds:** the Planet of the water lifeforms, P3L-997 and Heliopolis have their gates under the sea; Hadante
  and P3R-272 underground.
- **Addresses:** canon wherever it can be dialled. BP6-3Q1, Khonsu's planet and Vorash: the repeated glyph changed;
  Hathor's planet, Vyus, M4C-862, Madrona, Orban and P9J-333: Earth's or Abydos's glyph changed (the new glyph drawn
  from the world's seed). Pangar keeps its address, its point of origin moved out of it. Of the worlds sharing an
  address, Abydos, Altair and Hanka keep it; P4G-881, P5C-353, Juna and P3X-116 draw theirs from their seeds, as do
  the worlds whose address the series never shows. A world with no canon point of origin takes the glyph in the
  fewest canon addresses (the fewest routes blocked).
- **Gone:** Vorash is listed, but its gate is gone: dialling it fails.
- **The built-in planets:** Abydos and Tollan are the canon ones (migration 6), given their canon seeds; Tollana is
  added beside them.
- **Clashes with players' planets:** the canon world wins: a player's planet with its name gets " (renamed)", one with
  its canon address draws its seed's next address.
- **Added at startup** (`ensureLorePlanets`), once the built-in planets exist; run again, it changes nothing.

### What canon builds there (for the civilisation layer, later)

Kept in `LORE_BUILT` (loreWorlds.ts), not drawn yet:

- **Cities and towns** (16): Abydos, Argos, Burrock's homeworld, Galar, Hebridan, Langara, Orban, P3X-775, P4M-328, Pangar, Tagrea, Tegalus, Tok'ra homeworld, Tollana, Volia, Vyus.
- **Villages** (19): 865, Arkhan's planet, Cal Mah, Cartego, Cimmeria, Edora, Hak'tyl (I), Hak'tyl (III), K'Tau, Madrona, Medieval Christian planet, Nassya, P2X-416, P2X-885, P3X-367, PXY-887, Sartorus, Shavadai homeworld, Vagonbrei.
- **Bases, fortresses, mines and outposts** (30): Alpha Site, Altair, Apophis's training camp, Arkad's planet, Baal's outpost, Delmak, Erebus, Euronda (the gate indoors), Hathor's planet, Icarus planet, Khonsu's planet, Lizan's planet, P2C-257, P2M-903, P2X-887, P3R-118, P3R-636, P3S-452, P3X-584, P4A-771, P4S-237, P4X-650, P4X-884, P5S-117, P7S-441, P8X-412, Praxeon, Revanna, Tartarus, Vorash.
- **Temples and palaces** (5): Dakara, Kheb, P2X-338, P7X-377, Yu's homeworld.
- **Ruins** (23): BP6-3Q1, Castiana, Heliopolis, Latona, Martin's homeworld, P3L-997, P3R-233, P3R-272 (the gate indoors), P3X-439, P3X-666, P4X-347, P5C-353, P9X-391, Planet of Camelot, Planet of the Linvers, Planet of the water lifeforms, Proclarush, Reese's homeworld, Rogue N.I.D. planet, Sahal, Utopian planet, Velona, Vis Uban.
