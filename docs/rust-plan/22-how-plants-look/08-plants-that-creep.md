# 08. Plants that creep, up to the gate (PL9)

Part of [How plants look](../22-how-plants-look.md). The owner, 2026-12-25: "do you think in appropriate biomes we can have some plants ramping on the ground, maybe going up on the gate and dhd too? (without getting in the ring where
the event horizon itself shows, or if so show it cut by the EH)", then "Yes, start them". Begun the same day. His yes on the pictures comes before it goes in.

## The design

- **One mesh for a world's gate**, grown once as the world is made ready: stems walk over the ground round the gate and the DHD, a step at a time, rooted at each knot, and go up what they meet, as ivy does (a carpet stays under some
  20 cm; what is upright is climbed by rootlets: [Virginia Tech](https://www.pubs.ext.vt.edu/content/pubs_ext_vt_edu/en/3010/3010-1478/3010-1478.html), [Florida](https://ask.ifas.ufl.edu/publication/EP243)). Leaves and stems are the
  climbers' own ([plant maker, 18](../../plant-maker-plan/18-climbers-as-built.md)): lobed where it is mild, big and overlapping where it is always warm; their colour the world's.
- **On the gate**: its outer edge and the fixed frame beside it, front and back, thick at the ground and thinner with height. Never on the ring that turns, nor a chevron: past those, along the middle of the edge.
- **On the DHD**: its legs and its sides up to under the dish. Never a key.
- **Kept clear**: where one stands to dial, the parked jumper, most of the way the splash takes.
- **In the opening**: a few shoots hang over it from the top, and runners cross it on the ground. **The first time the gate opens they are cut**, at the horizon's circle and as far out as the splash goes, and stay so.
- **How much**: by the world's seed, where the gate's place is wet and mild or warm, and alive: of those worlds one half bare, three in ten a little at the foot, three in twenty much, one in twenty overgrown. Never on ice, sand or a
  dead world.
- **Elsewhere**: a creeping mat of the same leaves among the small plants of woods, jungles and swamps, lying as its ground lies.

## How it is drawn

As a tree that stands still, by the trees' own programs (near pixels, depth, the sun's maps), in a place of its own in the pool: no program more, no block more. The cut is made in the mesh itself, on the processor: two of them, whole and cut, the one changed for the other
while the splash hides it.

## The steps

1. The gate and the DHD (made, drawn, cut): built on 2026-12-25, looked at a little, much, overgrown, and dialled; how: [what creeps at a gate](../../../rust/docs/systems/what-creeps-at-a-gate.md).
   The owner, the same day, once he had seen it: "Yes, put them in, but also make the amount and distribution procedural so it's not the same for every gates",
   and "Have a really more overgrown maximum tho": each world's own amount and habit (`forms/src/climbers/creep/habit.rs`), its most a gate buried under it.
   Then: "I think you can tune down the maximum a little bit, the gate now looks a bit too covered at max, chevrons should still see a bit" (they are left clear, `hides_chevron`); "do leaves size vary procedurally/by specie?" and "do these
   creeping plants have different colors too?" (both now each world's own); "Cut leaves by the event horizon shouldn't hang out from nothing or just float" (`cleared`, `borne`); and, seen so, "That looks great!!". Handed over.
2. Patches over the ground of woods, jungles and swamps. The owner, the same day: "those overgrown plants should also show in the normal ground, not only around the gate and DHD, it's a really good looking thing that can be used
   around the biome": the same leaves and colours as at that world's gate, in floors of metres, four flat patches of some fifty triangles (`forms/src/climbers/creep/patch.rs`), laid by `world/rules/creepPlaces.wgsl`, the last kind of
   small thing (63) rather than a herb. Built the same evening; how: the same page, "Over the ground".
3. Timed: 0.9 ms in a jungle as thick with it as there is, nothing where a world has none; handed over on 2026-12-25. Left: the gate's own plants not timed apart.
4. **Coherent, by the year** (2026-12-26). The owner, with two pictures of world 3000: "looks like leaves that fell from trees in autumn"; then "add thin runner stems to the ground patches, and make their outlines less
   round. Just make it coherent, are colored leaves like these realistic? if yes you can keep them but then paybe show the creepers "trunks" more clearly"; "why would red ones be ONLY on the gate tho?"; and "make sure all
   vegetation follows seasons WHEN appropriate and if that specie have seasonal changing traits". What was settled: in the wild a creeper is green, its youngest shoots bronze, wherever it grows; crimson is its autumn, where winters
   are cold (the Virginia creeper, the Boston ivy). So: no kind red all year; an ivy of a cold-winter place sheds its leaves on some worlds, crimson then bare, the same on the ground, at the gate and on the trees
   (`creep/season.rs`), the one most of its trees carry, of those that live there ([part 9](09-the-right-plants.md)); three runners a patch, with a leaf at each joint; mats whose rims run out in lobes.

## The rest of the vegetation and the year

Read through on 2026-12-26, kind by kind. Right as they were: trees, larches, bushes, bracken, ferns, reeds, water lilies, glasswort, mushrooms, climbers on trees, and all their pictures. Mended with step 4: meadows and
steppes, whose grass was as green in winter as in summer (`world/src/sky/seasons.rs` `straw_of`); grasses and soft herbs, of which a third to a half stayed green through a dry season, since they were asked as a tree's leaves are
(`Asks::dies_back`). Left as they are: flowers open at the same share of the year wherever they stand, also where it is as warm all year; a canopy far off shows no blossom.
