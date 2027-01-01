# The maps, 7: what is known of a world; more ideas

Part of [the maps made anew](../31-the-maps.md). Marks: **[C]** our code; **[D]** our pages; [W] a page read; [S] a search's summary; [M] my judgement; [G] a guess.

## How a world is learned

Thinking ahead of scanning and exploring, which are not built: five steps of knowing a body, each by a way of looking the game has or will have.

| | Learned by | What it reveals |
|---|---|---|
| 0 | Nothing yet | A point of light where its system is |
| 1 | **From afar**: being in its system, or a telescope | That it is there; its orbit, its year, its size and kind, its moons; its colour as a dot |
| 2 | **From orbit**, or a pass within some 10 of its radii [G] | Its face as seen, clouds and all; its day, its mass and pull; its air and the warmth at its top; where it is day |
| 3 | **A scan from space** | Its layers, each by what reads it: relief, geology, warmth, water, covers and life; its sights, listed; where its gate stands; what would harm one there; level ground |
| 4 | **On foot**, scanning things one by one | What a scan from space cannot read: its plants and trees, each by name ([part 11](11-the-catalogue.md)), its stones, what lies under its woods, its caves, the small |

## A planet fully scanned from space tells

The owner's question. All of this is computed already ([part 6](06-layers.md)); a scan would only uncover it.

- **Its card, whole**: size, mass, pull, day, year, air, warmth, moons, rings, people [C: `system.rs` `figures`].
- **Its eleven layers**, at the map's own cells: some 120 km a cell whole, down to 0.5 km near (world 3000 [D, sum]).
- **Its sights**: the greatest few of each of fifteen kinds, and a few caves since 2027-01-01 (to be hidden again till one has been there, if a scan is to tell less), with their size: "volcano, burning, 4,810 m" [C: `tiles/sights.rs`].
- **Where its gate stands**, if it has one.
- **Its weather now**, and its seasons by the clock.
- **What would harm a person**, and where one may set down.
- **Not from space**: species, what the woods' crowns hide (the game knows how much they hide), caves, anything smaller than half a km.

Other games stop short of this: one lists a world's sites once probed [S: Elite], one reads relief, biomes or resources under a ship [S: Kerbal]. Ours can show a whole computed world.

## What the map needs now, so that scanning comes with no rework

**One door every fact passes through**: "what is known of this body, of this kind of fact, at this place?" Today it answers "everything", always. The card, the list of layers, the sights and the names all ask it; none reads the world past it.

- Per body: a few bits (its card's parts, each layer, its sights) and, later, a coarse picture of where a layer was read (64 by 32 is enough for strips of a scan).
- Kept in the player's own file, beside the marks.
- A scanner, a telescope, a visit: each only sets bits. The map does not change.
- A switch for the developers: all known, or as the player has it.

**Nothing is hidden for now, and the groundwork is done** (the owner, 2026-12-29: "hide nothing for now, but do the groundwork"): the door is MP12's. When scanning is built, my advice is to hide a world's **layers and sights** only, never its body, its orbit or its card's first figures; asked again then.

## More ideas

Ours, sorted by what each is worth against its cost. The first group is in the steps; the rest waits for a yes.

| Idea | Worth | Cost | In |
|---|---|---|---|
| **The trail** at the map's top, which is also how a place is written | High | Low | MP5 |
| **Mark by looking**, on foot and through binoculars | High | Low | MP4 |
| **How far and how soon**, by how one travels now: "12 min at this speed" | High | Low | MP2 |
| **The next leg takes over by itself** after the gate | High | Low | MP2 |
| **Is it day there?** A destination's hour and weather on its card, for a spot as for a system today | High | Low | MP2 |
| **Where I was**: the last ten places one went to, in the list | Middle | Low | MP11 |
| **Measure**: pick two things, read how far apart, in the right unit | Middle | Low | MP11 |
| **A place as a line of letters**, for a friend | Middle | Low | MP11 |
| **The clock on a world**: run the year, watch its ice and its weather move on its ball | High | Middle | MP10 |
| **Two worlds side by side**: their cards compared | Middle | Middle | Later |
| **A photograph pinned where it was taken** (the person's camera, PE7) | Middle | Middle | With the kit |
| **Where one has walked and flown**, as a faint line **in the map only**, never on the land; off unless asked | Middle | Middle | Later; the owner's word first |
| **The others on the map**, and their pings ([playing together](../23-playing-together.md)) | High | With plan 23 | MP14 |
| **The map as light on a table**, in a ship's room or a base, as the show's star maps | Looks | High | Later |
