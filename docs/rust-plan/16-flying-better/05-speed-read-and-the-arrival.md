# 16, part 5: speed that is read, and the arrival, step by step

Part of [16. Flying better](../16-flying-better.md), its phase 3, right after [the feel of speed](04-the-feel-of-speed.md) and before the outside camera (2026-12-24). Not begun. The ideas: [part 2](02-the-ideas.md#speeds-and-the-arrival). Every figure is a first guess.

## What there is to build on

- **The rules of space**: `rust/sim/src/space.rs` (`WELL_TIME` 7 s, `AWAY` 5, `most_at`: the most allowed and **who holds one back**, `cruised`: how speed grows and falls); near a world, `rust/sim/src/drive.rs`
  (`space_most`, `space_share`: space mode comes in over the height of the air's top once more).
- **The throttle**: a setting that stays where it is left (`rust/sim/src/binds.rs`, `Throttle`), its whole way in 3 s by the keys, set at once by a device's lever.
- **The first tab** tells the mode and the throttle in figures (`rust/desk/src/hud_edge.rs`, `tab_words`), the second the speed and the height.
- **The time to a destination is there, and says little** (`rust/desk/src/hud_places.rs`, `destination`): the distance over the speed. On the way in the speed falls as the distance does, so by the rules above it reads the same 7 s or so for most of the last minute.

## The steps

| | Step | What it does | Ends when | Time |
|---|---|---|---|---|
| 1 | **A true time left** | A pure rule in `sim`: it goes down the way in thought by the same rules as the flight (what is allowed there, how speed grows), in some 40 steps, each a share of what is left; four times a second, counted down between. In open space, near a world, and to a gate | flown from planet to planet, the time told at half way is right within a tenth, and always goes down | 1 h |
| 2 | **The way in** | `WELL_TIME` 7 to 5 s: a full throttle is quicker, three quarters is the old calm (6.7 s). The guard over the ground is not touched. A notch at three quarters: the keys stop there until pressed again, the bar shows it; a device's lever passes through | the last hundredth of a trip of 1 AU in some 37 s in place of 52; full throttle into a planet never strikes it | 1 h |
| 3 | **One bar** | In the first tab, in place of "THR" and its figure: how much of the most allowed here one goes, the throttle's own mark on it, the notch, and who holds one back ("Sun") at its end. The time left large, the speed small, in the second tab when a target is kept. The height as it is | read at a glance by the owner; nothing wider than the tabs were | 1 h |
| 4 | **From the ground to space** | On the height's side, a short scale: the air's end, where space mode takes over, one's own mark between, seen before they are met; gone in hover and far out | climbing, one says beforehand when the mode will change | 30 min |
| 5 | **It brings itself in** | With a target kept and the nose within 10° of it, the stick left alone for 2 s: "BRINGING IN" in the tab, and it goes there, slows, comes over it, levels and hovers 30 m up beside a gate, or 100 km over a world with no place picked. It only gives what a hand would (`Ask`, the throttle), so every guard holds | from orbit, a gate picked, no hand: hovering by it, upright, on worlds 3000 and one with mountains | 1 to 2 h |
| 6 | **Turning about** | What is allowed changes five times between towards a body and away from it. Measured in the open game first: how hard the speed changes in a fast half turn. If it is felt, `cruised`'s fall takes 2 s in place of 1 there | no lurch in a half turn at 0.3 AU | 30 min |

In all some 5 to 6 h. Steps 1 to 3 are worth having alone.

## What must hold

- **Any touch gives the hand back** at once, from the state it is in: stick, throttle, mode, or the target let go. It never begins while hovering, nor landing by itself: setting down is the player's.
- **It never surprises**: the words come with the first movement; a way to turn it off in the settings, on by default, its "?" text with it.
- **A way that is blocked**: a body or a mountain between is flown round or over; not sure of the way, it stops, hovers and says so. The rule against striking a world (`kept_out`, `guard_of`) is not touched.
- **A knowing break with the web game**: `the_space_rules_are_today_s` (`rust/sim/tests/space.rs`) holds these rules to today's answers. Those of the 7 s are let go in the same commit and said so in the page ([leaving today's game](../../../rust/docs/recipes/leaving-todays-game.md)); the rest stay held.
- **The 2D game and the web's Play in 3D are not touched.**
- **Its cost**: the time left under 0.05 ms, four times a second; no memory asked a frame.

## How it is tried

By orders, one open copy: a trip from one planet to the next and down to a gate, once by hand at full throttle, once at three quarters, once with the hand off. Each trip's times written down beside those of [part 1](01-what-was-found.md).
