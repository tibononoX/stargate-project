# Volcanoes, 14: worlds that die of it

Part of [volcanoes](../33-volcanoes.md). Marks as there. Written on 2026-12-31 by Doc - Research and plans. The owner, that day: "With that plan, can a currently perfectly livable plane become unlivable because it has huges colvanoss erupting, for example? (we have a few examples of that in the show, Tollan for ex)", then "Yes add it, and make it part of the seeding ssystem if posssible, so that we some worlds can already have gone through that / As always keeping it realistic".

**Asked for by the owner; not begun, as all of this plan.** Two steps: VO16, a world's past, told by its seed; VO17, a world that is dying now.

## In short

- **No single volcano ends a world.** The greatest known cooled the Earth by some 1 to 4 °C for a few years, and people lived through it. What ends one is a flood of lava that goes on for a hundred thousand years, tides that knead it, or a climate that never comes back.
- **It follows from a rule we have, not from a new roll of the dice.** Our land's rules give a world its flood basalts by seed ([terrain 2.12](../../terrain/2.12-volcanoes.md), stream 2008, not built). Give each its **age**, and the age of the youngest says where the world is: whole, dying, broken, healing, healed.
- **By the Earth's own odds, of the worlds with plates and life: 1 in 12 is still healing, 1 in 115 is broken, 1 in 800 is dying today.**
- **The air is not what goes first.** Oxygen lasts a million years or more after the plants. A world just broken can be breathed: hot, bare, gullied, silent. Only worlds dead for millions of years, or kneaded like Io, have an air that kills at once.
- **A dying takes some 60,000 years; its worst spells take days to open.** So a player finds a world in the middle of it, and may see one such spell begin. Nobody watches a whole world die in a few weeks: that would not be real.

## Three ways a world is lost

| Way | What happens | How sure |
|---|---|---|
| **A flood of lava** | Fissures, not mountains. The Siberian one: some 4 million km³ of rock over 7 million km², in one to two million years. One flow, 30 to 70 m thick, went 500 km in six days; over 1 km³ a day came out of each km of fissure. CO2 went from some 400 to 2,500 ppm, the warmth up by 8 °C, 81 % of the sea's species and 70 % of the land's back-boned ones were lost, in 60,000 years give or take 48,000 | [R: Siberian Traps, Flood basalt, Permian-Triassic extinction event] |
| **Tides** | Its moon or planet's way is made oval and it is kneaded. The heat goes as the square of how oval, and as one over the sixth power of the distance. Io gives off some 2 W/m², held to be about the most a living world bears, though not a hard limit. Our rules have it: `giant_tides`, `tidal_flux`, and at twenty times the Earth's heat a world is all volcanoes (`regime_of`, `Heatpipe`) | [R: Tidal heating]; [S: Jackson and others, 2008, and later papers]; [C: `rules/src/calendar.rs`, `geology.rs`] |
| **Baked for good** | Two floods of lava close in time, before the first one's CO2 is gone: the seas boil away and the world is a Venus. The Earth may have been lucky: the greatest of its floods had some 30 chances in 100 of overlapping one as large | [S: Way, Ernst and Scargle, 2022: a conjecture of theirs] |

- **Not a way**: one great eruption. Toba, some 3,800 km³, cooled the world by 1.5 to 4 °C, back within some 5 years; people came through [R: Youngest Toba eruption].
- **Tollan** is the second way, hurried: its neighbour world's end shifted its orbit, volcanoes broke out everywhere, the air grew poisonous, and lava came over its gate [S: the show's fan pages; they do not agree on the neighbour's name, nor whether the shift or a war did it]. In nature nothing shifts an orbit in a few years: so this cause is the show's own, for its own worlds, and for a scenario; never drawn by a seed.
- **Proclarush**, "lost in fire", and **Taranis**, whose volcano was overdrawn, are the show's others [D: [the show's worlds](../../LORE_PLANETS.md)].

