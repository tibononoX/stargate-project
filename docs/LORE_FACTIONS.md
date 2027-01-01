# The Milky Way's powers (lore data)

Who ruled what in the Milky Way, gathered on 2026-12-07 (the owner's request: "powerplay", parts of the galaxy belonging to
a faction). The data is in [`packages/shared/src/loreFactions.ts`](../packages/shared/src/loreFactions.ts); the galaxy explorer
(`/galaxyexplorer`) shows it. **Nothing of it is in the game yet.** Facts only, in our own words.
What came before, from the gates' makers on: [LORE_TIMELINE](LORE_TIMELINE.md). Who each of them is: [the lore](LORE.md).

**Source**: [GateWorld's Omnipedia](https://www.gateworld.net/wiki/Category:Races), read in the app's browser through the wiki's own
API (its 310 planet pages, the races' and the Goa'uld's).

## What is the show's, what is ours

- **The show's**: who the powers are, which worlds they held, who fell to whom and when; and where a dozen worlds are: Abydos
  the closest gate to Earth, the Icarus planet 21 light years away, P4X-650 640, M4C-862 42,000; P2C-257 within a small ship's reach
  of Earth (4.12), P6G-452 within a day of it for our fastest (9.16); P4M-399 on the galaxy's outskirts; P3C-249 400 from P5S-117; Volia
  within 300 of the Aschen's own world; Castiana, Sahal and Vagonbrei at equal distances, and with Camelot, where the knights set out,
  the four corners of a pyramid (10.10). Dakara deep in Ba'al's territory, Tartarus on the edge of the lords' space (7.11), Yu's
  interests far from Earth.
- **Ours**: how strong each power was in each era (0 to 10), where its space is (`web/src/lib/galaxy/atlas.ts` `HOMES`), how the eras are
  cut, and some dates of a world's change of hands that the pages leave vague.

**Checked against the episodes** on 2027-01-01: who held which world, and the sentences above. A world with \* is GateWorld's alone: no episode says its name or
who held it. Where this page and `loreFactions.ts` differ, the page is right.

## The eras

0 Ra's reign (before 1994), 1 the System Lords (1997 to 2001), 2 Anubis returns (2001 to 2004), 3 Ba'al and the Replicators
(2004 to 2005), 4 the Goa'uld fall (2005 to 2006), 5 the Ori crusade (2006 to 2008), 6 after the Ori (since 2008).

## The powers

| Power | Kind | Strength, era by era | Worlds it held at some time |
|---|---|---|---|
| Ra | Goa'uld | 10 0 0 0 0 0 0 | Abydos, Pangar before Shak'ran took it (6.10), P6Y-325\* |
| Apophis | Goa'uld | 5 8 0 0 0 0 0 | Apophis's training camp, Cartago (1.16), Chulak, Delmak after Sokar (5.01), Pangar after Shak'ran (6.10), P8X-873 (3.10), PX9-757\* |
| Heru'ur | Goa'uld | 5 6 0 0 0 0 0 | Juna until its people rose (4.21), Tagrea long ago (6.20) |
| Cronus | Goa'uld | 6 6 0 0 0 0 0 | Juna after Heru'ur (4.21) |
| Sokar | Goa'uld | 2 5 0 0 0 0 0 | Delmak, Medieval Christian planet |
| Yu | Goa'uld | 6 6 6 2 0 0 0 | Yu's homeworld |
| Ba'al | Goa'uld | 4 5 7 10 1 1 0 | Baal's outpost, Dakara, Erebus (7.04), P2M-903, P2X-887, P3S-114, P4S-237 until a century before (6.21), P5R-357 until its mines were empty (8.10), P5S-117, Praxyon in another course of time (Continuum) |
| Anubis | Goa'uld | 0 0 9 2 0 0 0 | Khonsu's planet, P2X-887, P3X-584, Tartarus |
| Nirrti | Goa'uld | 3 3 1 0 0 0 0 | Hanka, whose people she killed (1.15, 3.03), P3X-367 |
| Ares | Goa'uld | 2 1 1 1 0 0 0 | Arkhan's planet |
| Moloc | Goa'uld | 2 2 2 2 0 0 0 | none named |
| Morrigan | Goa'uld | 2 3 3 0 0 0 0 | none for sure: under the dome of P3X-289 they believe that the gate had served her worship (7.05) |
| Svarog | Goa'uld | 2 3 3 0 0 0 0 | none named; he tried to take Latona (5.20) |
| Olokun | Goa'uld | 2 3 3 0 0 0 0 | none named |
| Kali | Goa'uld | 2 3 3 0 0 0 0 | none named |
| Bastet | Goa'uld | 2 3 3 0 0 0 0 | an outpost at Zeldor (5.15) |
| Camulus | Goa'uld | 0 1 3 0 0 0 0 | one with no name (10.04) |
| Amaterasu | Goa'uld | 0 0 1 3 0 0 0 | PX7-455 (9.13) |
| Lesser Goa'uld | Goa'uld | 2 2 2 1 0 0 0 | Argos, Galar, Hathor's planet, Jamala's planet, Martin's homeworld, P2C-257, P2X-338, P3R-636, P3S-452, P3X-421\*, P4A-771, P4X-347, P8X-412, P9C-882 |
| Replicators | Machine | 0 0 0 8 0 0 0 | none named |
| Free Jaffa | Jaffa | 0 0 1 2 9 5 8 | Arkad's planet, Cal Mah, Chulak, Dakara, Dar Eshkalon, Hak'tyl (III), Kallana, P3C-249, P4S-161, P8T-365, Sartorus |
| Hak'tyl | Jaffa | 0 1 1 1 0 0 0 | Hak'tyl (I), Hak'tyl (II), Hak'tyl (III) |
| Sodan | Jaffa | 1 1 1 1 1 0 0 | P9G-844 |
| Lucian Alliance | Human | 0 0 0 1 6 5 7 | P6G-452 |
| Ori | Alien | 0 0 0 0 2 10 0 | Won or taken: Chulak attacked first (10.01), Counterstrike planet, Hebridan, Langara, Osric's planet, P2R-866, P2X-885, P8T-365, P8X-412. Their Priors came to P3X-421, P8T-474 and P9J-333, and what those chose is not told. Their great gate stood by P3Y-229 |
| Asgard protection | Alien | 2 2 2 2 2 2 0 | Cimmeria, Galar, K'Tau, PX3-595 |
| Tok'ra | Alien | 1 2 1 1 1 1 2 | Revanna, Tok'ra homeworld, Vorash |
| Aschen Confederation | Human | 3 3 0 0 0 0 0 | P4C-970, Volia |
| Tollan | Human | 1 2 0 0 0 0 0 | Tollan (planet), Tollana |
| Nox | Alien | 1 1 1 1 1 1 1 | Nox homeworld |
| Hebridan | Human | 1 1 1 1 1 0 1 | Hebridan |
| Tau'ri | Human | 0 1 2 2 2 2 3 | Earth, Alpha Site, P4X-650 |
