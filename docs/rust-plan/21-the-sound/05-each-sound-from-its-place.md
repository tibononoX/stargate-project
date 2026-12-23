# 21, part 5: each sound from the thing that makes it

Part of [the sound, held against today's games](../21-the-sound.md). The owner, 2026-12-23: "localized". Each sound from the land or the thing that makes it
(this tree, this shore, this pond), by the game's own map and its placed plants, and what that costs. Marks: **[C]** our code, [R] a page read, [M] memory, a
guess. **Every cost here is a guess**: the mixer's own cost has never been measured alone ([part 1](01-what-we-lack.md), gap 11), and that comes first.

## What the game knows and the sound is not told

| The world knows [C: names seen in `rust/world/src`, their bodies not read] | The sound is told [C: `desk/src/round.rs`] |
|---|---|
| The cover of any place (`map/covers.rs`, `cover_at`): 32 kinds | The world's one biome |
| Rivers with their flow and their width (`map/valleys.rs`), lakes with their surface (`map/water.rs`, `lake_of`; `map/ways.rs`, `lake_at`) | The sea alone, by its level |
| Where every tree and plant stands (`woods.rs`, `strewn.rs`), by its kind | Two numbers a world: trees, grass |
| The ground under any place: its kinds, by the cover and the slope | One ground a world |
| The land's fine shape near, its rocks, the gate, the DHD, the jumper | The land's coarse heights |

Nothing is to be invented: **the first work is five questions the sound learns to ask.**

## Three distances, three ways

The ear cannot tell where a thing is beyond what its eyes and the sound's sharpness allow, so the cost is spent near.

| Ring | How far | What sounds | How | Today [C] |
|---|---|---|---|---|
| **Near** | To 40 m | **Things themselves**: the few nearest trees, each with its leaves and its creak; the brook's nearest reach; the pond's edge; the tuft with its cricket; the perch with its bird | Points, each at its true place, each hidden and dulled by what stands between | Nothing |
| **Middle** | 40 to 400 m | **Patches**: this side's wood, that river's reach, the marsh's frogs | The land's ring as today (16 ways by 7 distances, each half second), **fed by the map**: each patch's cover, its water with its flow, its ground | The ring, fed by one biome |
| **Far** | Beyond | **Sides**: the far sea, the sum of a forest, the wind over all | Beds on four sides, as today | Yes |

The 40 m is a guess from two figures: a bird's song is a point to the ear at any distance, a tree's rustle is one only while the tree fills little of the
view around, and ours has 24 points to give. It is a number of the tuner.

## Each kind of thing

| Thing | Its place | Its rule | Its cost (a guess) |
|---|---|---|---|
| **A tree's leaves** | The 4 to 6 nearest trees that the wind reaches, each a point at its crown; the rest in the patch's bed, which loses what the points took so nothing sounds twice | By the tree's kind (needle, broad, palm, bare) and the wind at that tree, from the weather when it has gusts | 4 to 6 points of the 24, or a few more; a search of the trees within 40 m once a second |
| **A bird** | **A perch**: a tree drawn from those that stand there, by the kind's habit (crown, mid, low, the ground), kept for as long as one stays near; a ground bird's song from the air above its patch | One singer to a stretch of land of its kind's own size (some 50 to 100 m apart for small song birds [M]); a neighbour of its kind answers after it; it hushes when one comes within some 10 to 30 m [M] and after a loud sound, and comes back after a minute or more | No more voices than today: the same phrases, from places that last. A perch is one draw |
| **Frogs** | The water's edge: a pond's rim, a marsh's pools, a slow river's banks, as 3 to 5 points spread along what is nearest, the far rest a bed from that side | They start and stop together; silent as one comes within a few metres | 3 to 5 points while near water at night |
| **Crickets and their like** | Grass and brush near: a few single callers as points, each stopping as one steps within 2 or 3 m [M]; beyond, the bed | Pace by the warmth at that place (shade and hollows are cooler) | 2 to 4 points on a warm night |
| **Running water** | The river's or brook's own line: the nearest reach as 2 or 3 points along it, by its flow, its width and its drop; rapids and falls as points of their own; the far reaches a bed from their side | Loudness and pitch by the flow and the drop [sound-plan/04]; a wide slow river is nearly silent | 2 to 3 points near water |
| **Still water** | The shore's nearest stretch | Lapping by the wind over the water and its fetch | 1 or 2 points |
| **The sea** | The shore's line, each break where the wave meets the land: 3 or 4 points along the nearest beach, the far surf a bed | By the swell's period, each point a little after its neighbour as the wave runs along the shore | 3 to 4 points on a beach |
| **Wind on a thing** | An edge of rock, a gully's mouth, the gate's ring, the jumper's hull | A whistle or a moan by the wind's speed and the thing's size (0.2 times the speed over the width [R]): a gate's rim sings low, a cable high | A point for each of the nearest two or three |
| **Rare events** | A place that could make it: a scree for a stone fall, a cliff for a crack, old trees for a branch, a far ridge for a howl | Drawn minutes apart, never on a beat, from the map round the ear | One voice, seldom |
| **One's own steps** | Under each boot | The ground's kinds at that very place, and their state once the weather gives it ([the ground's card](../20-the-ground/04-the-design.md)); by the body's own cues once it has them, not by the distance walked | None new |

## What hides and dulls

Today a sound is hidden by the coarse land alone [C]. Three cheap additions, none a ray against a model's every triangle:

1. **Woods dull what is far inside them.** Along a sound's way, the wood crossed is summed from the patches' covers, and the highs are cut by it (the rule
   is there: "leaves dull" [C: `the-ways-to-the-ear.md`], fed with no tree today). A voice 200 m into a wood comes out soft and low; over a meadow, clear.
2. **Large things as plain shapes.** The gate's ring, the DHD, the jumper's hull, boulders taller than a man, within 30 m: a ball or a box each, some ten at
   most. A sound's way is tested against them by plain sums, for the sixth of the sounds looked at each beat [C]. Behind the gate, the far side is dulled and
   comes round its edge.
3. **The fine land near.** The same question asked of the land's finer heights within 100 m, so a bank or a hollow hides as it should.

Not proposed: echoes off single trees and rocks (the forest's own soft echo is the weather plan's and the older plan's question; the owner's ear holds the
open air dry), and rays against the models themselves (dear, and the plain shapes give nine tenths of what is heard [M]).

## Crossing from one cover to the next

The old fault was a whole biome changing at a step [sound-plan/08]. With patches fed by the map, an edge is heard as it is seen: the wood's bed comes from
the wood's side and grows as one nears; its voices are in its trees; inside, the meadow's insects fade behind. **Nothing is faded by a timer**: only by where
things are. The one cover whose edge must stay sharp is the green ribbon, loud against a silent desert ([part 4](04-the-covers.md)).

## What it costs

| | Today | With this part | How it is held |
|---|---|---|---|
| Voices | 24 points, 16 beds | The same 24 to begin with: near things take the place of far ones, since the loudest at the ear keep a voice [C] | If 24 are too few on a rich shore at dawn, 32: the cost of a point is to be measured first |
| The mixer | 6 % of a core, on a busy machine [C] | The same for the same voices | The aim stays 5 % of a core with the weather's share ([05-fast-and-sound](../05-fast-and-sound.md)) |
| Asking the map | 112 patches each half second, the heights alone | The same patches, with their cover and water: a few look-ups each | Asked on the sound's own beat, never in a frame; spread over beats if it shows |
| The near search | None | Trees, tufts and water within 40 m, once a second or when one has moved 5 m | From what is already placed for the picture; no second placing |
| Memory | - | A few hundred near things kept by place | Nothing stored a world |

**In the browser version**: all of it runs. Its mixer is on the page's own thread until it has one of its own ([17](../17-in-the-browser.md)), so
there each added point is paid by the picture: the browser keeps to 24 points until then.

## What only the ear can tell

Whether 4 trees or 12 are needed before a wood sounds like trees; whether a perch that lasts is heard as a bird or as a loudspeaker in a tree (the cure is
small moves between phrases); whether the hush feels alive or broken; how far the near ring should reach. Each is a number of the tuner, set by the owner.