## How often: the sums

On the Earth, eleven floods of lava in 250 million years: one every 23 million [R: Flood basalt; ours: 20 to 30]. Five of them are linked with great dyings [R], so some 45 in 100 kill [sum]. The odds that a world's youngest is younger than so many years, times that share [sum]:

| Where a world is | Its youngest killing flood began | Of worlds with plates and life |
|---|---|---|
| **Dying** | under 60,000 years ago | 0.12 %: 1 in 800 |
| **Broken** | 60,000 to 500,000 years ago | 0.87 %: 1 in 115 |
| **Healing** | 0.5 to 5 million years ago | 8.0 %: 1 in 12 |
| **Healed** | longer ago, or it killed nothing | the rest, with an old plateau of lava steps or none |

- **Among the gate's 182 worlds**, if half have plates and life [M]: one broken, some seven healing, none dying but by a chance of 1 in 9. To be counted with VO1's own count.
- **The hostile volcanic worlds we draw today** (`HOSTILE_BIOMES`, and every moon at Io's tides) stay as many as they are. They get a past: **once alive** where the world is of a size, a light and a water that could have been (tides or a second flood ended it), **never alive** elsewhere.

## What is seen, by how long ago

| Since the worst | The land | The air | Livable? |
|---|---|---|---|
| **In a spell, now** | Lava over whole countries, a dim red sun, sour rain, ash; leaves burnt off under the haze, trunks standing | Poisonous near the fissures only: below | By place: no within some thousand km, hard elsewhere |
| **Decades** | Grey standing trunks, ash gullied 10 m deep, first weeds. (Trunks still stood after 20 years in 1980's blast [R: part 6]) | Clears in weeks to years once it stops | Yes, but bare |
| **Thousands to 500,000 years** (**broken**) | No trees. Soil washed off the hills into the valleys; rivers that wound now run **braided**, in many shallow threads over gravel [S: Ward and others 2000, South Africa; a study of 2019, China, which puts it down to drought more than to the plants]; blown sand; low weeds, few kinds, the same everywhere. Black lava plains with islands of old hills | Breathed. CO2 at 2,500 ppm harms nobody. 8 °C warmer | At the poles and heights, yes; damp heat kills on the warm lowlands |
| **0.5 to 5 million years** (**healing**) | Ferns, reeds and herbs, then thin young woods of few kinds; no bog, no peat for some 10 million [S]; the lava's steps weathered red-brown | Ours | Yes: strange and poor |
| **Dead by tides or baked**, long ago | Lava on lava, no soil; dry sea beds with their salt, valleys that no river cuts any more: what says it was once alive | CO2 and sulphur, 1 to 6 bar, no oxygen: as our hostile volcanic worlds are drawn (`Drawn::burning`) | Never |

- **Oxygen is the clock.** With no plants it lasts some two million years [S: an astrobiology primer; others say "millennia" of safe breathing]. So a world lost a short while ago, Tollan first, **keeps its oxygen**: today's draw gives it 0.1 to 1 %, right only for one long dead.
- **How far the poison reaches** [sum]: our rule calls sulphur gas deadly from 20 ppm (`survival`, 2e-5 bar); 100 is the workers' limit of danger to life, 1,000 kills in ten minutes [R: Sulfur dioxide]. A spell of 10 km³ a day, at 8 million tonnes of gas a km³ (1783's ratio, its 15 km³ from memory [M]) and 5 days before rain and air take it [M], holds 400 million tonnes: 0.3 ppm if spread over half the world, 20 ppm only over some 4 million km², a country 2,000 km across. **So it is by place and by wind**, and it can be fled: downwind is deadly, the other side of the world hazy, cold and dim.

## How it is seeded (VO16)

`rules/src/environment/past.rs`, new and pure: `past_of(seed) -> Past { cause, stage, years }`.

1. The world is drawn as today, with nothing of its draws moved: `seeded_planet` first, then its regime.
2. **Its floods of lava** by stream 2008: none to five, each with its age, its size, its way of killing or not. On a world of plates, a lid that floods over, or a still one that is young enough. The land builds them: plateaus of steps 10 to 50 m thick, worn by their age. This is what [terrain 2.12](../../terrain/2.12-volcanoes.md) asks and nobody has built.
3. The youngest killing one, or the tides, or both, give the stage and the years.
4. **The stage bends what was drawn**: warmth, CO2, haze; which plants and how many kinds; trees or none; rivers braided; the ground barer. By numbers the rules read already (the climate map's, the plants' kinds): no new cover, for there is no room (32 in five bits).
5. **The show's worlds are told, not drawn**: Tollan and Proclarush by name, with their cause and their years; the show's others keep what they are.
- **A game never begins on a dying or a broken one**: `limits::livable` refuses them. On a healing one it may.
- Who asks a world's seed (some twenty places, `seeded_planet` and `resolve_environment`) asks as before: **the past is a fact of the seed; only a dying world's day is a matter of the date**, and that comes by the eruptions' record.

## A world that is dying now (VO17)

- A flood of 1 million km³ in 60,000 years, 1,000 km³ at a time, is one spell every 60 years [sum], each of some years [M]. `eruptions.rs` gives such a world that calendar on top of its common volcanoes: a spell opens as a row of fountains tens of km long; in days, lava lakes and floods over plains; the haze, the dark, the sour rain; the cold for its years, then the heat.
- **Livable is asked of a place and a moment**: `survival` with the day's own amounts at that place (sulphur gas, warmth), from weather 11b's four amounts. The book, the glass and the hand scanner tell it: "poisonous here today".
- **The gate still works**, and the news in the address book says what one goes into. Where lava could reach the gate the world is not given one: a gate stands on high ground or an island of old hills.
- **Nobody is hurt until harm exists** ([part 13](13-as-it-happens.md), 2): it is told, coughed at and seen.
- **To be seen at all it must be helped**: by the odds alone, no world of the gate's opens such a spell in a player's life. The owner's choice 7 ([part 12](12-choices-and-sources.md)).

## What must hold

The same for every player from the seed and the date; the shares over 100,000 seeds within a tenth of the table's; no canon world changed but those told by name; no game begun on a dying or broken world; every "once alive" world has a sign of it one can find from the ground.

## What I am least sure of

- **The share that kills** (five of eleven): one author counts all eleven, others fewer. It moves every share.
- **How a spell of a great flood goes**: how long, how far apart, how much gas. Nobody has seen one; the figures above are sums on guesses.
- **How long oxygen lasts**: two sources that disagree.
- **The pages on Tollan refused to be read**; what is told here is a search's answer.

## Sources

Read by readers, 2026-12-31 [R]: Wikipedia, Siberian Traps, Permian-Triassic extinction event, Large igneous province, Flood basalt, Tidal heating, Tidal heating of Io, Geology of Venus, Supervolcano, Youngest Toba eruption, Sulfur dioxide (the long ones in part).

By a search's answer [S]: [Way, Ernst and Scargle, 2022](https://arxiv.org/abs/2204.12475); [Jackson and others, 2008](https://arxiv.org/abs/0808.2770) and [Tidal Venuses](https://arxiv.org/abs/1203.5104); [rivers after the dying, South Africa](https://www.washington.edu/news/2000/09/07/new-evidence-indicates-huge-vegetation-loss-accompanied-mass-extinction/) and [China](https://www.nature.com/articles/s41598-019-53321-z); [the coal gap](https://www.osti.gov/biblio/420910); [an astrobiology primer](https://arxiv.org/abs/astro-ph/0610926) (oxygen); the show: [Tollan](https://www.stargate-sg1-solutions.com/wiki/Tollan_(P3X-7763)).
