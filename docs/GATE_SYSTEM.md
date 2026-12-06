# How the gates find each other, and where they are (a draft)

**Draft, nothing in the game** (the owner, 2026-12-07: "write it up yes but we'll think about it more together"). **The owner likes
the net of section 2** ("that looks amazing, note it", the same day): hubs, roads and branches along the arms, some gates alone,
some moved. The rest is still open.
What a galaxy map and the hidden worlds' clues (docs/BACKLOG.md) could build on. Each part says whether it is the show's,
ours, or still open. The figures come from trials outside the game, with addresses drawn at random: the real gates are each
server's own (`hidden_gates`), and neither they nor a rule that gives them ever goes in this repository, which is public.

**To try it all: the galaxy explorer** (the owner's request, 2026-12-07), at `/galaxyexplorer`, to share with friends: linked from
nowhere, its own chunk, no game session (`web/src/galaxy/`, test/galaxy.test.ts). A galaxy from a seed and sliders, seen from anywhere; an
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
3. **Three sheets meet at one point.** Seen from above, at the destination's height, three lines that cross: the film's drawing.
4. **Each chevron has its own delays** (6 x 38 of them), so the order of the glyphs counts: the first two swapped move the
   destination by 7,000 light years (median).
5. **Subspace measures mass, not distance.** Equal steps hold equal shares of the galaxy's stars: no address is wasted on the
   void, and the sheets ripple where they cross the arms.
6. **The seventh glyph is "here".** It ties the near end to the gate that dials; it doesn't move the destination.

**Tried**: Earth's address lands on Earth, Abydos's 300 light years away (a distance we chose), its closest gate. 12 of the 228
delays were solved for that: the Ancients' calibration.

### An address is a postcode

1,987,690,320 addresses for some 200 billion stars: about 100 stars each, an area some 20 light years wide (10 to 50). The
gate that is there answers.

- **Stellar drift** (the show's): in 10,000 years about half the worlds leave their area, 84 % in 30,000; Abydos, which
  turns round the galaxy with us, has a 3 % chance of it in 10,000. A DHD keeps the delays up to date.
- **Two gates in one area** (the owner's remark, 2026-12-07): they share an address, so they conflict, and only one can work at a
  time. The show agrees: on Earth, while the Russians' gate was open the SGC's could do nothing ("Watergate"), and a
  wormhole hit by too much energy came out of the Antarctic gate, the next closest ("Solitudes").

## 2. Where the Ancients put them

**What the shows say** (pages read on 2026-12-07; GateWorld's wiki could not be opened, so more may exist):
- Universe: unmanned seed ships went ahead of Destiny, galaxy after galaxy, made gates and set them down on worlds people
  could live on. Those early gates have a limited range: one hops from gate to gate.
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

- **A galaxy map**, showing only the gates the player has found: a precise place gives its address away.
- **Clues by roads**: a world's ruins name the next gate on its road; hubs know many, lone gates none.
- **Clues by sheets**: a signal, a star chart or a tablet gives one sheet, so two glyphs; three sheets, the whole address.
- **Twin gates** (the owner's idea): two gates with one address, one of them asleep. A net has some ten pairs by chance (7 to 14
  in the ten tried; none where the gates are even), and more can be placed on purpose, where a moved gate was brought beside
  an old one. Open: which one answers, what wakes the other (the first one buried or busy, a surge), whether a traveller comes
  out of the wrong one now and then.

## 4. To settle together

1. Canon's other worlds: only Earth and Abydos were put in their place, the rest land where the delays say, which other delays
   would change. Are there any whose place the show gives?
2. The shares: how many gates on the roads, alone, moved; how many hubs; how strong the arms.
3. The canon worlds and the players' planets keep their addresses, so they land wherever those say, off the roads mostly. Fine
   as lone worlds, or bring the roads to them (the explorer's "Canon hubs")?
4. The hidden gates drawn again as a net: simple before the cutover. After it, the worlds already found keep their address.
5. Whether the two rules of clues (roads, sheets) are both kept.
6. The twins: in the game or not, and their rule.
7. Where the delays are kept: in the code, anyone could place any address; that alone doesn't say where there is a gate, but
   with a rule for the roads it would narrow it down. The roads' seed then stays in the server's database.
