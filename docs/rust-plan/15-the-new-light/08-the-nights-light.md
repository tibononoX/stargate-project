# 15, part 08: the night's light

Part of [the new light](../15-the-new-light.md). Planned on 2026-12-26 by World - New light, from the code read, nothing run. **Waits for the owner's word on how far it goes.**

## The owner's words

2026-12-26, of world 128 under its northern lights (ticket 171's picture), passed on by Debug - Tickets: "it's the aurora borealis lighting up the ground, I asked for it but this is too strong and looks bad. What I meant is that basically, the sky
should light up the ground realistically, as planetshine would etc"; "Maybe that's a full rework to plan tho, not just a ltitle bugfix". This takes the place of the land "plainly green" of [part 07](07-the-last-steps.md), "The northern lights".
The standing rule is the same: no light comes from nowhere ([LOOK_RULES](../../LOOK_RULES.md)); "I just want REALISTIC light behavior".

## What is wrong

- **The land has the northern lights twice.** Once in their true amount, among the moons', the giant's and the planets' (`Sky::lights`, `LightOf::Aurora`, `world/src/sky/hour.rs`): what the owner asks for was there, though told by the gate's own
  place for the whole planet. Then again since 2026-12-25 (`world/src/sky/northern.rs`), `STRONGER` 13 times `CAST` 91.5, some 1,190 times what they are, held only by `RICHEST`: a great display gives some 0.1 lux, as a weak full moon.
- **They have an eye of their own.** `COLOURS` tells the night sight (`rodded`) that there is light enough to see all colours, so the whole land is one green; under a moon as bright the eye would see it nearly grey.
- **They light evenly from all round**, added to the sky's own light, whichever side of the sky they stand in: the gate's stone is lit where it faces away from them, and nothing is shaded.
- **Not checked yet**: whether the night's other lights are in their true amounts beside each other. The code has them so; nobody has measured them side by side on the ground.

## What it is to be

One rule: **what is seen in the sky is what falls on the ground**, for each thing in it alike, seen by one eye.

- Their light on the land is that of the curtains as the picture shows them, no more: one number for both (`STRONGER`), no `CAST`. A quiet display leaves the land dark; a great one overhead lights it as a full moon or a few would, a faint tint on snow and pale stone.
- By place, as now (`northernOn_`): under their ring, none far from it; once, not twice.
- From their side of the sky, soft: what faces them is lit, what faces away less, no sharp shadow.
- One night sight for all: colours come back by how much light there truly is.

## The steps

| Step | What | Done when |
|---|---|---|
| N1 | The northern lights' light on the land brought down to what the sky shows: `CAST` and `COLOURS` out, the double count out | World 128's view, a quiet and a great display, on grass, stone and snow, and from orbit: the land dark or faintly tinted, never brighter than the sky over it. Shown before and after |
| N2 | The night's lights measured one beside the other on level ground, lux: the stars with the airglow, a new and a full moon, a giant, a planet near, a quiet and a great display; each beside the published figure. What is off is put right | A table here, a test that holds it |
| N3 | The side they come from: the northern lights and a wide giant light by where they stand, softly | The gate seen from both sides under each; the cost timed |
| N4 | Thick cloud keeps back as much of each of them, by one rule; the same from orbit | A clear night and an overcast one, side by side |
| N5 | Six nights looked at together: stars alone, a full moon, a giant, a quiet and a great display, snow under each | The owner's yes |

N1 stands alone and can go into the game first. N2 to N5 are the rework. What N1 needs: `world/src/sky/northern.rs` (`beat`, `give`), `u_auroraLand` (`world/rules/made/blocks.wgsl`; read in `rodded` and at the end of the land's light, `made/globe.wgsl`),
`Sky::lights` (`hour.rs`), the eye's meter (`eye.rs`, `metered`: it counts the true light, not the light as shown). The world to try it on: 128 at 41.854936,-137.330943, 21 h, `--now=1797289248000`.
