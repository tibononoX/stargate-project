# Naming the planets: P3X-421

A proposal, **not built** (the owner, 2026-12-17: "Make a document to keep this for later"). How worlds nobody has named ("World 3000") would get a name in the
show's way, for Play in 3D first. Names are hard to change once players know them: settle "To decide" before building.

## What the show does

No system was ever given. In "The Broca Divide" Carter says only that P3X-797 comes from a binary code the computer uses for extrapolation
([question and answers](https://scifi.stackexchange.com/questions/95617), read through Stack Exchange's API). P is probably for planet; M4C-862 is a moon;
BP6-3Q1 and KS7-535 are odd ones; Pegasus worlds start with M. Of the 117 P names in our `packages/shared/src/lore.ts`, 101 are P, a digit from 2 to 9, a letter and three
digits: X is the letter of 45 of them, 3 the digit of 40. Longer ones exist too: P3X-8596, PAS-A81, PT1-AA1.

## The owner's code

**P 4 X - 639** (2026-12-17):

| Part | Means |
|---|---|
| P | A world of the Milky Way, planet or moon. **M is Pegasus's alone** (the owner, 2026-12-17) |
| 4 | How far from Earth in the Milky Way, 1 to 9 |
| X | What one finds at the gate: habitable, not habitable, space... |
| 639 | A number given by its seed |

## The numbers

- The galaxy has 15,000 to 25,000 gates (the owner). Possible addresses: 38 x 37 x 36 x 35 x 34 x 33 = 1,987,690,320.
- 9 distances x 24 letters (no I nor O, like 1 and 0) x 1,000 = **216,000 names**: 25,000 gates take 12 % of them.
- But each distance and letter has only 1,000, so each letter 9,000. Measured on 20,000 of our generated worlds, each placed by its address (`lib/galaxy/system.ts`):
  **85.6 % are habitable unprotected**, 12,800 to 21,400 worlds. One letter for them all runs out.
- Their distances from Earth: 709 to 77,443 light-years, half within 29,825. Nine equal widths of some 8,900 ly hold 2.5, 9.2, 25.2, 31.1, 15.9, 8.8, 5.0, 1.6 and 0.7 % of them.

## So

1. **The digit by equal shares of the gates**, not equal widths, some 2,780 each at 25,000 gates. They end at about 17,400, 22,400, 25,600, 28,700, 31,100, 35,000, 40,500 and
   49,000 ly from Earth; 9 beyond.
2. **The habitable worlds over several letters**, by their landscape. With equal shares a letter must stay under 36 % of all worlds at 25,000 gates (60 % at 15,000).
   The commonest landscape is 9.7 % (rocky), then crystal 8.7, taiga 6.5, plains 6.0, volcanic 5.9, forest 5.8, beach 5.4, tundra and savanna 5.3, desert 5.1, mediterranean 4.9, jungle 4.0.
3. **The seed picks the number; taken, the next free one.** Drawn alone, two worlds of one distance and letter would likely share a number after some 37 of them. So the server gives a
   name once, when a world is found, and keeps it.
4. **Should a letter fill up**, four digits, as P3X-8596.
5. **The show's worlds keep their own names**, reserved, though they do not follow the code (P3X-797 has a side always dark). The story could be that they were named before it.

## The letters, proposed

| Letter | What is at the gate |
|---|---|
| X | Forest or plains, the show's usual look (some 12 % of worlds) |
| C, D, J, W... | Habitable, by landscape: cold, desert, jungle, wetland; the rocky, crystal, volcanic and coastal ones still to be given theirs |
| N | Not habitable: air one cannot breathe, for one |
| H, K | Deadly heat, deadly cold |
| S | Space: no air (some 0.7 %) |

A moon is named as a planet is, by what one finds at its gate. The show's one M in the Milky Way, M4C-862, a moon, keeps its name with the rest of the show's.

## To decide

- Each landscape's letter, and which one wins where a world is more than one thing (a hot desert without air).
- Pegasus, M in front: the same code there, 216,000 names of its own? And how far from what: Atlantis, in place of Earth?
- Whether a name changes if a world's rules change during development (it should not, once given).
- Whether players may still name a world they found, and whether a planet a player makes is offered its code.
