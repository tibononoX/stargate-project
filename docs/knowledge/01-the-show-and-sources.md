# Knowledge, part 01: the show, and sources outside

Part of [KNOWLEDGE](../KNOWLEDGE.md), the way in to all we gathered: find your row, open that one file, read only the part you need.

## The show

| What | Where |
|---|---|
| **The lore, our encyclopedia**: every people, person, device, ship, weapon, word, rule of the gate and episode, one line each with its episodes; where the show contradicts itself, what it never tells. The reference, looked at first | [LORE](../LORE.md), its volumes in [lore/](../lore/) |
| **Canon planets**: 236 worlds with a gate; counts, sources, glyph names, addresses that clash | [lore-planets/01](../lore-planets/01-in-short.md) |
| The Milky Way's 183, world by world (address, land, sky, air) | [lore-planets/02](../lore-planets/02-milky-way-183.md) |
| Pegasus, Ida, Destiny's galaxies; other canon addresses; what was left out; what the game uses | [lore-planets/03](../lore-planets/03-pegasus-47.md) |
| What the Rust game should say of each world (to paste in `ours.ts`); four worlds whose land is another in the show | [lore-planets/04](../lore-planets/04-for-the-rust-game.md) |
| [LORE_PLANETS](../LORE_PLANETS.md), as data | [lore.ts](../../packages/shared/src/lore.ts), [loreWorlds.ts](../../packages/shared/src/loreWorlds.ts) |
| **The lore's timeline**, from the gates' makers to 2011: each date with its episode, where sources disagree, how old a ruin is by who built it, what it gives our places | [LORE_TIMELINE](../LORE_TIMELINE.md) |
| **Who ruled what**: the powers, their worlds, seven eras (as data: [loreFactions.ts](../../packages/shared/src/loreFactions.ts)) | [LORE_FACTIONS](../LORE_FACTIONS.md) |
| **Naming the planets** in the show's way (P3X-421): what the show does, how many names there are, the owner's code, only what is known before going through (a proposal, not built): worlds with a gate alone | [PLANET_NAMES](../PLANET_NAMES.md) |
| **Naming the stars, the other planets and the moons**, as a catalogue made on Earth would; the galaxy's 24 sectors (built) | [STAR_NAMES](../STAR_NAMES.md) |
| **How an address gives a place**, drift, two gates at one address, where the Ancients put the gates: the show's and ours | [GATE_SYSTEM](../GATE_SYSTEM.md) (a draft) |
| [SCENARIOS](../SCENARIOS.md): **patterns of the side stories**, the strongest ideas, the soonest to make | [scenarios/01](../scenarios/01-the-patterns.md) |
| Every SG-1 episode with a scenario idea: seasons 1 to 3, 4 to 6, 7 to 10 | [scenarios/02](../scenarios/02-seasons-1-to-3.md), [03](../scenarios/03-seasons-4-to-6.md), [04](../scenarios/04-seasons-7-to-10.md) |
| [SHOW_STUDY](../SHOW_STUDY.md): **the show read whole, by subject**, each fact with its episode (the index says how far the reading is): the gate at work, in trouble; the worlds one by one; dangers, villages, ruins; ships, weapons, devices; peoples; how a mission goes; kinds of place; ordinary people; addresses found and lost; Pegasus's worlds; the city of Atlantis, the Wraith, Pegasus's peoples; Destiny, its worlds and its people | [show-study/01](../show-study/01-the-gate.md) to [14](../show-study/14-destiny-and-its-worlds.md) |
| **What the show has and our game has not**, by subject, how each stands with us, its plan, its size, ten to take first; what the owner already put off. For the owner to choose from | [MISSING_FEATURES](../MISSING_FEATURES.md) |
| [STORY_STUDY](../STORY_STUDY.md): **how such a story is written**: its engine, shape, openings, clues, wrong explanations, blame | [story-study/01](../story-study/01-the-engine-clues-and-blame.md) |
| The team, clocks, endings, what fails; **fifteen rules and a blank for our missions** | [story-study/02](../story-study/02-the-team-endings-and-the-game.md) |
| The 68 standalone episodes, a note on each | [story-study/03](../story-study/03-the-68-one-by-one.md) |
| Each of the 68 measured (scenes, share at the base, who talks most); **how to read the transcripts again** | [story-study/04](../story-study/04-the-side-stories-measured.md) |
| **Pictures of the show the owner and the sessions tagged** by subject (the DHD, a set, a light), to see how a thing looks: frames (their episode, time), pictures of elsewhere; found, kept and asked for with `scripts/showRef.mjs` ([workflow/10](../workflow/10-show-references.md)) | `F:\Stargate\shows-refs`, out of the repository (it is public): its README.md; made with the frame tiles, [rust/docs/systems/frame-tiles.md](../../rust/docs/systems/frame-tiles.md) |
| **How to look something up in the show**: our docs first, then the subtitles of every episode (a line, a name's spelling, the moment it is said, `scripts/showSubs.mjs`), a still at that moment, the transcripts | [SHOW_LOOKUP](../SHOW_LOOKUP.md) |
| **How its things look**: the gate's proportions and details; the DHD and the SGC's keyboard; the puddle jumper, its ramp, its inside, walking into it and flying it in Play in 3D, and Play in 3D's key bindings and controllers (jumper-plan/10-flying.md; what was done of it, jumper-plan/11-flown.md; flying it from planet to planet, jumper-plan/12-between-planets.md; its HUD made anew, the research on HUDs, the owner's pick and its second round, jumper-plan/14-hud.md) | [GATE_PLAN](../GATE_PLAN.md), [DHD_PLAN](../DHD_PLAN.md), [JUMPER_PLAN](../JUMPER_PLAN.md) |
| **The Tel'tak**, the Goa'uld cargo ship (2026-12-27): its references and what each gives, how its shape was measured from five pictures, how big it is, the phases to its inside and its flight; its cockpit, the light of its rooms, its seats, the panel by a Goa'uld ship's door | [TELTAK_PLAN](../TELTAK_PLAN.md), [teltak-plan/measured.md](../teltak-plan/measured.md), [teltak-plan/cockpit.md](../teltak-plan/cockpit.md) |
| **The Tel'tak's hull by the model's own lines** (2026-12-28): how our lines are laid over its pictures and moved until they match, how its shells, panels and wings lie in one another; what the owner's two recordings show of its wings and its sliding panels, and their times | [teltak-plan/hull.md](../teltak-plan/hull.md) |
| **The Tel'tak's HUD** (2026-12-27): what the show's looks like, ours as a mockup to try, how it answers to the jumper's | [TELTAK_PLAN.md](../TELTAK_PLAN.md#its-hud), [teltak-plan/hud.md](../teltak-plan/hud.md) |
| **The Tel'tak's sounds** (2026-12-28): its hum, its power up and down, its keys, hatch and fly by, measured in the owner's cut of the show | [teltak-plan/sounds.md](../teltak-plan/sounds.md) |
| The open event horizon, the kawoosh, the closing, the gate's light, as in the clips | [LOOK_RULES](../LOOK_RULES.md) (what holds now), [rebuild-plan/04](../rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md) (how it was made) |

## Sources outside

| Source | Good for | To know |
|---|---|---|
| [Stargate Wiki](https://stargate.fandom.com), its [SG-1 transcripts](https://stargate.fandom.com/wiki/Category:SG-1_episode_transcripts) | What is said in an episode; addresses by glyph | Copyrighted: our own words only, never a passage. The 68 side stories are read in full; the arc and Earth episodes too, season by season since 2027-01-01 ([SHOW_STUDY](../SHOW_STUDY.md) says how far) |
| [GateWorld's Omnipedia](https://www.gateworld.net/wiki/Category:Planets) | Planets, races, who held what | No addresses. It refuses the web-fetch agent: open it in the app's browser |
| [RD Anderson's glyphs](https://www.rdanderson.com/stargate/glyphs/index.htm), [the French wiki's addresses](https://stargate.fandom.com/fr/wiki/Adresse) | Addresses read off the screen | They disagree here and there: the flags in [lore-planets/01](../lore-planets/01-in-short.md) |
| The papers on planets | The science | [terrain/sources.md](../terrain/sources.md), with links |
| [Carnegie Mellon's motion capture](http://mocap.cs.cmu.edu) | Real walks, runs, jumps | Free for all uses; credited on /legal, with the Open Motion Project's |

**Kept out of this repository, which is public**: pictures and clips of the show (all of them in `F:\Stargate\shows-refs`, above), other people's models, the transcripts, the old database's dump, the hidden gates' addresses. The sessions started from the owner's main
one share a notes folder (its path is in their first instructions) with what was measured on the gate's, its signs' and the jumper's reference pictures (`gate-refs`, `gate-signs`, `jumper-refs`; the pictures are above since 2026-12-25), the
scripts and raw tables behind the canon planets (`lore-build`) and the biomes' counts (`biomes-plan`), and hand-over notes (`loading-time-findings.md`, `star-map.md`, `sound-ambience-handover.md`...).
