# The water, 6: who builds what, the owner's choices, what was left

Part of [the water made anew](../28-water.md). **On 2026-12-30 the owner wished for "realistic waves and simulated water", which settles 1 and 4, and gave it a session of its own (5); 2 and 3 are not answered yet.**

## Who builds what

| | Theirs | What this plan hands them, or waits on |
|---|---|---|
| **The water's steps, WA0 to WA13** | World - Water, a session of its own since 2026-12-30. [The sea as it is seen](../../../rust/docs/systems/the-sea-seen.md) is its page, and `sea.wgsl`, `openSea.wgsl`, `mirrored.wgsl` and the new pass its files | |
| **World - Rivers and lakes** | Beds, banks, the water's heights, falls, lakes' shores and levels, the year's high and low water ([24](../24-rivers-and-lakes.md)); `flow.wgsl`'s speed and way (RW4) | The water reads its heights and its run and draws them: WA3 waited for RW5, built since. A river's white water and ripples stay RW4's until WA3, then are called from the water's pass unchanged. A lake's size, for its waves (WA1): asked of it |
| **World - Weather** | The one wind, its gusts and storms, the rain, what the clouds shade ([rust-weather-plan/08](../../rust-weather-plan/08-wind-rain-snow-and-what-lies.md)) | Its plan lists whitecaps, foam, spray, rain's rings and the surf as readers of that wind: they are built here (WA2, WA7, WA8) and read the wind as it is told, so a storm of the weather's whitens the sea by itself. A swell that comes a day before its storm waits for storms |
| **Game - Rust conversion** | Forms finer than some 50 m by a formula; the ground's kinds and states; the jumper | A beach's own shapes (its berm, its cusps: part 2's figures); the sand wet by the sea (WA7 tells how far up); what a jumper does on and under water (`sim/`: not followed here); spray as things in the air |
| **World - Better land** | The land of the map and its squares | The land between a tide's marks: shore, no plants (WA10) |
| **The sound** | [21](../21-the-sound.md) | Where and how hard the sea breaks (WA7) and the top's height (WA1), in place of its own guess; the sound under water (WA9's other half) |
| **Plants** | [22](../22-how-plants-look.md) | Sea grass, kelp, reeds as things on a bed that is now seen (WA3): the lists exist for the colour (`seaBed`), not as plants |

## The owner's choices

1. **Taken as a yes on 2026-12-30** ("realistic waves"). **The sea moved by its waves near the eye (WA6).** A mesh of some 52,000 points round the eye, under some 1.5 km of height; 12 to 20 hours, 0.1 to 0.3 ms a frame by my guess. You refused moving the land's mesh; this is the sea's alone, and far smaller. Without it the sea stays level: WA3, WA5 and WA7 still give the shallows, the mirror and a surf painted on a level top, but no crest hides another, none rises on a rock, and the run-up is a line that moves, not water that swells. **My advice: yes, after WA3 has been seen**, since a height is the first fault by eye and nothing else gives one.
2. **Tides (WA10).** Each world's are known; the sea would move some 0.3 to 1.7 m through its day on a world like the Earth, more in funnels. It asks the land for a strip of shore between the marks. **My advice: yes, last**: it is what makes a coast feel alive over an hour, and costs no frame time.
3. **How wild may a sea be where one stands?** By the rule a gale's waves are 8 m and a hurricane's over 14. Flown over, as high as the rule says. **My advice**: on foot and near a shore, no cap either, since the shore breaks them 100 m out; say if you would rather a cap.
4. **Since 2026-12-30: simulated near one** ("simulated water", [part 7](07-real-waves-and-simulated-water.md)), by rule far off, never sculpted; and waves that curl over, by a rule of our own, after them ("Yes, add them", WA13). **Breaking waves by rule, not sculpted.** The best-looking surf in games is authored coast by coast over years (part 3). Ours would be rollers of white on a rising top: believable from a beach and from a jumper, never a curling tube. **My advice: by rule**; a curling wave is a thing to make later, if ever, as a model.
5. **Yes, on 2026-12-30. A session for the water.** Fourteen steps, 182 to 300 hours, in files no other session holds but the two named above. **My advice**: one session of its own, begun at WA0 and WA1, which wait on nothing.

## Looked at and left

- **Taken since, on the owner's wish of 2026-12-30** ([part 7](07-real-waves-and-simulated-water.md)): pictures of waves made by an FFT, and water worked out as it runs. They had been left out because such pictures repeat, and because the browser was thought to lack the passes; it has them.
- **Drawing the world twice for a mirror**: [reflections](../../render-tricks/15-reflections.md) ruled it out (our woods are the cost). Looking for the trees from each pixel: 2.2 ms, ruled out by the game's own page.
- **Walking the waves' heights in each pixel** in place of a mesh: several sums of waves a pixel, and still no crest against a rock or the sky.
- **Spray and mist as particles**: the weather's and Game - Rust conversion's; this plan says where and how much.
- **Currents, upwelling, the sea's warmth moving**: the climate map's.
- **Life** (fish, birds over shoals, plankton that glows): another plan.
- **Frozen seas**: [4.9](../../terrain/4.9-sea-ice.md) and the ice's page.
- **Seas that are not water**: none in our worlds today; part 4 says what is left ready.
- **Swimming**: put off by the owner ([backlog 03](../../backlog/03-the-3d-game.md)); part 4 says what is left ready.

## What was not checked

- **Nothing was looked at in the game**: the order of the faults is by reading. WA0 looks first.
- **Every cost is a guess** until WA0 has timed today's views.
- **How fine the land's mesh is near the eye**, and what `sim/` does at the water's top: not read.
- **Figures from memory**, marked [M] in parts 2 and 4: the laws of a wind's waves by its room, the white's share, the run-up, how far one sees under each water, the swell's third. Each is set by pictures in its step.
- **The talks of Horizon Forbidden West, Uncharted 4, Far Cry 5 and Sea of Thieves** were read as abstracts only.
