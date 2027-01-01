# 22. How plants look: at home on the new ground, at no more a frame

Part of [RUST_PLAN](../RUST_PLAN.md). **Researched on 2026-12-24 and agreed by the owner the same day, all five choices as recommended; all of its steps given the owner's word on 2026-12-25 ("you have my go ahead to do it all"): every step is built but PL7, dropped since there is too little to win.** The owner: "Have a high intensity research
on how we can improve our current vegetation's look, to make it more inline with [the Rust game's] new ground details, all while staying cheap enough to be playable". Docs only: nothing was built, run or
timed for it. It builds on [the ground](20-the-ground.md) (its parts 8, 9 and 10), [the plant maker](../PLANT_MAKER_PLAN.md) and [the new light](15-the-new-light.md).

| Part | What it holds |
|---|---|
| [01-the-causes.md](22-how-plants-look/01-the-causes.md) | What thirteen pictures show; the nine causes, ranked by what the eye gains, each with its place in the code; what is right and stays; three things easy to get wrong |
| [02-real-plants.md](22-how-plants-look/02-real-plants.md) | Real leaves, blades and bark in numbers where they exist: what they give back of the light beside soil and sand, light through a leaf, shade inside a plant, how leaves stand, gloss, colours within and between plants, bark; what one sees at a boot, 2 m, 10 m and 100 m |
| [03-the-design.md](22-how-plants-look/03-the-design.md) | How far to go (the first choice); one scale of light; shade inside and at the foot; each plant its own; leaf and bark sheets by the Texture Viewer's way, with their memory; grass and its turn to cards; the outline kept; what the new light does of it and what waits |
| [04-family-by-family.md](22-how-plants-look/04-family-by-family.md) | Grass near, grass cards, bushes, small plants, trees' leaves, bark, far crowns and foot, climbers, cacti, mushrooms, dead wood: what changes, what it replaces, what it costs; which family first |
| [05-what-it-costs.md](22-how-plants-look/05-what-it-costs.md) | What the plants cost today, as timed by others; each piece's cost as a guess; five ways to pay; where "no more than today" may not hold; the five timings to take first |
| [06-steps-risks-choices.md](22-how-plants-look/06-steps-risks-choices.md) | The steps PL1 to PL8 with what the owner sees, done when and hours; the risks; what it changes for other plans; the owner's five choices; what was not found or is unsure |
| [07-on-the-light-and-the-ground.md](22-how-plants-look/07-on-the-light-and-the-ground.md) | **Built on the new light and the ground** (the owner: "make sure this plan build on top of the light plan and ground plan"): what each of the two makes and the plants take; the order of the three; what each is asked for. It holds over the other parts |
| [08-plants-that-creep.md](22-how-plants-look/08-plants-that-creep.md) | Plants that creep over the ground, up the gate and the DHD (PL9); the year in all vegetation |
| [09-the-right-plants.md](22-how-plants-look/09-the-right-plants.md) | Which plants stood where they could not live, twenty points, and what each has become |
| [10-the-gate-s-wear.md](22-how-plants-look/10-the-gate-s-wear.md) | The gate and the DHD greened by the plant that climbs them, mossy, dusty, sandy, frosted, under snow, by their place |
| [11-what-glows-by-night.md](22-how-plants-look/11-what-glows-by-night.md) | Plants that glow by night, of every family (PL10, 2026-12-26 and 27, done): on which worlds, which parts, how bright, their light on the ground; the steps |
| [12-the-ships-wear.md](22-how-plants-look/12-the-ships-wear.md) | The jumper and the Tel'tak sandy, mossy, frosted, under snow, by where each stood; laid and gone in time, each ship its own (done 2026-12-29); marks that never quite go (agreed 2026-12-29) |
| [13-the-leaves-painted.md](22-how-plants-look/13-the-leaves-painted.md) | Leaves as fine as the bark and the ground (PL11, the owner, 2027-01-01): five painted pictures of a leaf's inside, who wears which, the steps |
| [Render tricks, 22](../render-tricks/14-plants-lit-and-detailed.md) | What Crysis, Unreal, SpeedTree and others do for leaves at a low cost, with their formulas; cut-outs and thin things far off; what fails; what was looked for and not found |

