# 18, part 05: more summits (step A8)

Part of [18. Where mountains stand](../18-where-mountains-stand.md). The owner, 2027-01-01, after [Starship Simulator's planets](../../terrain/2.17-how-others-lay-mountains.md#starship-simulators-planets-and-ours-from-as-high-2027-01-01)
seen from 50 km: "Why did we make mountains smaller?", then **"Yes, measure real ranges first, then raise ours"**. Measured the same day ([2.16, up close](../../terrain/2.16-our-mountains-measured.md#up-close-beside-eight-real-ranges)).
**Put on hold by the owner the same evening ("Hold onto it for now, we'll see that later"), a first try measured: [below](#the-first-tries-2027-01-01).** Nothing of it is in the game. For World - Better land. Hours are a guess.

## What the measure changed

**Our high ranges are about as high over their valleys as real ones; what they lack is summits.** Within 10 km the land rises 1,670 to 2,340 m on seven of our windows, 1,700 to 2,870 in five great
ranges. But a 1,000 km² of ours holds 3 to 12 peaks, of theirs 24 to 40: our ridges run long and smooth, with few side ridges and no passes, and shelves lie between them. So the light on them varies less, and from 50 km,
where a pixel is some 100 m wide, they look plain. **So raising `SUMMIT` is not the first thing to do**: it would make the same smooth ridges taller.

## The step

| | What | Done when | Hours |
|---|---|---|---|
| a | **Pictures, once, kept**: from 50 km over the windows of worlds 3000, 2, 10 and 12, over hills and over a plain, the sun 15° and 45° up | Told whether hills and small valleys are missing in quiet land, or only not seen | 1 to 2 |
| b | **Ridges broken into summits and passes, with side ridges**, 2 to 6 km apart, where two streams' heads face each other | 20 peaks and more a 1,000 km² in high young ranges; the light varies by 40 to 60 % (29 to 43 now); mean slopes 18 to 27° (14 to 21 now) | 8 to 16 |
| c | **Height, only where it lacks**: a few belts as great as the Himalaya (2,900 m in 10 km, 27°), old ones left as the Appalachians are (900 m, 12°) | Our windows spread as the eight do | 2 to 4 |
| d | **More of the land rugged**: 15.4 % now, the Earth's 23.1 | The middle one of the seventeen worlds between 18 and 25 % | 3 to 6 |
| e | **Shown to the owner before it is merged**: the same views as in a, beside them | Their yes | 1 to 2 |

**Where**: `rust/world/src/map/valleys.rs` (`summit_over` and its `COUNTRIES`, which vary the summits by 26 and 9 km and by nothing finer; `BEGINS`, `BARED`, `wall_of`) and its twin `summitOver` in `rules/tile.wgsl`; the side valleys,
`spursOf` in `rules/gullies.wgsl`, called by `rules/relief.wgsl`.

**Measured by** `node scripts/mountains/near.mjs --no-earth --to=<folder> --program=<heights.exe>` (4 minutes with the program's build), before and after; (d) by `measure.mjs`.

## The first tries, 2027-01-01

Peaks a 1,000 km², with the share of land in hollows (2.5 % at most on high ranges). Measured alone: the pictures of B and C were not looked at, so how they look is not known.

| Window | As it is | A | B | C |
|---|---|---|---|---|
| World 2 | 9, 0.3 % | 10, 0.4 % | 53, 1.4 % | 51, 1.7 % |
| World 10 | 6, 0.6 % | 16, 2.6 % | 25, 1.3 % | 44, 4.0 % |
| World 114 | 7, 0.7 % | 16, 2.3 % | 38, 2.0 % | 51, 4.4 % |
| World 7 | 12, 0.8 % | 20, 2.0 % | 62, 2.3 % | 67, 3.9 % |
| World 1 | 6, 0.4 % | 7, 0.5 % | 29, 1.5 % | 34, 1.5 % |
| World 12 | 5, 1.9 % | 6, 1.6 % | 11, 2.1 % | 16, 3.0 % |
| World 3000 | 6, 2.1 % | 12, 4.7 % | 22, 4.8 % | 42, 7.8 % |
| World 3000, 22.9 N 40.9 E | 3, 5.3 % | 6, 8.3 % | 4, 6.0 % | 7, 9.3 % |

All three have the side valleys' depth uneven along a slope.

- **A**: crests that rise and fall, every 5.2 and 2.7 km, by half and a quarter of their relief (`tile.wgsl`, after `carvedAt`'s valleys). Few more peaks, and it digs hollows.
- **B**: the side valleys alone, deeper (`relief.wgsl`, `climbed_` 0.7 to 1.1; `SPURS` 1,000 to 1,800 m) and cut on gentler slopes too, up to the crest (`gullies.wgsl`, `spursOf`: `some` and `foot`). **Most of the gain with
  the fewest hollows**: where to go on from, a little less deep (worlds 2 and 7 pass 45 peaks) and none of it where the land is nearly level (world 3000).
- **C**: B with most of A. Too many peaks, too many hollows.
- Not tried: the flat shelves where valley sides reach `summitOver`, made to go on rising gently with their distance from the streams.

The code of C, and the tools that set and measured each: `F:/devWeb/stargate-build/better-land/a8` (`first-tries.patch`, `set.mjs`, `try.sh`); A's beginning is in commit `1467b84ad`. Pictures from 50 km (a): worlds 3000, 2 and 10 alone.

## What must hold

- **Each world by its own numbers** (the owner, 2027-01-01: "world 3000 isn't earth"). The lack is the method's, not the worlds': seven worlds of different gravity, rain and age all hold 5 to 12 peaks, and real ranges, dry or wet,
  young or worn, 23 to 40. So the Earth's figures are a yardstick for the rule, no number to give every world: height goes by the pull (2.7), and how finely a range is cut by its rain, its rock and its age.
- **No old fault back**: land in hollows 2.5 % at most on high ranges (0.3 to 2.1 now, but 5.3 on world 3000 at 22.9 N 40.9 E); no crest that curls into hooks or rings; no more than some 45 peaks a 1,000 km² (53 to 82 before plan 18).
- **Tried already** ([part 03](03-what-was-built.md#ridges-from-the-streams)): a third size of stream stood in teeth on cells of 407 m; small crests on level heights stood as curled lines and rows of cones; side valleys as deep on small
  streams as on great ones stood as knobs in a row. Passes and side ridges belong on slopes and ridges alone.
- **Seen in our windows, to be mended with it if it is near**: small ridges side by side as a comb's teeth over a slope by the sea (world 3000's highest range); a gorge's bed as a string of beads (world 3000, 22.9 N 40.9 E).
- Gates stand level, rivers never climb, a world is made in under 500 ms, a square of land takes a fifth longer at the most, a frame no longer (timed alone).
