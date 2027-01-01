# The maps, 11: the catalogue of finds

Part of [the maps made anew](../31-the-maps.md). Added on 2026-12-29 on the owner's word: "Scanning gameplay will also give the player the ability to scan each individual plants and trees, get their names and comp and statistics etc, info coming from the generation framed in a scientific way you know? We'll need a place to list the discovered ones too". Marks: **[C]** our code; **[D]** our pages; [M] my judgement; [G] a guess, to be tried; [sum] worked out.

**Here: the place that lists them, and what it needs. The scanning itself (the thing in one's hand, how one aims, how long it takes) is a plan of its own, to be researched before the person's kit ([PE7](../30-the-person/07-the-steps.md)).**

## What the game knows of a plant already

| | Stands | From |
|---|---|---|
| **Its two names**, Latin and plain, true to what it looks like; kin share a genus | **Trees only**, bamboo and cacti among them as kinds of tree; no other family has names yet | `forms/src/names/` (`Family` holds `Trees` alone), `names/trees.rs` `names_of` [C] |
| **Its build**: how high, how wide, its foot, its stems, its form, the tallest it could be | Trees; other plants by their own makers' numbers | `forms/src/species.rs` `Whole`, `Genes` [C] |
| **Its bark, its leaf or frond, its colours**, and the pigment its star's light asks for | Trees | `Matter`, `pigment.rs` [C] |
| **Its year**: when it leafs, turns, sheds | Trees | `LeafYear` [C] |
| **What climbs it or hangs from it** | Trees | `climbers` [C] |
| **Why it is so**: "4 % stouter", for this world's pull, air, star | Trees, in the owner's editor | `ascended/src/families/said.rs` `said_of` [C] |
| **Which plant stands where** | Trees, bushes, stones near the eye, each by its cell, kind and size | [where things stand](../../../rust/docs/systems/where-things-stand.md) [D] |
| **What it is made of**, as a laboratory would tell it (wood, water, salts, resins) | **Nowhere** | |

So a tree could be told almost whole today. **Two things lack**: names for every other family (grass, herbs, ferns, shrubs, fungi, reeds), and what a plant is made of.

## What a find tells

In a naturalist's words, short lines and figures, never a block of text. Everything true: read from the numbers it was grown by, or worked out from them by a rule with a source.

| Part | For example |
|---|---|
| **Names** | Its Latin name in italics, its plain one; its kin on this world |
| **This one** | Height 23 m, girth 1.9 m, some 140 years; in leaf, first week of autumn |
| **Its species** | 18 to 31 m; lives some 300 years; grows from 200 to 900 m up, where the year's mean is 4 to 11 °C; one tree in five of these woods |
| **What it is made of** | Wood dense, 0.71 g/cm³; bark 4 cm, corky; leaves waxed; pigment violet, for a red star |
| **Why it is so** | "Low and stout: this world pulls 1.3 times as hard" |
| **Found** | Where (a place, shown on the map), when, how many scanned |

**What it is made of needs rules of its own**, by real wood science: density from how fast it grows, how strongly it is pulled and how dry it stands; water, resin, silica by its family and place. No figure is made up: until its rule is there, a line is left out.

## Where finds are listed

- **A screen of its own, the catalogue**, by a key and by an icon in the map's corner; the gate room's computer in look, as every other screen.
- **Left**: the finds, nested as marks are (system, world), or by family; search; filters as icons; the list fades at its end.
- **Right**: the page of the one picked, its model turning in the light of its own world, as the owner's Nature Viewer shows it.
- **From the map**: a world's summary says "12 finds" and opens the catalogue on that world; a find's page has "show on the map". The Life layer can show where one's finds were made.
- **How many there are to find** ("12 of 31"): said only of a world scanned from space, once scanning is there [M]; no list of empty places to fill.
- **Kinds of find are a list with a door**: plants and trees first; stones, animals, sights, stars later, each a file that gives its lines and its picture.

## How they are kept

- **One line a species found**, some 200 bytes: the world, the species' number there, the makers' version, the day, the place, how many scanned, and **the figures as they were read**. 10,000 finds are 2 MB [sum]. In the player's own file beside the marks, by the same store and its same promises ([part 5](05-marks.md)).
- **What was found stays what it was**: worlds and plants change while the game is in development, so the page reads what was written, not what the makers would say now. Its model may differ later; if the species is gone, the page stays, with a sign.
- **One plant among the others** is not kept: its species is, and a mark can be put on it.
- **With others, later**: who found one first, perhaps naming it: the server would then keep it, and /legal says so; names given by players need a filter ([the backlog](../../backlog/03-the-3d-game.md), "Scanning what lives").

## What the scanning's plan must settle

1. What is held: the camera, a scanner, or one thing that does both (the owner, 2026-12-28).
2. How one aims at one plant among many: the woods' own cells give which it is [D]; a blade of grass is its patch.
3. Names for every family, before the first scan: **a name once scanned may never change** [D: [seeded trees, 03](../../seeded-trees-plan/03-colours-glow-and-names.md)], so a family added later must not rename the others.
4. The rules of what a plant is made of, and their sources.
5. What it gives the player beyond the page.
