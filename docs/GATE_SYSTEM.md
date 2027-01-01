# How the gates find each other, and where they are (a draft)

**Draft** (the owner, 2026-12-07: "write it up yes but we'll think about it more together"). **In the game: section 1 alone, for the
galaxy map** (the owner's request, the same day): the systems of one's address book, each where its address says (section 3). **The owner likes
the net of section 2** ("that looks amazing, note it", the same day): hubs, roads and branches along the arms, some gates alone,
some moved. The rest is still open.
What a galaxy map and the hidden worlds' clues (docs/BACKLOG.md) could build on. Each part says whether it is the show's,
ours, or still open. The figures come from trials outside the game, with addresses drawn at random: the real gates are each
server's own (`hidden_gates`), and neither they nor a rule that gives them ever goes in this repository, which is public.

**To try it all: the galaxy explorer** (the owner's request, 2026-12-07), at `/galaxyexplorer`, for admins, on the hub:
its own chunk, no game session (`web/src/galaxy/`, test/galaxy.test.ts). A galaxy from a seed and sliders, seen from anywhere; an
address dialled glyph by glyph, the gates on its sheets lit as they come; any gate clicked for its address and what is next to it; hops,
stellar drift, twins. Its link holds its settings; "Copy as notes" gives them with the figures.

## 1. From six glyphs to a place

The film: six constellations, three lines between them, the destination where they cross, the seventh glyph the start.
Taken literally it fails: the stars of the constellations are our neighbours (half the gates would be within 74 light years
of Earth, the farthest some 1,300 away), three lines in space almost never cross, and 48 orders of the same glyphs give one place.

Ours, keeping the film's drawing:

1. **A glyph is a direction.** Each constellation marks a quasar billions of light years behind it: the same direction from every
   planet, steady over millions of years (astronomers' own fixed frame of the sky is made of quasars). They are Earth's
   constellations because the Ancients surveyed the galaxy from Earth.
2. **Two glyphs are a sheet.** The places where two quasars' signals arrive with a given delay between them form a flat sheet
   across space: `(u_a - u_b) . s = delay`.
3. **Three sheets meet at one point.** Where two of them meet is a line through space, up and down as well as across: three sheets
   make three lines, which cross at the destination: the film's drawing, in three dimensions (the explorer's, from the side).
4. **Each pair of chevrons has its own delay for each two glyphs, in order** (4,218 of them), so the order of the glyphs counts.
   (First one delay a glyph and chevron, 228: too few to put more than a dozen worlds in their place.)
5. **Subspace measures mass, not distance.** Equal steps hold equal shares of the galaxy's stars: no address is wasted on the
   void, and the sheets ripple where they cross the arms.
6. **The seventh glyph is "here".** It ties the near end to the gate that dials; it doesn't move the destination.

**Tried**: every world whose place is known sets its own three delays, the Ancients' calibration (`web/src/lib/galaxy/atlas.ts`): Earth's
address lands on Earth, Abydos's 300 light years away (a distance we chose), the dozen worlds the show places where it says, and
those a power held in its space, **each with the address the game already gives it**. Two worlds with a pair of glyphs in common
share a sheet: only Tartarus has to settle for somewhere near.

### Worlds high over the plane (the owner's question, 2026-12-07; he likes them there)

An address gives a height as it gives the rest: three sheets meet at a point in space, not on a map. How many worlds are up there
follows the stars: 86 % in the thin disc, 12.5 % in the older, thicker one round it, 1.5 % in the halo. An address up there still
covers a hundred stars, so a wider area. The roads never go there: short hops can't climb out of the disc. What is there is a later
gate alone, round an old star: good for who wants to be left alone (the Sodan's world is put there).

### An address is a postcode

1,987,690,320 addresses for some 200 billion stars: about 100 stars each, an area some 20 light years wide (10 to 50). The
gate that is there answers.

- **Stellar drift** (the show's): in 10,000 years about half the worlds leave their area, 84 % in 30,000; Abydos, which
  turns round the galaxy with us, has a 3 % chance of it in 10,000. A DHD keeps the delays up to date.
- **A way that passes through a sun** (5.05): a DHD refuses the address; a base's own computer forces it, and the sun is harmed. Without a DHD a gate reaches some 300 light years (5.10).
- **Read in the show's first season** ([SHOW_STUDY](SHOW_STUDY.md)): only Earth and Abydos, the nearest pair, worked without correction (1.01), and a world beside Abydos (1.11); the rest have moved over 50,000 years. It blames
  the universe's growth, which is too weak within a galaxy: ours is the stars' own turning. An address holds for a **place**: a gate on a ship answers while the ship is at that world, and no more once it has left (1.22). The seventh
  symbol is the one sign that differs from gate to gate (1.18, 1.20), as in section 1, point 6.
- **Two gates in one area** (the owner's remark, 2026-12-07): they share an address, so they conflict, and only one can work at a
  time. The show agrees: on Earth, while the Russians' gate was joined to its DHD the SGC's could do nothing: the one with a DHD rules (4.07), and a
  wormhole hit by too much energy came out of the Antarctic gate, the next closest ("Solitudes"). There, dialling Earth from Earth's
  other gate gives a busy signal: the chevrons light, the ground shakes, the seventh does not hold, and the first gate trembles too (1.18).
  Of a Milky Way gate and a Pegasus one, the Pegasus one takes the calls: one brought near in a ship shuts a whole world in (Atlantis 5.20).

## 2. Where the Ancients put them

**What the shows say** (pages read on 2026-12-07; GateWorld's wiki could not be opened, so more may exist):
- Universe: unmanned seed ships went ahead of Destiny, galaxy after galaxy, made gates and set them down on worlds people
  could live on. Those early gates have a limited range: one hops from gate to gate.
- The Goa'uld did not build them: a working gate stands on a world that their own map, near Abydos, leaves out (1.11).
- No page read gives any other criterion, nor one for the Milky Way, nor why some of Pegasus's gates are in orbit.
- Gates do get moved: the Giza gate by the Americans, then aboard Thor's ship, then by the Russians; more than a dozen
  stolen by Ba'al for a network of his own ("Off the Grid").

**Ours, from that**:
1. **The first gates were short-ranged, so they had to be near each other.** Survey ships went from a base to the next
   good world, and the next: roads of gates between hubs, branches off them, and nothing between.
2. **Good worlds**: people can live there; along the arms, where the stars are; few near the galactic centre (radiation) and
   at the rim (little to make planets of).
3. **Later gates reach anywhere**: some stand alone, far from any road, for what is there (a laboratory, a refuge, a
   strange star, a resource).
4. **Then others moved some**: the Goa'uld and the rest took gates to their own domains. Tight crowds that don't follow the
   roads, and gaps where the gates were.

**Fewer since 2027-01-01** (the owner): 10,000 to 15,000, in the Rust game's [plan 34](rust-plan/34-gates-to-find.md).

**Tried**: 21,376 gates, 82 % on hubs, roads and branches (210 hubs), 12 % alone, 6 % moved into 11 domains. A net along the
spiral arms, with voids; the next gate is 200 light years away (median). Today's are even, as their addresses are drawn at
random.

**The short-ranged first gates hold up** (ten galaxies of the explorer's): with a reach of 800 light years Earth gets to some 75 %
of the net, hop by hop (nine galaxies of ten), with 1,000 to more than 90 % in all of them. Were the gates even, 800 would get it
nowhere, and it would take 1,200 to 2,000.

**Place first, address after**: a place's address is found by searching for the three sheets that meet nearest to it: 37 light years
off (median), and the gate is then put where its address says. 22 ms each: 8 minutes for all of them, so made
faster, or done once in the background, never at a start of the small server.

## 3. What it could give the game

- **A galaxy map**, showing only the gates the player has found: a precise place gives its address away. **Made** (2026-12-07;
  `web/src/features/GalaxyMap.tsx`, `lib/galaxyMap.ts`, `glGalaxy.ts`, `galaxy/places.ts`): the address book's systems and no others; pick one,
  set it as the destination, zoom into its star system. Should the calibration change, the systems move on it; their addresses don't.
- **The wormhole's way** (the owner's request, 2026-12-12: the tunnel one travels through "to fit this path"). **Made**, in Play in 3D
  (docs/WORMHOLE_PLAN.md): it follows one of the address's three lines in to the place dialled. None of the three starts at the gate one
  leaves, so it takes the one that runs the closest to the way there and joins it on the way (`wormholeWay`); the explorer draws it in white.
- **Clues by roads**: a world's ruins name the next gate on its road; hubs know many, lone gates none.
- **Clues by sheets**: a signal, a star chart or a tablet gives one sheet, so two glyphs; three sheets, the whole address.
- **Twin gates** (the owner's idea): two gates with one address, one of them asleep. A net has some ten pairs by chance (7 to 14
  in the ten tried; none where the gates are even), and more can be placed on purpose, where a moved gate was brought beside
  an old one. Open: which one answers, what wakes the other (the first one buried or busy, a surge), whether a traveller comes
  out of the wrong one now and then.

- **Powerplay** (the owner's idea, 2026-12-07): parts of the galaxy belong to powers, era by era (docs/LORE_FACTIONS.md; the explorer's
  "Who holds what"). Open: whether the game has an era, and what being in a power's space changes there (who built the ruins, who
  guards the gate, whose symbols the clues are in), or whether players can shift the borders.

## 4. To settle together

1. The powers' homes and strengths (docs/LORE_FACTIONS.md) are our reading: to go over together.
2. The shares: how many gates on the roads, alone, moved; how many hubs; how strong the arms.
3. The canon worlds and the players' planets keep their addresses, so they land wherever those say, off the roads mostly. Fine
   as lone worlds, or bring the roads to them (the explorer's "Canon hubs")?
4. The hidden gates drawn again as a net: simple before the cutover. After it, the worlds already found keep their address.
5. Whether the two rules of clues (roads, sheets) are both kept.
6. The twins: in the game or not, and their rule.
7. Where the delays are kept: in the code, anyone could place any address; that alone doesn't say where there is a gate, but
   with a rule for the roads it would narrow it down. The roads' seed then stays in the server's database.
