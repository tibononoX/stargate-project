# 22, part 11: what glows by night (PL10)

Part of [How plants look](../22-how-plants-look.md). Begun on 2026-12-26 by World - Plant generator. It takes in the glowing trees of [Trees from a seed](../../seeded-trees-plan/03-colours-glow-and-names.md), "Lights", whose rules on what glows, where, when and in which colour hold here for every plant.

## The owner's words

2026-12-26: "Actually you can start the work on glowing plants in general, I like the idea of have some glowing creeping plants, trees etc at night".

The same evening: "And ofc glowing plants should be by seed": so it is, all of it: which worlds, which kinds, which part, how bright, the hue.

## What it is to be

- **On some worlds, some of the plants.** Most worlds have none. Where some do, it is one kind or two; on a few, most of what grows. A world of a strange life ([alien life](../../flora/19-alien-life.md)) always has some. Likelier where it is wet and closed over (jungles, swamps, rainforests), where nights are long, where one side never sees its sun; hardly in dry open lands. All by the world's seed.
- **One hue a world**: green the most often, then blue-green, yellow-green, blue; violet, red or amber on a strange world alone. Each kind a little to one side of it.
- **A part of the plant, never the whole.** By what it is: small lights among a tree's leaves; the cracks of the bark at its foot and on its roots, where the wood rots; the ends of what hangs from it; the veins of what creeps, on the ground, up the gate and its DHD; a bush's berries and flowers; a fern's ribs; the tips of a moss; a mushroom's gills, and a little of its cap.
- **By night**: each plant lights up at its own moment of the dusk, and goes out so at dawn. Never a flicker, never a pulse. What has lost its leaves has none on them, and snow hides what it lies on.
- **As bright as it is, by day too**: told in cd/m² (0.1 to 0.9 at the brightest points), so that the sun drowns it, a full moon leaves some of it, and a night without a moon shows it all. The same measure as all other light ([the new light](../15-the-new-light.md)).
- **It lights what is near**: its ground, the leaves round it, whoever walks there, as far as so little light goes, some metres. No hard shadow.
- **Seen from afar**: a lit grove shows as far as its trees are drawn.

## How

| What | Where | How |
|---|---|---|
| Which worlds, which kinds, their hue and how bright | `world/src/numbers/glows.rs` | A draw of the world's seed against how wet, closed and long in the night it is; then a draw a kind |
| Told the card | Each kind's own numbers, two that were free (`u_shares` z, w) | Which parts and how bright; the hue, in one number |
| Drawn near | `draw/shaders/glowed.wgsl` and `glowed_near.wgsl`, called by the trees' and the plants' pixels | Light added to what falls on it, before the air |
| Drawn far | A tree's pictures and its dot, a small thing's picture | Its mean, a kind's own number; lights apart while a pixel is finer than they are |
| Its light on what is near | The small lamps' shared list (`sim/src/lamps.rs`), at most 128; told by `desk/src/glowing.rs` | The nearest trees one by one, small things by patches of 3 m; each fades in as one comes nearer. Told five times as strong as so little light is (`FALLS`), or a lit wood lit its ground less than the stars do |

No world without any pays for it but a number read a pixel.

## The steps

| Step | What | Done when | Where it is |
|---|---|---|---|
| G1 | Which worlds and kinds, by seed | A count over a few hundred worlds: how many glow, how many kinds each | Done: of worlds 1 to 400 about a third glow, the strange ones with them; of the ordinary ones that do, most have one kind to three (`world/examples/glows.rs`) |
| G2 | Near: trees, creepers, bushes, small plants, mushrooms | Looked at by night in an open copy | Done, 2026-12-26: trees and creepers (331, 191, 24), mushrooms (338) |
| G3 | Far: pictures and dots | The same grove from 20 m and from 500 m, as bright | Done: from 45 m and 400 m up, by eye |
| G4 | Its light on the ground and on who walks there | Looked at; timed alone, on a world with much of it, against none | Done; timed alone on 2026-12-27: some 1.1 ms a frame on foot on a world full of it, 0.4 from above, next to none where none glows |
| G5 | The owner's look | A few pictures shown before it goes in | Done, 2026-12-27: "Put them in" |
