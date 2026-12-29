# Trees, then all that grows, from a seed: each world its own species, no two alike

The owner's request, 2026-12-16: "look into how we could make a tool that generates procedural trees, in a realistic and coherent way, to get infinite
variations of trees through our seed system". It takes up the trees of an older wish ([backlog](backlog/03-the-3d-game.md), "Procedural flora and
fauna": "like No Man's Sky", "keep it realistic but with stuff to discover too"). **Phases 1 to 3 are built, in a tool of their own (the Tree maker, `/tools/trees`);
nothing in the game had changed then; the game has them since ("Where it stands").** A trial was run first, outside the repository (below). Widened the same day, at the owner's word: what matters is that it be **realistic**, a world's air, gravity and light telling
in its trees; each with its levels of detail and a name; colours by their planet as in the 2D game; some glowing; and the rest of the vegetation after the trees.

| Part | What it holds |
|---|---|
| This page | Where we stand, the idea, the trial, the phases, what the owner is to choose |
| [01](seeded-trees-plan/01-the-rules-and-the-sources.md) | The growing rules step by step; which traits go together, with figures; what others do; every source |
| [02](seeded-trees-plan/02-what-a-world-does-to-its-trees.md) | **What each number of a world does to its trees** (oxygen, gravity, air, CO₂, light, climate), the rule proposed, what it gives on our worlds |
| [03](seeded-trees-plan/03-colours-glow-and-names.md) | Their colours, their lights, their names |
| [04](seeded-trees-plan/04-their-seasons.md) | **Their seasons**: which species shed their leaves, when they turn, fall and open, by the climate of the very place; what our worlds' years ask |
| [05](seeded-trees-plan/05-what-they-may-cost.md) | **What they may cost**: the limit no tree goes over, detail low and less of it high up, **species grown as the world loads, never as one walks**; what was measured |
| [06](seeded-trees-plan/06-their-leaves.md) | **Their leaves**: what each number of a place and a world does to them, how they are laid and drawn |
| [07](seeded-trees-plan/07-how-they-stand.md) | **How they stand**: today's rule and what was measured of it (every land's trees as evenly apart as an orchard's), the way proposed; the new rule, as built |
| [08](seeded-trees-plan/08-every-kind-of-tree.md) | **Every kind of tree**: how conifers, palms, tree ferns, forked trees, swollen trunks, props and plank roots are grown, where each grows; crowns up close |
| [09](seeded-trees-plan/09-into-the-game.md) | **Into the game**: a species for each place a world's forest has, their ages, how they are kept, drawn and stood there; how far phase 4 is |
| [10](seeded-trees-plan/10-light-wind-and-weight.md) | **Light, wind and weight, the Rust game only**: fallen trees laid end to end, young trees on dead ones, crowns toward the light, wind-bent trees and palms leaning seaward, sagging boughs |
| [11](seeded-trees-plan/11-no-two-neighbours-alike.md) | **No two neighbours alike** (phase 6, the owner's OK on 2026-12-25), the Rust game only: one shape an age today; a look by its place, mirrored, taller or broader; the steps |

## Where it stands (2026-12-23)

| Phase | In the Rust game |
|---|---|
| 1 to 4 | In the game: each world its own species, their seven ages, their year, how they stand; no hand-made tree is left. They lean, sag and fall too ([part 10](seeded-trees-plan/10-light-wind-and-weight.md)) and move in the wind |
| 5, those that glow at night | Done on 2026-12-27 with all that grows: [How plants look, part 11](rust-plan/22-how-plants-look/11-what-glows-by-night.md) |
| 6, no two neighbours alike | **Agreed by the owner on 2026-12-25** ("you have my ok for the three items waiting for me"), planned ([part 11](seeded-trees-plan/11-no-two-neighbours-alike.md)); turned apart, mirrored, taller and broader built that night (N1, N2), being looked at |
| 7, all that grows | [The plant maker](PLANT_MAKER_PLAN.md)'s, done |

What follows was written of the web game, before.

## Where we stood (2026-12-16, the web game)

- **31 kinds of tree in three shapes each, 93 in all, the same on every world** (`trees/kinds.ts`, `camera/treePlaces.ts` POOL). A world's seed only
  says which kinds it has, their bark's and autumn's shade and how tall they stand (`camera/forms.ts`). A traveller has seen them all in a few trips.
- **Half a wood is one model**: of ten trees, 3 are its young shape, 5 its grown one, 2 its old (`AGES`), each only turned and made bigger or smaller.
- **Another seed hardly changes a tree.** The broadleaf maker is always a trunk, 3 to 7 limbs, one fork each, a ball of leaves at each end: the seed
  jitters a fixed recipe. Each kind's twenty numbers were set by hand and by eye.
- **Growing is cheap enough already**: all 93 take 19.9 s of one thread (0.2 s each on the whole, 1.4 at worst), shared among up to four workers.

## The idea: three steps, each from the seed

**1. A world's species.** Not twenty free dice: about seven genes, the rest worked out from them and from the climate by relations measured on real
trees. One leader or many limbs; how tall for its place; how wide; how big its leaves (big leaves mean thick, sparse twigs); leaves kept or shed; how much
shade it bears (a deep crown or a high one); what it must withstand (fire, wind, browsers, floods). So a dry plain gives wide, stocky trees with small
leaves, a wet valley tall ones with large. Then its world's own numbers: a heavy one's are stout with short boughs; one rich in oxygen burns often, so low, thick-barked
and open; a light one with poor oxygen has tall old mossy woods (part 02: more oxygen does *not* make bigger trees).

**2. Each tree, grown rather than put together.** Bud by bud, some twenty seasons: a bud grows if it finds room and light; the foot's vigour is shared at
each fork; shaded boughs die and fall; wood thickens with what it carries. An outline (round, column, flat) bounds it, so its form stays chosen. The same
species with another seed gives a true sibling, not a jittered copy. This is the published method of Palubicki and others (2009), written anew.

**3. A check.** Each tree is measured (how much of its room it fills, its height, its width, its balance) and grown again from the next number if it
fails; after six, the best of the six stands in.

**Our seed system as it is**: `seededRandom(the world's seed, a salt, the species, the tree)`. The same world always has the same trees, nothing is stored.

### How it enters the game without breaking it

**A species fills a role.** The rules of which tree stands where (the wood's broad tree, the taiga's conifer, the savanna's flat one, the palm of the
beach) are many, tested, and written twice. They stay, until phase 3b rethinks how trees stand. Each of the 31 kinds becomes a role with its limits (how high, how wide its crown may be); on each
world the role is filled by that world's own species. The seasons, pictures of far trees, groups and shadows go on as they are.

What must change: a tree's key takes the world's seed (`grow.ts`), and the trees of worlds left are let go; a role's crown and trunk sizes (`CROWN`,
`TRUNK`, written in a shader) go in the block every shader reads, as CLAUDE.md asks of any world's own number.