How each fact is marked, in every part: **[C]** read in the code that day; **[P]** seen in the pictures; **[R]** a page read, named in the part's sources; **[S]** a search's summary, the page not
opened; **[M]** from memory, a guess. Every hour and every cost not timed is a guess.

## In short

**The plants are flat shapes lit by another rule than the ground, and nothing joins the two.** The new ground has grain and a small shade at every pixel, in quiet colours; a leaf, a blade or a frond is one
tone inside a clean outline, made stronger in colour by terms the ground never gets, perhaps painted lighter than leaves are, and stands on its ground with no shade of its own under it. Mending that needs no new pass and no picture per species:

1. **One scale of light.** Take from the plants what only they have: every colour a tenth stronger at the end, and a yellow-green glow on every sunlit leaf. That mends how strong the colours are, not how bright (1.07 times, by the formulas): if the first step finds the leaves themselves too light beside their ground, what they give back is lowered, as a proposition of its own. Costs nothing in a frame.
2. **Shade worked out once.** How deep a leaf sits in its plant is known when the plant is grown: a number a corner. Where a plant stands, its ground is painted darker in the rings the ground keeps. Costs
   nothing in a frame.
3. **Each plant a little its own.** Sun leaves and shade leaves, a hue for each plant, some leaves worn or dead: numbers.
4. **A little inside each leaf, near.** Ten sheets by the Texture Viewer's way (five of leaves, five of barks: 14 MB), their colour given by the plant, shared by every kind, painted by the rule of the ground's own fallen
   leaves. One read a pixel, within some 10 m. **The one piece that costs**: 0.2 to 0.5 ms where plants fill the view, as a guess.
5. **What may pay for it**: a leaf's outline is worked out by a loop at every pixel today, in three passes; kept as a picture it is one read. Whether that saves a millisecond or nothing is not known: it
   is the first thing to measure.

## The three causes that matter most

| | Cause | In the code | Its mend |
|---|---|---|---|
| 1 | **Nothing inside an outline**: a blade, a leaf, a frond is one tone, with at most a pale line for a rib; no leaf has a relief | `grass/blade_corners.wgsl`; `shrubs.wgsl` `sprayTone_`; `made/flora.wgsl` `paintedFlora` | Sheets (4), a blade's crease by sums |
| 2 | **Lit by another rule, and perhaps painted too light**: a soft wrap, a yellow-green glow, colours a tenth stronger, none of which the ground has. By the formulas that makes plants stronger in colour (a mid green from 0.70 to 0.82) and hardly brighter (1.07 times); where a bush is much brighter than its ground at midday it is likely its own colours, which the first step measures | `world/rules/made/crowns.wgsl` `litLight`, `richer`, one rule and six copies of it; `forms/src/pigment.rs` `MOST` | One scale (1); the leaves less light if measured so |
| 3 | **No shade where a plant stands, little inside it**: the ground darkens against the gate and the stones alone; a bush's heart keeps 0.71 of the sky's light; grass throws no shadow | `made/bulges.wgsl` `gateBy_`, `stonesBy`; `made/flora.wgsl` `crownShade` | Shade kept and painted (2) |

