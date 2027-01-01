# 34, part 3: transport rings, and places that are each their own

Part of [34. Gates to find](../34-gates-to-find.md). The owner, 2027-01-01: "we can have transport rings (not in game yet but shouldn't be too much work) that can take us to abandonned places, maybe a good way to find a tel'tak for example, or an underground abandonned goauld lab etc (starfield kind
of POIs would reall shine here) / We'll need to make it "modular" so all places are unique and LOOK and FEEL unique". A proposal. [D] in our pages, [S] the show as read ([S2](../../missing-features/03-ships.md)), [M] my judgement or memory.

## The rings

**What they are**: a set of rings in the floor rise round whoever stands there, a flash, and he stands within another set: from a ship to the ground, from the ground to a place below [S, M].

**Why they suit us so well**
- **A place reached by rings needs no way in from the land**: no shaft dug in the ground, no door, no stairs to fit on a slope. It can lie anywhere, be any size, and is made while the rings rise.
- **They hide and they surprise**: from above, a round of worn stone in the grass. What is at the other end, nobody can guess.
- Rising rings, a flash, a voice of their own, dark: an arrival as strong as the gate's, at a smaller scale.

**How they serve**

| From | To | What is there |
|---|---|---|
| A ruin's court, a round of stone in the woods | **A laboratory, a store, a hiding place under the ground** | Goa'uld rooms, cold lamps, something still on |
| The same | **A Tel'tak, dark, in orbit or under the hill** | One arrives in its hold: no light, no sound, the world turning in the window. Wake it, and it is one's own |
| A temple's inmost room | The other half of it, over the valley | The riddle in two places |
| One's own Tel'tak, later | The ground below | A ship too big to land anywhere |

- **The Tel'tak is there already**, its hold, cockpit and doors walked through: so this find costs little, and is one of the best. It answers how a ship too big for the gate comes to be found.
- **They ask for power**: dead, they wait for something; found alive, a trace the reader feels.
- **Never shut in**: the rings below always answer once more, or there is a way out on foot.

**The work**: the rings themselves are small, as the owner says: five rings that rise, a flash, a sound, a passage to another place (a room is a frame of its own in the game's design already: `Frame::Room`), and nobody left half-way. **The places at the other end are the work.**

## Places that are each their own

**To be unlike on paper is easy; to feel unlike is the hard part.** A thousand plans from one box of pieces look like one place after the fifth [M]. What makes one remember a place is few things, strongly told. So:

**1. Seven layers, each with its own choices**

| Layer | What changes | What one feels |
|---|---|---|
| **The plan** | A rule of its own by use: a tomb goes down, a temple goes in, a laboratory goes round, a mine branches | How one moves |
| **The pieces** | Walls, doors, pillars, stairs of one people | Who they were |
| **The matter** | The stone or the metal **of this world**: its rock, its colour | This planet |
| **What happened** | Flooded, burnt, looted, sealed, left in order | The story |
| **Time and life** | Sand, roots, moss, ice, bones, by this world's climate | How long ago |
| **Light** | Holes in the roof, one lamp alive, lava's glow, none | Fear or peace |
| **Sound and air** | Echo, drip, wind, a hum below | That one is somewhere |

Three of the seven come from the planet itself: what nobody else has, and what we have already.

**2. One thing that is this place's alone.** Each place has one strong image, met nowhere near twice: a statue fallen across the hall, a tree grown through the roof, a flooded floor that mirrors the lamps, a hundred sarcophagi and one open. Made by hand, with care; the rest of the place makes room
for it. Some thirty for the first family.

**3. A rhythm**: narrow then vast, dark then light, nothing then the thing. The plan's rule places these first, and rooms after.

**4. A judge.** A program makes thousands, compares each with its neighbours on the roads (plan, event, light, image, size), and throws out what is too near. **A player never meets the same image, the same event or the same riddle twice in ten places running.**

**5. Told honestly**: nobody sees 12,954; somebody who plays much sees a hundred. So the aim is **a hundred that feel unlike**, which asks for some six families in time, not for endless numbers of one.

## How it is built, so that more can be added

(In full: [the maker and the temple](../35-the-first-loop/06-places-to-go-through.md), [the rings and the laboratory](04-the-rings-and-the-laboratory.md).)

- **A family is a folder**: its plans, its pieces, its images, its stories, its riddles, its sounds. Another is another folder, nothing else touched. So are an image and a riddle: a file each.
- **Pieces fit by their doors**: each says where it can be joined, what it bears, what it may lose when it breaks.
- **Seen in the Ascended Editor**: a page that makes a place from a seed, each layer changed by hand, twenty side by side: the owner judges them there, long before walking to one.
- **In order**: the stone temple; the Goa'uld's rooms under the ground (laboratory, store), reached by rings; caves lived in; tombs; mines; the Ancients'.
- Rooms cost little to draw: what is behind a wall is not drawn, and the land is not seen from below.
