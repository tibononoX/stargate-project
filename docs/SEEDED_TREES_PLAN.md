# Trees from a seed: each world its own species, no two trees alike

The owner's request, 2026-12-16: "look into how we could make a tool that generates procedural trees, in a realistic and coherent way, to get infinite
variations of trees through our seed system". It takes up the trees of an older wish ([backlog](backlog/03-the-3d-game.md), "Procedural flora and
fauna": "like No Man's Sky", "keep it realistic but with stuff to discover too"). **A plan: nothing is built, nothing in the game has changed.** A trial
was run outside the repository (below).

| Part | What it holds |
|---|---|
| This page | Where we stand, the idea, the trial, the phases, what the owner is to choose |
| [01](seeded-trees-plan/01-the-rules-and-the-sources.md) | The growing rules step by step; which traits go together, with figures; what others do; every source |

## Where we stand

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
leaves, a wet valley tall ones with large.

**2. Each tree, grown rather than put together.** Bud by bud, some twenty seasons: a bud grows if it finds room and light; the foot's vigour is shared at
each fork; shaded boughs die and fall; wood thickens with what it carries. An outline (round, column, flat) bounds it, so its form stays chosen. The same
species with another seed gives a true sibling, not a jittered copy. This is the published method of Palubicki and others (2009), written anew.

**3. A check.** Each tree is measured (how much of its room it fills, its height, its width, its balance) and grown again from the next number if it
fails; after six, the hand-made tree stands in. Nothing broken can reach a world.

**Our seed system as it is**: `seededRandom(the world's seed, a salt, the species, the tree)`. The same world always has the same trees, nothing is stored.

### How it enters the game without breaking it

**A species fills a role.** The rules of which tree stands where (the wood's broad tree, the taiga's conifer, the savanna's flat one, the palm of the
beach) are many, tested, and written twice. They stay. Each of the 31 kinds becomes a role with its limits (how high, how wide its crown may be); on each
world the role is filled by that world's own species. The seasons, pictures of far trees, groups and shadows go on as they are.

What must change: a tree's key takes the world's seed (`grow.ts`), and the trees of worlds left are let go; a role's crown and trunk sizes (`CROWN`,
`TRUNK`, written in a shader) go in the block every shader reads, as CLAUDE.md asks of any world's own number.

## The trial (2026-12-16)

Some 250 lines, its own small drawing of the trees from the side, no game, no light, no season. Scripts and pictures: `seeded-trees-trial` in the shared
notes folder.

| Question | Found |
|---|---|
| Does one code reach many forms? | Broad oak, column poplar, flat thorn tree, drooping willow: yes, by numbers alone. **The conifer in whorls: no**; ours does it well and is kept |
| Do rolled species look right? | Each number rolled freely: no, elephant legs and toy umbrellas. Tied to a climate: yes, and a place's trees look like one place's |
| How many fail? | 120 species in four climates: 118 right at the first try, the two others at a later one, none never |
| How long? | 0.1 s to grow on average, 0.2 for an oak; some 0.1 more to mesh. Today's grown oak: 0.36 |
| Does it fit our triangles? | Through our own wood mesher: a grown oak 8,200 (2,900 at its middle level), a willow 11,000 (3,700); today's oak 13,900 |
| What still looks wrong? | Dry-land trees too alike and with too many thin stems, leaves left low on the trunk, some hoop-shaped boughs, bare holes in column crowns |

Not tried: in the game's light with our leaf cards; leaves' shapes; young and old; the cost on the card.

## The phases

One at a time, each shown before the next.

1. **The tree maker, a tool on the hub.** The grower (`trees/growth.ts`), drawn by the game's own tree renderer. Type a seed, choose a climate, or set the
   genes by hand; a sheet of twelve species, or twelve trees of one; age, season, level; its triangles and time; its check's verdict. First the broad
   and the column trees, our oak and poplar beside them. *Done when the owner likes a grown oak as much as ours.*
2. **Whole species.** The genes and their climates; young, grown and old from one growth (stopped early, or gone on with broken limbs that grow
   again); conifers and palms by their present makers, their numbers from genes; bark, and leaves whose shape is drawn from numbers (width, lobes, teeth,
   tip) in place of a fixed list. *Done when fifty species in a row hold no bad one.*
3. **Into Play in 3D, role by role**: the woods first, then the savanna, the jungle, the coasts. Time to load, memory and frame compared before and after.
4. **No twins.** More grown shapes a species, mirrored and stretched a little each way, and never the same beside itself. By chance alone one of six neighbours
   is a tree's twin 82 times in 100 with 4 shapes, 26 with 20: the rule of who stands beside whom does more than models.
5. **Later, not part of this**: bushes and flowers the same way; a world's species named and found by players (the backlog's wish).

## What it costs, what may go wrong

- **Loading**: about as now, if the numbers above hold. The same count of trees, each a little quicker. To be measured in phase 3.
- **Memory**: none more until phase 4. Two more grown shapes a kind are some 80 MB of far pictures on a world with 25 kinds (1.6 MB each), so the mirror
  and the neighbour rule come first.
- **Control.** The main argument against: the numbers act on one another, and no one can say "that limb lower" as with a recipe. The outline, the check and
  the tool's sheets are the answer; and the hand-made trees stay until a grown one is judged better.
- **Sameness by another name.** A thousand species one can't tell apart are one. So the tool also measures how far apart a world's species look, and a
  world's two main trees must differ in height, outline or leaf: what people do notice; they hardly notice how a branch curves.
- **Too much**: a wood of many species reads as none. Two to four main trees a wood, as now.

## For the owner to choose

| | Question | Proposed |
|---|---|---|
| T1 | How strange may they be? | Trees that could grow on the Earth but don't: new species, familiar logic. Stranger ones stay with the alien families |
| T2 | What becomes of the hand-made trees? | They stay as species some worlds have (an oak wood now and then, near Earth-like worlds), and as what stands in when a tree fails |
| T3 | The order | The tool first; nothing in Play in 3D until its trees please |