The six others (the grass's turn to cards at 32 m, one colour a plant, bark drawn with lines, edges in steps, no gloss, no mark on the ground) are in [part 1](22-how-plants-look/01-the-causes.md).

## What it would cost a frame

| | Today, timed by others | With this plan, a guess |
|---|---|---|
| Bushes on a heath | 3.6 ms | 3.7 to 3.9; less than today if the outline read pays |
| Leaves in a wet forest | 3.4 ms | 3.5 to 3.6; the same |
| Chest-high grass | 4.1 ms | 4.1 |
| Short grass, a meadow, a desert | 0.3 to 1.1 ms | The same |
| Memory on the card | | 14 MB of sheets, 3 more if the outlines are kept |

**"No more than today" cannot be promised before the first step's five timings.** If the outline read does not pay, the plan keeps sheets nearer (6 m) or to bushes and small plants alone
([part 5](22-how-plants-look/05-what-it-costs.md)).

## The steps

PL1 the measure (4 to 6 hours), PL2 one scale of light, PL3 bushes whole, PL4 grass whole, PL5 trees whole, PL6 the small families, PL7 the outline kept if it pays, PL8 gloss after the new light: **67 to 101
hours**, guesses, in [part 6](22-how-plants-look/06-steps-risks-choices.md). Every look is shown first in the Nature Viewer, today's beside the proposition, on the ground the owner has chosen.
**In the game they come on top of the new light and the ground**: PL2 after the light's L3a, the families after its L5 and the ground's G14, PL8 after the ground's gloss ([part 7](22-how-plants-look/07-on-the-light-and-the-ground.md)). PL1, the measure, comes once the new light is merged (the owner, 2026-12-24).

## The owner's choices

**Settled on 2026-12-24: each as recommended** (the owner: "Yes, all of them, and make sure this plan build on top of the light plan and ground plan").

1. **How far plants go toward the ground's finish.** Recommended: quiet detail, a rib, a fold, a worn edge seen near, the crown still lit as one mass; never as fine as the ground.
2. **The glow, the stronger colours, and how light a leaf is painted.** The first two only plants have. The third is the likely cause of "much brighter"; it is no tint by the ground, but it moves colours already agreed to. Recommended: each seen as a proposition of its own first; my pick is no `richer`, the glow only where the sun is behind a leaf, and leaves less light only by what PL1 measures.
3. **A low sward painted under the blades**, where grass grows. Recommended: yes, as moss under 2 cm was allowed.
4. **Bark by sheets**, in place of the drawn net and outlined patches. Recommended: yes, on pictures.
5. **When.** Recommended: PL1 now, since it only measures (after the new light since, by the owner's word); the rest once the first grounds are chosen.

## What is unsure

What our plants give back of the light beside real ones and beside their ground, and so whether "much brighter" is their own colours (likely, by the formulas; not measured: PL1); every cost; leaf figures from their own papers (behind a wall; what is here is from summaries); what dead grass and bark give
back (not found); whether the plants' programs can read the ground's layers (not read). In full: [part 6](22-how-plants-look/06-steps-risks-choices.md#what-was-not-found-or-is-unsure).

## Where it stands

- 2027-01-01, **PL11 built**, its time still to be measured (the owner: leaves "more inline with trunks, grounds, moss etc, in terms of details and visuals"): [part 13](22-how-plants-look/13-the-leaves-painted.md).
- 2026-12-26, **PL8 built**: the sky's sheen and a soft glint of the sun on the kinds whose leaves are waxed (palms, ivies, evergreen bushes, big leaves), near only, by the rule the ground's own gloss will use
  (`draw/shaders/gloss.wgsl`, over the ground's `mirrored.wgsl`), ahead of G6. A crown's sheen goes by its mass, so that it stays one shape.
- 2026-12-26, **PL7 dropped**: the shader already tests only the four leaves of a spray nearest each point (`sprayOf`), and a picture's read costs 0.1 ms in each of its passes: at most some 0.5 ms in a jungle, nothing elsewhere, for 3 MB.
- 2026-12-26, the owner on the ground's creepers ("looks like leaves that fell from trees in autumn"), on the seasons ("make sure all vegetation follows seasons WHEN appropriate") and on the plants of each biome ("fix all issues the check found"):
  [part 8](22-how-plants-look/08-plants-that-creep.md), step 4, and [part 9](22-how-plants-look/09-the-right-plants.md). With them the peeling bark, which looked like camouflage: smaller flakes, no dark outline, old cracked plates at a trunk's foot.
- 2026-12-24: researched and written by Doc - High Intensity, for Doc - Research and plans to read first.
- 2026-12-24, later: read against the code by Doc - Research and plans. One claim put right: the light rule makes plants stronger in colour, hardly brighter (worked out from the formulas, not measured), so
  "much brighter than the ground" is likely the leaves' own colours, for PL1 to measure. Broad shade under woods is there already; what lacks is shade at one plant's scale.
- 2026-12-25, begun: the owner's go-ahead for the whole of it, one step after the other. What it waited for is there: the new light has the owner's yes (the switch goes as World - New light merges it), G14 and the ground's
  textures are in the game.
- 2026-12-25, **PL2 done**: no stronger colours, the yellow-green glow only where the sun is behind the leaf; leaves painted as light as before, since they give back a real leaf's tenth (PL1). One text for leaves, crowns and far woods (`world/rules/falls/leaves.wgsl`).
- 2026-12-25, **PL3's bushes**: the light left inside kept at each corner, their two tones by it, a tone a leaf, worn tips, a fold and faint veins, the ground darker under them. Two things built otherwise than planned: the inside of a leaf is a **formula, not a
  painted sheet** (14 MB less on the card, nothing to paint as a world is made); the **shade on the ground is laid each frame** from the plant's own pictures seen from above, not in the ground's kept rings, which G14 would have painted (it moves with a
  plant's year, and costs nothing as one walks). Their stems' bark comes with the trees' (PL5), one maker for both.
- 2026-12-25, **PL5's bark built**, for trees and bushes both: five pictures painted as a world is made (ridges, plates, peeling, smooth, strings), chosen and scaled by each species' own numbers; the net of drawn lines and its noises are gone
  (`draw/shaders/bark.wgsl`, `draw/shaders/stones/looks/bark/`). Colours, kinds, rings, dashes, lichen and moss as they were, the moss in the furrows first. The owner on its pictures, 2026-12-25: "Yes, put it in". `world/examples/plants.rs` now also tells
  a trunk of each kind and where to stand before it. The crowns' leaves with it: the bushes' own rule (a tone a leaf, worn tips, veins, a fold half as
  strong), those out in the sun a little paler, those inside deeper (`shrubs.wgsl` `sunned_`), in a tree's own pictures from afar too. The strings' picture is there for dead wood and climbers (PL6).
- 2026-12-25, **PL9's first step built** (the owner: "Yes, start them"): the creeping plant at the gate and the DHD, cut by the gate's first opening ([part 8](22-how-plants-look/08-plants-that-creep.md)); his yes given ("Yes, put them in"), handed over the same day; its second step, the same plants over the ground of woods, jungles and swamps, built that evening.
- 2026-12-25, **PL6 built** (`draw/shaders/folded.wgsl`): climbers' leaves, fronds and big leaves folded, a few thin pale side veins, a climber's leaf in twenty browned; ropes and dead wood in the bark's strings. Looked at close: cacti and mushrooms
  needed nothing (a cap is dark under already), small plants keep their own cut and tone. Next: the time of PL5 and PL6 (`desk --tries --time`, once timings are allowed), which says whether PL7 pays; PL8 waits for the ground's gloss (G6).
- 2026-12-25, **PL4 done**: a blade's foot in its sward's shade, its fold, a hue of its own, the cards by the same rule and their cover kept through their smaller sizes. The turn at 32 m looked at with blades and cards marked in two
  colours, a wood's meadow from the boots, 12 m and 60 m up: no line. The low sward is the ground's own grass (`ground/sward.wgsl`), there since the new grounds; a heath's keeps its colour from 3 m to 60 m up. A crease in the cards' pictures
  was left out: a blade is under a pixel wide where they begin.
- 2026-12-25, **PL1 done**: its costs and what plants give back are in [part 5](22-how-plants-look/05-what-it-costs.md). The next to begin is the bark (PL5, for trees and bushes both), since it gives time back: `grownBark` (`draw/shaders/made/flora.wgsl`), sheets as the ground's.
- PL1 was timed with `desk --tries`, one start of the game with several versions of its shaders, and today's look is shown beside a proposition the same way, in the game's own views: no new part of the Nature Viewer for it.
- 2026-12-24, agreed: all five choices, and that it be built on top of the light and the ground: [part 7](22-how-plants-look/07-on-the-light-and-the-ground.md), its row in [RUST_PLANS](../RUST_PLANS.md), its steps named PL1 to PL8 (they were V1 to V8, names "Speed" has already).
