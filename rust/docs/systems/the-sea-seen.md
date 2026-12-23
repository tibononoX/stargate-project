# The sea as it is seen

## Job

What light the sea, a lake and a river send to the eye: the sky and the star off a surface of waves, the same at every height, from standing by it to orbit.
**Not its job**: where the water stands and how deep its colour is ([its plates and its sea](plates-and-sea.md), [water and rivers](water-and-rivers.md), [the land on the card](the-land-on-the-card.md)); water that moves, foam, its shore's surf (not made); swimming, and its sounds under water (not made).

## Owns

- `world/rules/sea.wgsl`
- `world/rules/openSea.wgsl`

**Door**: `seaWaved` (the water's own colour, how much of it is open water, the way up there, the way looked, the star's, a pixel's width, a lake or the sea, the sky's light and the star's; out: what is seen), called by `litBy` for the sea and by the near land's shaders for lakes and rivers. `openSea` (a way, its place, a pixel's width, its map and its water there; out: its colour, how much is open water), for a pixel with nothing but sea in it; `seaLies`, the same colour for the coasts of `groundAt`: one sea, not two.

Door sum: `4fd0bfc1`

## In and out

In: `u_seaWaves` (`world/src/moment/under.rs`): the eye's place in the square its waves come round in (2,048 m) and the clock in their time (600 s), so that no wave is told a large number. Out: linear light, before the air and the eye's curve.

## How it is built

- Each wave is one thing at three sizes (after Bruneton, Neyret and Holzschuch, 2010, without their moved mesh): wider than a pixel it leans the surface; narrower, its slopes go into how rough the pixel is; from orbit all of them have. The light is the same at every height: only which half has it changes.
- Seventeen sizes of waves half an octave apart from 90 m down, two a size, crossing; the longest as long as its wind can raise. They come in groups: where a size runs high, and how far its crests fall behind, are two soft fields (`groupsAt`; no whole number divided in it: a card does that so slowly that it was half of what the waves cost). Without them the waves wove a regular cloth over the sea.
- The wind by its belts, 4, 6 and 10 m/s (`windOver`), a lake's 0.45 of it. How far its slopes spread by it as Cox and Munk measured in 1954: 0.003 + 0.00512 a m/s.
- What is given back: the sky the surface leans to by a rough sea's own share (Fresnel's), the star's light spread over the slopes not told one by one.

- **Wet ground** (`wetShine`; rust-plan/13, N6) is water too, thin on its grains: a share of the sky by its slant and the star spread as wide as it is rough (closer the wetter), laid over its colour, which is darker for being wet. It was given as more light on the ground's own colour, a paler patch rather than a gloss.
- **From under it** (the owner, 2026-12-23: "so that underwater land can be seen too"): once the eye is under the water's top where it is (`Under::wet`; `u_seaWaves`'s last number, how deep, m), the
  land is drawn by its bed, each point lowered by the depth it keeps of its water and its slopes the bed's own (`drowned`, `bedUnder` in the land's made shaders, laid there by `tools/today/lean.mjs`), with
  no water over it, and what is seen goes through the water last of all (`throughWater`, `pass/smooth.wgsl`): each colour lost by its way, red first, the light lost on its way down too, the
  water's own light added; its surface from below is the sky in a round window 41 degrees off the level and steeper, the water's own dark beside it. The star's glare is left out there.
- With the old look (`--old-look`) none of it: the glint as it was.

- **By itself where nothing else shows** (`openSea`, drawn by [the land's](land.md) tiles of open sea): its floor's relief, the dearest part, is worked out only where it is seen or could tell of
  ice: neither from a kilometre down in warm water.

## What is modular

A wind: `windOver`. More or fewer sizes of waves: `SEA_WAVES_`, `SEA_LONGEST_`, their table `SEA_TOLD_`, how much of the slopes they hold `SEA_HELD_`.

## What must hold

- Warm water is open at one's feet, where the ground is read from its rings, as further off: `a_warm_river_is_no_ice_at_one_s_feet`.
- The eye's place and the clock come round where the waves do: `the_sea_s_waves_come_round_where_the_eye_does`.
- The table of its waves is their rule's: `the_waves_told_are_those_of_their_rule`.
- From 40 m, 4 km and 20 km up the star's path lies on it and the sea beside is the sky's, never black: `the_open_sea_gives_back_its_star_and_its_sky`.

No weave, no rings, no contour lines in its waves at any height, and frozen water left as ice: looked at, no test.

## Why so

A dead calm mirror with one hard spot stood under 20 km, black where no star was; from orbit the rough sea's glint. The two met at a switch.

## Cost

The land's colour, ms a frame, 2560 by 1440, RTX 4060 Ti, 2026-12-23: over open sea from 1 km up 6.1, where it was 24.5 just before its own small program (both timed one after the other, the editor open beside; its land and its planet were worked out under it at each pixel); most of what is left is its waves. Standing at a river's bank they are 2.5 of 9.7, their numbers read from a table. The eye under water costs nothing over it (the bank 9.8 with it or without); from 3 m under the sea over its shelf 11.8, 68 frames a second.

## State

Works: the owner's "make sea look realistic too (not full water work ye)" (2026-12-21). The surface is flat, only lit as waves: from under some 3 m of height it shows at the water's edge. From over it the bed shows through the shallows' colour alone; from under it no wave is seen, the bed has no plants of its own, and steps sound as on dry ground.
