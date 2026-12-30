# 15, part 10. The range of light

A part of [15, the new light](../15-the-new-light.md): the brightest and the darkest of one view held nearer to each other, in the whole game. **Begun on 2026-12-29**, World - New light.

## The owner's words

- 2026-12-28, to Game - 3D design: "It only changes based on where you are, not on where you look, which is an issue"; "it's how the rest of the game should behave too, eye adapating to what's on screen, not where you stand".
- 2026-12-29: "earlier in orbit I could see the sun's glare through the tel'tak, I dunno if it happens on the jumper as well".
- 2026-12-29, once told what the eye goes by: "Build it, but it needs to be balanced and still look good. The current way it works looks great, except maybe the transition from night side of a planet to light side in
  space/orbit, as the sun washes out everything. But on the ground it looks right, it's really just in the ships that it still looks off"; "Or maybe we're just trying to have too much brightness range simulated? Can't we
  "clamp" is so that the brightest isn't as far to the darkest?"; "But is we squeeze the range, shouldn't we do it for the whole game?"

The newer words settle the older: the ground looks right and stays so. The eye is not made to read the picture everywhere; the range is squeezed, by one rule, everywhere.

## What the eye goes by (read in the code, 2026-12-29)

`world/src/sky/eye.rs` `Sky::wanted`: half the sky's whole mean, half the land's light as in the open, a hundredth of the sun, whichever way one looks; in a ship, `Room`, by where the head is in the cabin; the way one
looks counts for the sun's glare in space alone. One opening for the whole picture: a cabin at 300 lux and snow in the sun, some hundred times that, cannot both be shown by it.

## The steps

| Step | What | State |
|---|---|---|
| E1 | Both faults seen and told in figures: the ships' seats and their backs, day and night; the way from night to day in orbit; the ground beside them | Done, 2026-12-29 |
| E2 | **The squeeze**, in the pass that gives the light to the screen: a broad part of the view far brighter than the eye is set for is brought down toward the rest, its detail and its colours kept | Written (`draw/shaders/squeeze.wgsl`), its numbers settled in three rounds of pictures: past 1.2 of the eye's white, sharply, 0.65 of a stop at the most. On foot and from both seats nothing is seen to change; from the ships' backs the snow outside is a little less white |
| E3 | The ships' eye by what is in view (Game - 3D design's `in_view.rs`, in the game since 645d46e8d), looked at with the squeeze; night to day in orbit | Seen 2026-12-29, by day, squeeze on and off side by side: the open gate from two places, and by night; both ships from their backs in the jungle: no difference seen; the ships by night and by day in orbit, and night to day over the land from 400 km, with part 11's sun: nothing washed out. Done |
| E5 | **The sun's glare through a ship's walls in orbit**: what stands before a sun was counted only down to the level, though from 400 km the world's edge lies some 20 degrees under it: between the two the glare stayed as strong as last seen (`world/src/moment/mod.rs` `looked_for`). A sun out of the window is not counted either, so when the ship turned meanwhile the last count stood: aboard, it glares now by whether a way out is before it or a wall (`desk/src/jumpered.rs` `suns_behind_walls`, `sim::aboard::in_view::along`) | Written, and looked at in orbit from both seats and both backs, 2026-12-29, one spot each: no glare through either hull |
| E4 | Before and after, ground, ships, orbit; its cost; the owner's yes on the look | Its cost, 2026-12-29, six views alone with and without: none to be measured. By day on foot under 0.1 of 255 apart (`desk/tests/light.rs`); round a low sun the sky a little less white. Shown to the owner, before and after. Done: the owner's yes, 2026-12-30 ("Yes, put it in") |

## The sun out of the window (E5, what World - Suns read in the code, 2026-12-29)

- `SunSeen::ask` asks while the disc's middle is in the window; `back` writes only what was asked. The share begins at 1.0 (`SunSeen::new`; `back.sun_seen` none), and goes over from world to world (`desk/src/switching.rs`).
- The glare is whole to 50 degrees from where one looks, none from 70 (`Seen::glare_in_view`): so it goes on out of the window.
- To keep: a sun just out of the window in open sky still glares in from the side; `sun_seen[0]` also closes the eye in space, so it may not jump; each reading is taken whole (2611d6ecf, 9e2654b7b); the points stay after the
  open gate's water (800def1b7).
- A trap: with its middle near the window's edge up to half its points are clipped, and count as hidden.
- To tell the causes apart: the sun hidden by a wall while in the window (glare there: the wall is not in the depth); then out of it (the old count); then a copy opened with the sun behind a wall from the first (the 1.0).

## What must hold

- The ground's ordinary views stay as they are: under the squeeze's own beginning nothing changes at all.
- Nothing dark is lifted: a night, a cave stay as dark as they are.
- The event horizon keeps its colour; the lamps, the chevrons, the sun's disc and its glints their strength (small bright things are not squeezed).
- No halo round an edge between bright and dark; nothing flickers.
- By a windshield the land outside does not go white with the HUD, the engine or the mode; the Tel'tak's rooms seen from the back stay as they are.
