# 35, part 3: the reader, FL4

Part of [35. The first loop](../35-the-first-loop.md). 24 to 40 hours, a guess. What it is and why one has it: [34, part 1](../34-gates-to-find/01-the-device.md). Here, how it is made. **[C]** read in the code; **[owner]**; the rest proposed.

**In one line**: a small tool in the right hand; raised, it tells what one looks at in three short lines on its own glass; a press sends a pulse, and what does not belong answers.

## How it plays

| | What one does | What happens |
|---|---|---|
| **Raise** | Its key, once; again puts it away | It comes up at the right of the view, in his hand. One walks as usual, runs with it lowered |
| **Look** | Point the middle of the view at a thing within 10 m | After a third of a second its glass says its name. Nothing is drawn on the thing itself |
| **Read** | The use key held, 1.5 s | Its three lines, a tone when done. The first of its kind on this world: a second, finer tone, and its page is kept |
| **Pulse** | The mouse's left button; 4 s before another | 30 m round, 2 s to go out: what answers does by **a tone from where it is**, and a small icon over it for 4 s |

- **The three lines**: what it is ("Golden avel, a tree"); what of ("Sandstone, cut by a tool"); and one thing that matters here: belongs or not, harms or not ("Not of this world").
- **What the pulse answers for**: worked stone, metal, what is no kin of this world. **Never ordinary trees and stones**: a view full of icons says nothing. The gate answers always, by a low note, from any distance up to a kilometre: the way home.
- **The ear first** (the sound goes by its place already [C]): one can follow it with the eyes on the land. For whoever cannot hear it, the icon is enough by itself.
- **On its glass, not over the view**: no window, no veil over the world. Plan 34's "world a little dimmed" and its outline go [proposed]: the owner wants outlines on doors and seats alone, and a discreet one.
- At night its glass lights the hand a little; in rain, drops on it.

## How it is made

1. **What one looks at** (4 to 7 h). One question for all: a way from the eyes, and the nearest thing on it. Each kind of thing answers for itself, a file in a list:

| Kind | From [C] |
|---|---|
| A tree, its trunk or its crown | `Woods`, those standing near the eye, `Standing::on` |
| A bush, a fern, a flower, a mushroom, a stone | `Strewn`, big and small, `Lying::on` |
| Grass | The turf's patch under the look |
| The ground, the water | The ground under the look, its cover |
| The gate, the DHD, a ship | Where they stand |
| **A find** | The finds' list (FL3), before all others |

   The names are got as the driven copies get them (`desk/src/driven/finds/grown.rs` `kinds`: a world's own kinds by their own names). Asked ten times a second, never more; nothing when the tool is down.
2. **The tool in the hand** (5 to 8 h). A line in `sim/src/kit.rs` `THINGS`, its place on the belt; the hand closing on it, which the person's plan says is still to be made (PE7). **This takes from PE7 what the reader needs**: one thing held in the hand, seen through one's own eyes. Its look: Goa'uld, dark metal and a little gold, worn, made for a mine and not for a palace; a round glass a palm wide, amber signs.
   Drawn from scratch; the show's hand tools looked at first in the owner's folder.
3. **The pulse** (4 to 7 h). What answers is the finds' list again, and the gate; its tones, one a kind (stone dull, metal clear, life soft, power a beat), placed.
4. **Names for all that grows and lies** (7 to 12 h): built on 2027-01-01, [part 9](09-names.md), but for the grounds. Trees had theirs; bushes, ferns, flowers, grasses, mushrooms, reeds, stones, grounds had not. Made from what each is, as the trees' (`forms/src/names/trees.rs`), **each told from its own numbers and never from its place in a list**, so that a name once read stays when a family is added. Stones by their rock's family, which is known (`forms/src/rocks/families.rs`: nine rocks and ice).
5. **What is kept** (4 to 6 h). A line in the journal the first time a kind is read on a world: its kind, its figures as read, where, when. The screen that lists them is [the catalogue](../31-the-maps/11-the-catalogue.md) (MP16, Game - UI), after; until then the tool itself turns the last ten pages.

**With**: Game - Person (2), World - Plant generator (4), Game - UI (5).

## To add to it

- **A kind of thing it reads**: a file that says whether the look meets it, its three lines, its tone.
- **The second tool**, the Ancients' device: another line in `THINGS`, its own reach, glass and sounds, and more kinds of line: under the ground, far, the whole page.

## Done when

- On ten worlds, ten things each, what is named is what is in the middle of the view: at 1, 5 and 10 m, in a wood, in high grass, at night.
- A name read today is the same after a family is added (a test).
- Raised, it costs under 0.2 ms a frame; put away, nothing. (Timed in a turn of its own.)
- **The owner walks ten minutes on a world with it**: is it a pleasure, and does one know that world a little better?

## Left out

What a plant is made of, in figures, until its rules are there; anything gathered (not decided by the owner); levels, points, a count of what is left to find; the camera and the binoculars, which stay PE7's.