## The trial (2026-12-16)

Some 250 lines, its own small drawing of the trees from the side, no game, no light, no season. Scripts and pictures: `seeded-trees-trial` in the shared
notes folder.

| Question | Found |
|---|---|
| Does one code reach many forms? | Broad oak, column poplar, flat thorn tree, drooping willow: yes, by numbers alone. **The conifer in whorls: no** (since phase 3 it has a builder of its own, part 08) |
| Do rolled species look right? | Each number rolled freely: no, elephant legs and toy umbrellas. Tied to a climate: yes, and a place's trees look like one place's |
| How many fail? | 120 species in four climates: 118 right at the first try, the two others at a later one, none never |
| How long? | 0.1 s to grow on average, 0.2 for an oak; some 0.1 more to mesh. Today's grown oak: 0.36 |
| Does it fit our triangles? | Through our own wood mesher: a grown oak 8,200 (2,900 at its middle level), a willow 11,000 (3,700); today's oak 13,900 |
| What still looks wrong? | Dry-land trees too alike and with too many thin stems, leaves left low on the trunk, some hoop-shaped boughs, bare holes in column crowns |

Not tried: in the game's light with our leaf cards; leaves' shapes; young and old; the cost on the card.

## What every species comes with

| | |
|---|---|
| **Its levels of detail** | All four made from the one grown tree, by themselves, the moment it is grown: full (to 18 m), middle (to 60), its pictures from all sides, its dot. Thin shoots become leaf cards, fewer and larger at the middle level; wood high up is simplified more (what was done for the hand-made ones). Each held to its limit by its very making: a grown tree 12,000 and 4,000 triangles at most, most of them low down, where one stands (05). No tree is let in without them |
| **Its world's mark** | Height, stoutness, bark, openness, leaves, by oxygen, gravity, air, light and climate together ([02](seeded-trees-plan/02-what-a-world-does-to-its-trees.md)) |
| **Its colours** | Its world's pigment, violet to green, then its own shade within it, its autumn, wax or young red leaves ([03](seeded-trees-plan/03-colours-glow-and-names.md)) |
| **Its seven ages** | Young, half-grown, grown, old, and (the owner, 2026-12-16) **ancient**: a third higher, its trunk three times as thick, some great boughs lost, dead wood at its top; and **dead**: the same species' own tree, by how long it has been dead: whole, then its trunk snapped (its top by it or hanging), split, or fallen with its roots up, a stump in the end (`breaks.ts`), never a thin shoot on a thick broken trunk nor loose bits; and **ancient dead**, one ancient in four. Every species has all seven (the owner, the same day). Sparingly: one ancient a hectare or two, four dead in a hundred, fewer where it burns (`ageing.ts`, `cast.ts` `eldersOf`) |
| **Its bark** | Drawn from numbers: ridges, plates, cork, paper, shedding or smooth, by its place and its fires; smooth when young, deep and mossy when ancient, fallen off the dead (`bark.ts`) |
| **Its year** | Whether it sheds its leaves, for the cold or for the dry, or keeps them; its autumn's colour; when it turns and opens, by the warmth and water where it stands ([04](seeded-trees-plan/04-their-seasons.md)) |
| **Its lights**, some | Flowers, fruit, lures or rotting wood that glow at night, on few worlds, always on the alien ones (03) |
| **Its name** | A scientific and a plain one, true of it, for scanning later (03) |

