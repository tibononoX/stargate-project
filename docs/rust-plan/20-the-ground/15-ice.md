# The ground, 15: ice

Part of [the ground](../20-the-ground.md). **Asked for and begun on 2026-12-24**, by Game - Rust conversion. The owner, on the pictures of every ground and of a glacier from 3 km up: "Ice can get some improvements".
It brings G7's ice forward. Marks: [C] read in the code; [M] from memory, a guess.

## What there is today

- **One white everywhere**: a glacier, an ice sheet and the snow on a peak are all `u_snow`, flat, from a boot's height to space [C: `made/ground` `nearGround`, `made/globe` `groundAt`, `farLand`]. A lake's ice alone is blue-grey.
- **No ground of its own**: under one's feet, ice is painted as snow [C: `gSnow`].
- **A glacier's tongue is known**: how far inside its edge a place is, how far up its tongue [C: `rules/glaciers.wgsl`]. None of it reaches its colour.
- **Its tongue has snow on it all year**: it is held at -8 °C so that nothing grows there, so summer never bares it [C: `glacierKeeps`].

## What real ice has [M]

| Seen from | What tells it is ice |
|---|---|
| **The air** | White above its snow line, **bare and blue-grey below it** in summer. **Dark bands of stones along it**, that follow its bends; stones heaped down both its sides and over its snout. **Crevasses across it**, in sets, where it steepens. Dust in long streaks |
| **A walk** | A pale crumbling crust, small dark holes where dust has melted in, old cracks healed as straight blue bands flush with the ice. Where the wind has swept it: clear, deep blue, white cracks standing in it, clouds of bubbles |

## How

- **How bare it is, and how far across**, told with the land's points in the place of the water that is not there: its ice's water is said 60 to 64 m under it (60 as today, up to 64 at its snout), and its salt's number says how far across its
  tongue a place is, from side to side. No number more is kept, nothing more read [C: `waterPacked`].
- **One rule of its colour, `iceSeen_`** (`world/rules/ice.wgsl`), asked wherever ice was `u_snow`: its snow, its bare ice, its bands of stones, its crevasses, its dust. Each part fades to its mean as it gets
  smaller than a pixel, so near and far agree, and what the globe is painted by from space is that mean.
- **Crevasses run across the way the ice falls**, by its slope, their pieces held to the ground and never drawn as one long curve. **They are blue, flush, soft-edged**: a dark hole painted flat would be seen for what it is under one's feet.
- **A tongue bares in summer**: its snow is asked of the warmth its place would have without it. In winter it is white again.
- **A ground of its own in the Texture Viewer**, "Ice", two propositions: **A**, weathered; **B**, clear and wind-swept. In the game (T4) it is a kind of its own, two layers more (1.4 MB each).
- **No wavy bands** (the look rules): the real ones' curved stripes across a tongue are left out.

## The steps

| Step | What it brings | State |
|---|---|---|
| **I1. Its ground** | "Ice" in the Texture Viewer, A and B | Begun, 2026-12-24 |
| **I2. From the air** | A tongue bare in summer, its bands, its crevasses, its dust; an ice sheet's snow with soft drifts | Begun, 2026-12-24 |
| **I3. Pictures** | A glacier from 9 km, 3 km, 300 m and on foot, before and after; both grounds at a boot and standing | The owner's word before anything goes in the game |
| **I4. In the game** | Its ground with T4, grit on it as stones laid on ice (part 10) | Waits for I3 |

**Not in it**: the sea's ice and a frozen lake's, a glacier's hollows cut in its mesh, melt pools (the weather's).
