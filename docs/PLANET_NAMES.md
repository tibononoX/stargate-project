# Naming the planets: P3X-421

**Solely for planets with a gate on them** (the owner, 2026-12-26). Stars, other planets and moons: [STAR_NAMES](STAR_NAMES.md), built. The regions of "So", 2, are built
with them (`rust/rules/src/galaxy/region.rs`), the letters and the codes are not.

A proposal, **not built** (the owner, 2026-12-17: "Make a document to keep this for later"; redone 2026-12-21). How worlds nobody has named ("World 3000") would get a
name in the show's way, for Play in 3D first. Names are hard to change once players know them: settle "To decide" before building.

## The rule

**A name holds only what the dialling computer knows before anyone goes through** (the owner, 2026-12-21: "we're not supposed to know what's behind the gate until we
actually go there, so their names can't include biome types or livable etc"). That is the address and the place in the galaxy it leads to: a name says *where* a world is,
never *what* it is. Its landscape, air, heat, life, ruins, whether it is a moon, whether its gate still stands: none of it is in the name. It goes in the world's record once
someone has been there.

## What the show does

No system was ever given. In "The Broca Divide" Carter says only that P3X-797 comes from a binary code the computer uses for extrapolation
([question and answers](https://scifi.stackexchange.com/questions/95617), read through Stack Exchange's API): the names were given before anyone went, from the addresses
alone. P is probably for planet; M4C-862 is a moon; BP6-3Q1 and KS7-535 are odd ones; Pegasus worlds start with M. Of the 117 P names in our
`packages/shared/src/lore.ts`, 101 are P, a digit from 2 to 9, a letter and three digits: X is the letter of 45 of them, 3 the digit of 40. Longer ones exist too: P3X-8596,
PAS-A81, PT1-AA1.

## The code

**P 4 X - 639**:

| Part | Means |
|---|---|
| P | A world with a gate. **Every world is P** (the owner, 2026-12-21): no M for moons, which would tell what is there |
| 4 | How far from Earth, 1 to 9, by equal shares of the gates (below) |
| X | Which region of the galaxy: 24 regions (below), letters A to Z without I and O (like 1 and 0) |
| 639 | Drawn from the world's seed (its address); taken, the next free one |

Distance and region both come from the address: the place a gate leads to is what its six symbols name.

## The numbers

- The galaxy has 15,000 to 25,000 gates (the owner). Possible addresses: 38 x 37 x 36 x 35 x 34 x 33 = 1,987,690,320.
- 9 distances x 24 regions x 1,000 numbers = **216,000 names**: 25,000 gates take 12 % of them.
- 216 cells of some 115 gates each at 25,000 gates, out of 1,000 numbers each, if the regions are as even as the distances. Measured on 20,000 of our generated worlds, each
  placed by its address (`lib/galaxy/system.ts`): 709 to 77,443 light-years from Earth, half within 29,825. Nine equal widths of some 8,900 ly would hold 2.5, 9.2, 25.2,
  31.1, 15.9, 8.8, 5.0, 1.6 and 0.7 % of them, hence the equal shares.

## So

1. **The digit by equal shares of the gates**, not equal widths, some 2,780 each at 25,000 gates. They end at about 17,400, 22,400, 25,600, 28,700, 31,100, 35,000, 40,500 and
   49,000 ly from Earth; 9 beyond.
2. **The letter by region, mapped from the galaxy's middle, not from Earth** (the owner, 2026-12-21, after the way Elite Dangerous cuts its galaxy; its map, names and
   borders are not copied). Rings around the centre, each cut into pieces: one region at the centre, then rings of more and more pieces outward (as 1, 5, 8 and 10),
   their borders turning with the four spiral arms (`armAngle`, `lib/galaxy/system.ts`) so a region follows an arm or the gap between two. Borders go along a grid of
   squares (some 1,000 ly), so they step as on a star chart, and a region runs through the whole thickness of the disc. The sizes are set so each holds a near-equal share
   of the gates: small near the crowded centre, wide at the thin rim. Measure the shares on our generated worlds before building; none may pass 1,000 per distance at
   25,000 gates.
3. **Each region has a name of its own**, shown on the galaxy map and in the address book ("P4X-639, in <region>"). Ours, made for this galaxy.
4. **The seed picks the number; taken, the next free one.** Drawn alone, two worlds of one cell would likely share a number after some 37 of them. So the server gives a
   name once, when a world's address is first known, and keeps it.
5. **Should a cell fill up**, four digits, as P3X-8596.
6. **The show's worlds keep their own names**, reserved, though they do not follow the code (P3X-797 has a side always dark). The story could be that they were named before it.
7. **Going there is what tells the rest.** The first player through may give a world a common name ("Abydos"), shown beside its code; until then it is only P4X-639.
8. **The address book sorts by what is known**: distance and region for every world, landscape and the rest only for worlds someone has been to.

## The show's worlds against it

Measured 2026-12-21 on the 63 Milky Way worlds of `lore.ts` with a whole address, each placed where our galaxy puts it (`lib/galaxy/places.ts`):

- **17 have a P code; the digit matches their distance band once.** Their letters fit no region: the 9 X worlds lie all round the centre (from -180 to 115 degrees),
  the 5 P3X ones in bands 3, 5, 7, 7 and 9. The show's names were never a code, and ours cannot be made to fit them.
- So they stay **exceptions, kept as they are** (6. above): reserved, so a world drawn later skips their codes, and the story that they were named before the chart.
- 19 of the 63 are in band 1, near Earth, against 11 % of all gates: the show mostly went close to home.
- The show's names are mostly X (45 of 101) and 3 (40 of 101); with 24 even regions a generated X is 1 world in 24. Generated names will look less like the show's
  than its own do.

## To decide

- Whether the galaxy map draws the regions' borders, as Elite's does.
- Pegasus: a set of its own, M in front as in the show, if it ever has gates.
- Whether a name changes if a world's place changes during development (worlds may move until the owner says otherwise; a given name should not).
- Whether a common name a player gives needs a check (length, words), and whether a planet a player makes is offered its code.