## The phases

One at a time, each shown before the next.

1. **The maker, a tool on the hub.** The grower (`trees/growth.ts`), drawn by the game's own tree renderer, with its levels from the start, in leaf, in autumn and bare. Type a seed, choose a
   climate, or set the genes by hand; a sheet of twelve species, or twelve trees of one; age, season, level; triangles, time, its check's verdict. (Since 2026-12-16 also a patch of forest, its trees stood by the game's own rule.) First the
   broad and the column trees, our oak and poplar beside them. *Done when the owner likes a grown oak as much as ours.* **Built 2026-12-16**; the owner went on to phase 2 the same day.
2. **What a world makes of them.** The rule of part 02, its sliders in the tool (oxygen, gravity, air, CO₂, star, light, rain, warmth, wind), or a real world by its seed,
   with a line by each saying what it did ("oxygen 27 %: burns often; bark 3 cm, 18 % lower"). Colours, names and each species' year with it: a slider through the year, a place's warmth and rain drawn under it. Today's `tall` and its one tint
   replaced. *Done when two worlds' sheets can be told apart, and why.* **Built 2026-12-16**, to be judged by the owner: a real world by its seed offers each of its own lands where trees stand. `tall` and
   the tint of Play in 3D are replaced with its trees, in phase 4.
3. **Every kind of tree.** Conifers, palms, tree ferns, forked ones, all from numbers; multi-stemmed, stilted, plank-rooted, bottle ones; every age from one growth;
   leaves whose shape is drawn from numbers (width, lobes, teeth, tip) in place of a fixed list. *Done when fifty species in a row hold no bad one.* **Built 2026-12-16** ([08](seeded-trees-plan/08-every-kind-of-tree.md)), to be judged by the owner.
   **3b. How they stand** (the owner, 2026-12-16: "We'll need to rethink how the trees are distributed as well"): each species its own way to stand, clumps, a lower storey, the young where they would be;
   researched, agreed, then tried in the tool's patch of forest beside today's rule ([07](seeded-trees-plan/07-how-they-stand.md)). **Researched and in the tool 2026-12-16**, to be judged by the owner; jungles and cold woods measured again with phase 3's trees. *Done when a wood, a jungle and a savanna can be told apart by their trunks alone.*
