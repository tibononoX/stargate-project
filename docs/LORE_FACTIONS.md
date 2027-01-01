# The Milky Way's powers (lore data)

Who ruled what in the Milky Way, gathered on 2026-12-07 (the owner's request: "powerplay", parts of the galaxy belonging to
a faction). The data is in [`packages/shared/src/loreFactions.ts`](../packages/shared/src/loreFactions.ts); the galaxy explorer
(`/galaxyexplorer`) shows it. **Nothing of it is in the game yet.** Facts only, in our own words.
What came before, from the gates' makers on: [LORE_TIMELINE](LORE_TIMELINE.md). Who each of them is: [the lore](LORE.md).

**Source**: [GateWorld's Omnipedia](https://www.gateworld.net/wiki/Category:Races), read in the app's browser through the wiki's own
API (its 310 planet pages, the races' and the Goa'uld's).

## What is the show's, what is ours

- **The show's**: who the powers are, which worlds they held, who fell to whom and when; and where a dozen worlds are: Abydos
  the closest gate to Earth, the Icarus planet 21 light years away, P4X-650 640, M4C-862 42,000; P2C-257, Praxeon and P6G-452
  near Earth; P3X-474 and P4M-399 on the galaxy's outskirts; P3C-249 400 from P5S-117; Volia near the Aschen; Castiana, Sahal,
  Vagonbrei and Osric's planet "a perfect tetrahedron". Dakara deep in Ba'al's territory, Yu's interests far from Earth.
- **Ours**: how strong each power was in each era (0 to 10), where its space is (`web/src/lib/galaxy/atlas.ts` `HOMES`), how the eras are
  cut, and some dates of a world's change of hands that the pages leave vague.

## The eras

0 Ra's reign (before 1994), 1 the System Lords (1997 to 2001), 2 Anubis returns (2001 to 2004), 3 Ba'al and the Replicators
(2004 to 2005), 4 the Goa'uld fall (2005 to 2006), 5 the Ori crusade (2006 to 2008), 6 after the Ori (since 2008).

## The powers

| Power | Kind | Strength, era by era | Worlds it held at some time |
|---|---|---|---|
| Ra | Goa'uld | 10 0 0 0 0 0 0 | Abydos, P6Y-325, Pangar |
| Apophis | Goa'uld | 5 8 0 0 0 0 0 | Apophis's training camp, Cartego, Chulak, P8X-873, PX9-757 |
| Heru'ur | Goa'uld | 5 6 0 0 0 0 0 | Juna, Tagrea |
| Cronus | Goa'uld | 6 6 0 0 0 0 0 | Kallana |
| Sokar | Goa'uld | 2 5 0 0 0 0 0 | Delmak, Medieval Christian planet |
| Yu | Goa'uld | 6 6 6 2 0 0 0 | Yu's homeworld |
| Ba'al | Goa'uld | 4 5 7 10 1 1 0 | Baal's outpost, Dakara, P2M-903, P2X-887, P3S-114, P4S-237, P5R-357, P5S-117, Praxeon |
| Anubis | Goa'uld | 0 0 9 2 0 0 0 | Khonsu's planet, P2X-887, P3X-584, Tartarus |
| Nirrti | Goa'uld | 3 3 1 0 0 0 0 | Hanka, P3X-367 |
| Ares | Goa'uld | 2 1 1 1 0 0 0 | Arkhan's planet |
| Moloc | Goa'uld | 2 2 2 2 0 0 0 | none named |
| Morrigan | Goa'uld | 2 3 3 0 0 0 0 | P3X-289 |
| Svarog | Goa'uld | 2 3 3 0 0 0 0 | none named |
| Olokun | Goa'uld | 2 3 3 0 0 0 0 | none named |
| Kali | Goa'uld | 2 3 3 0 0 0 0 | none named |
| Bastet | Goa'uld | 2 3 3 0 0 0 0 | none named |
| Camulus | Goa'uld | 0 1 3 0 0 0 0 | none named |
| Amaterasu | Goa'uld | 0 0 1 3 0 0 0 | none named |
| Lesser Goa'uld | Goa'uld | 2 2 2 1 0 0 0 | Argos, Erebus, Galar, Hathor's planet, Jamala's planet, Martin's homeworld, P2C-257, P2X-338, P3R-636, P3S-452, P3X-421, P4A-771, P4X-347, P8X-412, P9C-882 |
| Replicators | Machine | 0 0 0 8 0 0 0 | none named |
| Free Jaffa | Jaffa | 0 0 1 2 9 5 8 | Arkad's planet, Cal Mah, Chulak, Dakara, Dar Eshkalon, Hak'tyl (III), Kallana, P3C-249, P4S-161, P8T-365, Sartorus |
| Hak'tyl | Jaffa | 0 1 1 1 0 0 0 | Hak'tyl (I), Hak'tyl (II), Hak'tyl (III) |
| Sodan | Jaffa | 1 1 1 1 1 0 0 | P9G-844 |
| Lucian Alliance | Human | 0 0 0 1 6 5 7 | P6G-452 |
| Ori | Alien | 0 0 0 0 2 10 0 | Chulak, Counterstrike planet, Hebridan, Langara, Osric's planet, P2R-866, P2X-885, P3X-421, P3Y-229, P8T-365, P8T-474, P8X-412, P9J-333 |
| Asgard protection | Alien | 2 2 2 2 2 2 0 | Cimmeria, Galar, K'Tau, PX3-595 |
| Tok'ra | Alien | 1 2 1 1 1 1 2 | Revanna, Tok'ra homeworld, Vorash |
| Aschen Confederation | Human | 3 3 0 0 0 0 0 | P4C-970, Volia |
| Tollan | Human | 1 2 0 0 0 0 0 | Tollan (planet), Tollana |
| Nox | Alien | 1 1 1 1 1 1 1 | Nox homeworld |
| Hebridan | Human | 1 1 1 1 1 0 1 | Hebridan |
| Tau'ri | Human | 0 1 2 2 2 2 3 | Earth, Alpha Site, P4X-650 |
