# The lore: our encyclopedia of Stargate

The owner, 2027-01-01: "Keep a whole document precisssely for the stargate Lore, it'll be our reference"; "The lore must be the besst and deepest we can get from the show etc, a SSSsstargate encyclopedia"; then: "We'll have an in-game encyclopedia too, probably with discoverable entries as the player explores and interact with the world/lore, so keep that in mind".

**This is the reference**: whatever the game tells of the show is looked up here first. All of it is in our own words; no line of the show is copied. Where it is read: here; on a page of our site, `/lore`, which reads these very pages (`server/src/lore.ts`, `lore/page/`); then in the game, behind an "Encyclopedia" button ([how, and how it is found by playing](rust-plan/35-the-first-loop/08-the-encyclopedia.md)).

## The volumes

| | Volume | Holds |
|---|---|---|
| | [The timeline](LORE_TIMELINE.md) | From the gates' makers to 2011, each date with its episode |
| 1 | [The gates' makers](lore/01-ancients-and-ori.md) | Alterans, Ancients, ascension, the Ori and their faith |
| 2 | [The Goa'uld](lore/02-goauld.md) | What they are, how they rule, every lord |
| 3 | [Jaffa, Tok'ra, Unas](lore/03-jaffa-tokra-unas.md) | Those who carry them, those who fight them |
| | [Jaffa, Tok'ra, Unas](lore/03b-tokra-unas.md) | Its second part: the Tok'ra and the Unas |
| 4 | [Other peoples](lore/04-other-peoples.md) | Asgard, Nox, Furlings, Replicators, and those met once |
| 5 | [Earth](lore/05-earth.md) | The programme, SG-1, the base, friends and enemies at home |
| | [Earth](lore/05b-earth-people.md) | Its second part: the base's people, the powerful, the enemies at home |
| 6 | [Human worlds](lore/06-human-worlds.md) | The human peoples of our galaxy, the Lucian Alliance |
| 7 | [Pegasus](lore/07-pegasus.md) | Atlantis, the Wraith, the Asurans, the peoples there |
| 8 | [Destiny](lore/08-destiny.md) | The ship, its people, whom it met |
| 9 | [Devices](lore/09-devices.md) | By who made them |
| 10 | [Ships, weapons, matter](lore/10-ships-and-weapons.md) | What flies, what fires, what it is made of |
| 11 | [Words and customs](lore/11-words-and-customs.md) | Tongues, rites, faiths, tales that turned out true |
| 12 | [The gate](lore/12-the-gate.md) | Its rules and its dangers |
| 13 to 16 | Every episode, in a few sentences: [SG-1, 1 to 5](lore/13-episodes-sg1-1-5.md), [SG-1, 6 to 10](lore/14-episodes-sg1-6-10.md), [Atlantis](lore/15-episodes-atlantis.md), [Universe](lore/16-episodes-universe.md); the three films are SG-1's, in their place in its story | |
| 17 | [What is not sure](lore/17-what-is-not-sure.md) | Where the show contradicts itself and what we hold; what it never tells |

Beside them: [the worlds of the show](LORE_PLANETS.md), 236 of them; [who ruled which world, era by era](LORE_FACTIONS.md); [the show studied for what the game could take](SHOW_STUDY.md).

## Marks

`6.04` is SG-1, season 6, episode 4; `Atl 1.01` Atlantis; `Uni 2.12` Universe; `Film 1994`, `Ark`, `Continuum` SG-1's three films (the owner, 2027-01-01: "all films are tied to SG1"). In one bracket, a number with no name before it follows the one before: (Atl 1.01, 1.15) is twice Atlantis. Episodes are numbered as in the owner's own videos; some lists, GateWorld's wiki among them, turn two pairs round: here 2.15 is The Fifth Race, 2.16 A Matter of Time, 2.17 Holiday, 2.18 Serpent's Song.

## Which source wins

1. What is said or seen in an episode, the later one when two differ, unless [we hold otherwise](lore/17-what-is-not-sure.md).
2. GateWorld's encyclopedia, which cites its episodes.
3. Anything else (videos, fans, books, games) is no source: it may point to an episode, which is then read.

**Hard rule: Stargate Origins is NOT CANON** (the owner, 2027-01-01: "to be disregarded and considered NOT CANON (!hard rule!)"). Nothing of it is ever taken: no person, device, date, place or look, here or in the game. Where a source (GateWorld with them) tells something that comes from it, that is left out. The canon is SG-1, Atlantis, Universe and the three films.

## How an entry is written

One line, in one shape, for a program reads them too:

`- **Name** *(kind; also other name, other name)*: First sentence, which says what it is (1.01). Then one fact to a sentence, each with its episode (2.17).`

- **The name is its key**, once in all the volumes. It is never changed once the game or the page uses it; another spelling goes after "also".
- **The first sentence stands alone**: it is what somebody knows who has only heard of it.
- **Each sentence after is one fact that can be learnt by itself**, so that the game can give them one by one.
- A fact with no episode is not written, or goes in volume 17.

**In depth** (the owner, 2027-01-01: "entries seem to be a bit simple, can we get more in depth or is this all that we have?"): an entry many episodes speak of has more lines under it, one a subject, each set in by two spaces:

`  - *How they live*: One fact to a sentence, as above, with its episode (2.11). Another (4.17).`

- The line above stays what it was: the whole in a few sentences. Nothing of it is said again below.
- Two to seven subjects, each named in one to four plain words: what one would ask of it ("Its body", "How they rule", "Against Earth", "How it ended"), a person's life in the order it went.
- It tells how and why, not only that: what was said of it, what it cost, what changed by it. Each fact is read in the transcript of the episode it gives, not remembered.
- The model is [the Goa'uld](lore/02-goauld.md), the first entry there.

## What comes in by itself

The owner, 2027-01-01: "Make sure the encyclopedia isn't hard coded but modular, if a new entry gets in it's automatically added". Nothing of the lore is written in the code: what is written here is on the site's page, and in the game, with nothing else to touch.

| One adds | Where | And it is |
|---|---|---|
| An entry, or more told of one | A line in its volume | In the lists, the search, the links both ways, the episodes' squares, the net map, in its people's colour |
| A section | A heading in its volume | In the volume's list; its colour: its name in the table below |
| A volume | A page in `lore/`, its row in the table above | In the contents, with a book for its drawing until it has one of its own (`lore/page/icons.js`) |
| A world | A row in the lists of `lore-planets/`, or a new list of the same columns | In Worlds, or told on its own entry's page where it has one |
| An event, or a line of one more people | A row in [the timeline](LORE_TIMELINE.md) | Drawn in its place |
| A people | A row in the table below, with a colour unlike the others | On the net map, in a place of its own |

The site reads these pages as it starts, so they are on it at its next push. The game's copy (`lore/in-the-game.json`) is never written by hand: `scripts/mergeDocs.mjs` makes it again with each merge that changes the lore (by hand: `npx tsx scripts/loreInGame.mjs`).
Not by itself, for the reader, the page and the game each know the shows there are: a new series, or a new film's mark.

## Whose each entry is

Its colour on the net map and the timeline, in the order the peoples stand round the map. The first that answers: an entry named in the last column; its section; its volume; the people its own name tells ("Wraith stunner"). The Jaffa's orange-brown is the owner's choice; each other colour was set by a program as far from every other as thirteen can be (16 at least as they are seen, 9 by those who do not see red or green; 15 and 8 are what is asked), so none is changed by eye.

| People | Colour | Its own entry | All of these volumes and sections | And these entries, which stand elsewhere |
|---|---|---|---|---|
| Goa'uld | `#fed600` | Goa'uld | The Goa'uld; Devices: Of the Goa'uld; Ships, weapons, matter: Ships of the Goa'uld; Words and customs: Words of the Goa'uld and the Jaffa | Anubis, half ascended; Kull warriors; Staff weapon; Zat'nik'tel; Shock grenade; Pain stick; Tac; The bracelets; The Reetou's finder |
| Tok'ra | `#63ff92` | Tok'ra | Jaffa, Tok'ra, Unas: The Tok'ra | The detector of za'tarcs; The poison of the symbiotes |
| Human worlds | `#975da8` |  | Human worlds | Ginn; Varro; Kiva, Simeon and Dannic; Novus; Tenera and Futura; Memory stamp; Galaran memory device; The Sentinel; The Tollan's wall walker; The Ion cannon; Burrock; The Lucian Alliance aboard; The link of the dome; The mind machine of the Gamekeeper; The unmanned fighters of Euronda; The satellite of Rand; Cor-ai; The Averium; Trial of the Great Scales; Mind fire |
| Earth | `#09c900` | Earth | Earth; Pegasus: Its people; Destiny: Its people; Devices: Of Earth; Ships, weapons, matter: Ships of Earth | The expedition; Midway; Icarus Base; P90; The training chair; The gun against the Kull; The rail gun |
| Asgard | `#31caba` | Asgard | Other peoples: The great ones | Thor's Hammer; The Hall of Thor's Might; Asgard beam; Time dilation device; The Asgard core; Beliskner; The O'Neill; Daniel Jackson, Valhalla; Replicator disruptor |
| Replicators | `#ff2769` | Replicators | Other peoples: Machines; Pegasus: The Asurans | The gate beam of the Asurans |
| Other beings | `#ecadff` |  | Jaffa, Tok'ra, Unas: The Unas; Other peoples; Destiny: Whom it met; Devices: Of the others | Nox; Lya, Anteaus, Opher and Nafrayu; Furlings; Urgo; Harlan; Togar; Fenri; The weather device; Killing devices of Ma'chello; The body swapper; The mines of the Tobin; Ka; Ska nat; The word cha'ka; Keka; Nan; Aka; Ko; Ka nay; Onac; Kada; Comtrya |
| Pegasus | `#aef3ff` | Pegasus | Pegasus: Peoples | Teyla Emmagan; Ronon Dex; Acastus Kolya; Ronon's gun; The armband of Kiryk; The Ring Ceremony; Tea before dawn; Ten days alone; The journey to Laros; The Daimos |
| Wraith | `#a200ff` | Wraith | Pegasus: The Wraith | The culling; Michael Kenmore; Todd; The locket of Teyla; The machine of false foes |
| Ancients | `#009eff` | Ancients | The gates' makers; Destiny: The ship; Devices: Of the Ancients; Words and customs: Words of the Ancients | The city; Ring of the Ancestors; Puddle jumper; Aurora class; Drone; Merlin's weapon; Lantea |
| Ori | `#fc48e6` | The Ori | The gates' makers: The Ori | Hallowed are the Ori; Supergate; Hour of Bly |
| Jaffa | `#bc5b02` | Jaffa | Jaffa, Tok'ra, Unas: The Jaffa; Jaffa, Tok'ra, Unas: Jaffa one should know; Words and customs: Customs of the Jaffa | Krantu; Intar |
| No one people | `#638a7a` |  |  |  |

## How sure it is

- Every name was looked for, by a program, in every episode cited beside it, in the transcripts of all 354 episodes and the three films; what was not found was looked at by hand and mended.
- **Checked sentence by sentence against the episodes it cites** (the owner, 2027-01-01: "cross check and fact-check our encyclopedia's data and entries"): volumes 1 to 12 (2027-01-01; 1,760 facts, 389 mended) and 13 to 16 (355 lines of episodes, 11 mended, and all told at more length); the [timeline](LORE_TIMELINE.md) and the [powers](LORE_FACTIONS.md) (50 rows and 30 powers, 28 mended); the [worlds](LORE_PLANETS.md) (236, 94 notes mended, each with its episodes now; what only the picture can tell stays GateWorld's, and is said so); and [what is not sure](lore/17-what-is-not-sure.md) (20 lines, 7 mended, 19 added). That is all of it.
- Each page was read by one reader against the transcripts, and a part of it, the worst mistakes first, looked up again by a second. What is only seen, and said by nobody, no transcript can settle. A mistake still found is mended here, with its episode.
- The transcripts were written by fans, by ear: they spell one name several ways. We take the most used one.
