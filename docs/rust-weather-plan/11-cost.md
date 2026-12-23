# 11. What it costs, and how it pays its way

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). All of the weather against the frame's budget, from parts [05](05-the-map-and-the-ground.md), [07](07-clouds-drawn.md),
[08](08-wind-rain-snow-and-what-lies.md), [09](09-fog-storms-heat-and-the-gate.md) and [10](10-sound.md). **Every figure for the owner's card is a guess until timed in
the game's window** (2560 × 1440, an RTX 4060 Ti, Direct3D 12), one game at a time (CLAUDE.md).

## The budget, and how little of it is left

**Waiting for "Speed"** (2026-12-23): what a frame has left, and so what the weather may take, is set once the phase "Speed" of
["Finishing the game"](../rust-plan/14-finishing-the-game.md) is done and the new light's first step is timed. The figures of what is left, here and under the table
below, are of 2026-12-22 and are made again then; what the weather asks (the table) stays a guess until timed in the game.

The aim is **10 ms on the card a frame**, the frame's thread 2 ms, sound 5 % of a core, the card's memory under 2.5 GB ([rust-plan 05](../rust-plan/05-fast-and-sound.md)).
**The whole frame is near it already** (part 01): standing at world 3000's gate some 9 ms (the land 4.05, the trees' two drawings 3.6, what stands and the grass
0.8, the sky 0.4, the rest 0.2), so **about 1 ms is left** (**none since 2026-12-23**: a meadow 11.2 ms, a wood 18.4, a jungle 19.8, [timed](../plant-maker-plan/22-what-it-costs.md); the phase "Speed" has to win it back first; (the check of 2026-12-23, [part 18](18-the-check-of-2026-12-23.md))); 1 km up some 2.7 ms left, before the far woods; 37 km up half a millisecond or less; in the woods
at night 9.3 to 10.4 ms, nothing left.

## The weather on the card, by case

| | Fair, broken cumulus | Rain from an overcast | A storm | Flying through cloud | From orbit |
|---|---|---|---|---|---|
| The map, its windows, the ground (part 05) | 0.1 | 0.1 | 0.1 | 0.15 | 0.05 |
| Clouds (part 07) | 1.0 to 1.9 | 0.8 to 1.3 | 1.4 to 2.4 | 1.7 to 3.2 | 0.7 to 1 |
| Wind, rain, snow, what lies (part 08) | 0.1 to 0.2 | 0.5 to 1.3 | 0.7 to 1.7 | 0.1 to 0.2 | 0 |
| Fog, heat, lightning (part 09) | 0.03 to 0.08 | 0.03 to 0.43 | 0.43 to 0.93 | 0.03 | 0 |
| **In all, before what it saves** | **1.2 to 2.3 ms** | **1.4 to 3.1** | **2.6 to 5.1** | **2.0 to 3.6** | **0.8 to 1.1** |

**It does not fit as it stands.** In the open with few trees in view and 1 km up it may (from orbit, to be timed); by the woods, at 37 km and in the woods it does
not, unless it pays its way and the frame grows lighter.

## How it pays its way

- **What it hides is not drawn** (the owner's rule, and its saving): above a thick deck the land under it is not coloured (2.25 ms of the 4.05 standing is
  the land's colour); past where fog, rain, snow, dust or ash let through under 1 %, the land, the woods and what stands are left out. High up and in bad weather,
  where the frame is tightest, this is most of the land's cost.
- **What hides it is not worked out**: under the cloud shell the clouds are marched after the trees' depth, only where the sky shows (in the woods, little of
  it), and stop when the ray is full; no drop falls
  under crowns (the rain's depth picture), only drips.
- **Under a deck the sun's own maps are not needed** (the far one costs some 2 ms a drawing, part 08), nor the trees' second light where no beam falls [a guess,
  not timed: the check of 2026-12-23, 3.3].
- **Amortised over frames**: one ray in four a frame for the far clouds; the shadow, light and sky pictures an eighth a frame; the map a face at a time; the rain's
  depth picture only when the eye has moved.
- **The frame grows lighter**: the Rust plan's 9c brings DLSS (every pixel's cost, the clouds' among them, at a smaller size made sharp again) and the quality
  levels the benches set; the weather's own levels follow them.
- **The cut list** when a view is still over, a last resort (the owner, 2026-12-22: within the aim, "but don't hold back too much as we'll optimize the rest of
  the game too to gain frametime"): parts 07, 08 and 09 say what goes first, the look kept longest; never what changes nothing seen (stopping when full, culling
  by depth and horizon).
- **A quality setting**, Low to Ultra: the far clouds' rays, their sizes, the light volume, the second octave, the drops' and the debris' count, the fog cells, the trees' small
  sway. **A "fewer flashes" setting**, and the weather's effects on the screen (canopy drops, shimmer, shake) under the comfort slider (rust-plan 09).

## Memory on the card

| | |
|---|---|
| The weather map: six pictures, two moments, their levels; the ground's; two windows | some 130 MB (some 55 with the map at 256²) |
| Noise: 128³ and 32³, with their levels | some 10 MB |
| The clouds' own pictures (near, far, their past, depth); the sky with its clouds | some 20 MB |
| Their shadow (1024²) and light (128 × 128 × 32) | some 12 MB |
| Drops: their pool, their picture, the rain's depth picture | some 20 to 40 MB |
| Fog cells and their past | some 20 MB |
| **In all** | **some 210 to 230 MB**, of 2.5 GB |

## On the processor

The table of quantiles some seconds of the cores when a world is made, hidden by the trip; the systems' list a few µs a world-hour; the weather at the eye 10 to
30 µs when asked; the ground near after a jump some 0.1 to 0.3 s, in a job; a bolt and its thunder made on a
worker before they show; the sound 1 to 5 % of a core (part 10). **Nothing of it in the frame's 2 ms but the asking.**

## How it is timed

Each phase times its passes in the game's window, one game at a time (CLAUDE.md): other copies looked for first (their `--who`), timing only once they are
closed, its own named "…, timing" and closed at once after; the card free (`nvidia-smi`). In the views it touches, and writes them on the status page: the standing,
1 km, 37 km and orbit views as now, and **new weather views**: under a storm, in fog at dawn, in heavy rain, in a blizzard, flying through a deck at 300 m, a
descent from orbit through a front, **the woods at night in rain** (the worst). A view over its budget is said before the phase ends, and cut by the list only as a last resort.