4. **Into Play in 3D, role by role**: the woods first, then the savanna, the jungle, the coasts; each tree's year by its own place, from the valley to the ridge. Time to load, memory and frame compared before and after ([05](seeded-trees-plan/05-what-they-may-cost.md)): none may be worse. At its end no hand-made tree is left in the game, and their code goes. **In the game 2026-12-16** ([09](seeded-trees-plan/09-into-the-game.md)), all roles at once; not timed against before, the hand-made trees' code still there.
5. **Glowing ones**, near and far, by night. **Moved** to [how plants look](rust-plan/22-how-plants-look/11-what-glows-by-night.md) (PL10), done there with all plants on 2026-12-27.
6. **No twins.** **Built 2026-12-25**, being looked at. More grown shapes a species, mirrored and stretched a little each way, and never the same beside itself. By chance alone one of six neighbours
   is a tree's twin 82 times in 100 with 4 shapes, 26 with 20: the rule of who stands beside whom does more than models.
7. **All that grows** (the owner, 2026-12-16: "extended to generation procedural vegetation as a whole, including grass etc"), a family at a time, on the same genes, world's
   rule, colours and names: **bushes** and dwarf trees (the same grower, many stems, small); **grasses** (each type's numbers, in `grassCards.ts` GRASSES, from genes: height, width, lean,
   bunches, heads, how dry); **ferns, reeds, flowers, rosettes, cacti** by their makers; last **the alien families** (biomes plan, phase 10). So the grower's genes, check
   and names are written from phase 1 for plants, not for trees alone.

## What it costs, what may go wrong

- **Loading**: about as now, if the numbers above hold. The same count of trees, each a little quicker. To be measured in phase 4.
- **Memory**: none more until phase 6. Two more grown shapes a kind are some 80 MB of far pictures on a world with 25 kinds (1.6 MB each), so the mirror
  and the neighbour rule come first.
- **Control.** The main argument against: the numbers act on one another, and no one can say "that limb lower" as with a recipe. The outline, the check and
  the tool's sheets are the answer.
- **Sameness by another name.** A thousand species one can't tell apart are one. So the tool also measures how far apart a world's species look, and a
  world's two main trees must differ in height, outline or leaf: what people do notice; they hardly notice how a branch curves.
- **Too much**: a wood of many species reads as none. Two to four main trees a wood, as now.

## For the owner to choose

| | Question | Proposed |
|---|---|---|
| T1 | How strange may they be? | Trees that could grow on the Earth but don't: new species, familiar logic. Stranger ones stay with the alien families |
| T2 | What becomes of the hand-made trees? | **Decided** (2026-12-16: "those new generated trees will completely replace the current ones, that's the goal"; then "we don't want to base anything on our handmade trees anymore!": no colour, bark or measure of theirs in a grown one, a test holds it; the copies of our oak and poplar are out of the tool): all go, role by role as the grown ones take them over in phase 4; their makers' code with them at its end. Until then, the yardstick |
| T3 | The order | The tool first; nothing in Play in 3D until its trees please |
| T4 | Oxygen: what is measured (more of it, lower trees that burn) or what one expects (bigger trees) | **Decided** (2026-12-16: "Follow science, yes"): what is measured; the tall ones go to light worlds with little oxygen |
| T5 | How much a world's numbers may show in height | **Decided** (the same day: "Keep it realistic for now"): as worked out, 0.70 to 1.15 for nine worlds in ten. Gravity looked at closer at their word: it shows in the shape, narrow and stout or wide and airy (part 02) |
