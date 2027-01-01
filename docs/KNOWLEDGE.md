# Knowledge: where everything we gathered is

The way in to all our information: the science, the show, how others do it, what we built and decided, what is planned. Asked for by the owner on
2026-12-12. It holds no facts of its own, only where each is: **find your row, open that one file, read only the part you need.**

1. **Look here before researching anything.** Much is already read, sourced and turned into rules.
2. **Not here? Search the docs** for the word (`docs/`, then `docs/terrain/sources.md` for a paper), then research it.
3. **Keep what you find**, in the same change: where it goes is in [Adding to it](#adding-to-it).
4. **Read by sections.** `grep -n '^#' <page>` lists them; then those lines alone. A page over some 45 KB does not open in one go; the phases' record, the sources, the bugs and the layout are to be searched for a word, never read whole.

When two disagree: the owner's rules (CLAUDE.md, [LOOK_RULES](LOOK_RULES.md)) first, then what the code does, then the doc changed last. A plan says what was meant; its "Done" says what was made.

| You need | Section |
|---|---|
| **Anything about the show, and no row names it**: where to look, in which order; every episode's lines searched, with the moment each is said; a still taken there | [SHOW_LOOKUP](SHOW_LOOKUP.md) |
| A world of the show, an address, a power, how its stories work, ideas for missions | [The show](knowledge/01-the-show-and-sources.md#the-show) |
| Why land, air, seas, climate, plants or stars are as they are, with figures | [The science](knowledge/02-the-science-and-others.md#the-science) |
| How other games and papers do it: terrain, rendering, sound, motion | [How others do it](knowledge/02-the-science-and-others.md#how-others-do-it) |
| How anything drawn must look | [LOOK_RULES](LOOK_RULES.md), the owner's rules |
| **How an interface must look**: the gate room's computer, its colours, letters, parts, the gate drawn, the red alert, a page as example | [UI_STYLE](UI_STYLE.md), [its example](ui-style/terminal.html) |
| How a part of our game works, and why it is so | [Our game, part by part](knowledge/03-our-game.md) |
| What is to do, what waits, what the owner decided | [Plans and decisions](knowledge/04-plans-code-history.md#plans-and-decisions) |
| Where a file is, how to measure, the old app, the data | [Code, measures, history](knowledge/04-plans-code-history.md#code-measures-history) |
| A page to read again, or one that can't be | [Sources outside](knowledge/01-the-show-and-sources.md#sources-outside) |

| Part | What it holds | Lines |
|---|---|---|
| [01](knowledge/01-the-show-and-sources.md) | The show: its worlds, addresses, powers, stories, the owner's tagged pictures; the pages outside read again or not; what is kept out of this repository | 37 |
| [02](knowledge/02-the-science-and-others.md) | The science of land, air, seas, climate, plants, stars, sound, weather, motion; how other games and papers do it | 84 |
| [03](knowledge/03-our-game.md) | How each part of our game works and why: the web game, Play in 3D, the Rust game and its tools | 50 |
| [04](knowledge/04-plans-code-history.md) | Bugs, the backlog, the plans and the owner's decisions by subject; where a file is, how to measure, the old app, the data | 50 |

## Adding to it

A new doc or part gets its row in the part of this page that fits it (the table above), in the same change, and one renamed or removed has its row mended. One row a subject, saying what one would look for, not how the doc is built, nor how far its plan is (its own page says so). Keep this index and each part under 200 lines; a part that grows past it is cut again, its rows moved whole.

| You found | It goes in |
|---|---|
| Science of land, climate or biomes | the right file of [terrain/](TERRAIN_RULES.md), as a rule with its figures; its source in [sources.md](terrain/sources.md) under the next `[S…]` |
| A plant, or a figure about one | the right file of [flora/](FLORA.md); its source in [flora/21](flora/21-sources.md) under the next `[F…]` |
| Science of sky, sound, weather, motion | the plan of that part, its source named beside it |
| A technique seen in a game or a paper | [RENDER_TRICKS](RENDER_TRICKS.md), or the plan it serves |
| A fact of the show | the lore docs and their data, saying what is the show's and what is ours |
| Something new a player meets in the Rust game, or taken away | [IN_THE_GAME](IN_THE_GAME.md), a line a feature, in the same commit |
| A bug seen, or mended | [BUGS](BUGS.md), one line, its box; its cause in the backlog |
| Work to do later | [BACKLOG](BACKLOG.md), in its part |
| What the owner chose | the plan it concerns, dated; a rule on how things look, [LOOK_RULES](LOOK_RULES.md); a rule every session needs, CLAUDE.md |
| A subject with no place | a new doc, and its row in the part that fits it |

**How a long doc is cut** (the owner's rule, 2026-12-10, to spare context). A doc over some 200 lines becomes a short index, `docs/NAME.md` (its title, a short opening, a table of its
parts: what each holds and its length), and parts, `docs/name/NN-part.md`, some 100 to 200 lines each, so that one reads the index and then only the part one needs. A shorter doc stays
one file: cutting it costs more than it saves. Change a part in place, and its row if what it holds changed; a new section or new research is a new part and a new row. Section
numbers are kept when a doc is cut: the code cites them. In markdown, never HTML (tried: 10 to 45 % more to read). The journal's days are never cut, however long (the owner,
2026-12-13).
