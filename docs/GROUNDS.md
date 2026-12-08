# The grounds

Every type of ground there is under a boot today, what each is and how it behaves, and what the rest of the code knows of
the ground. Written for the procedural generation's rework (the owner, 2026-12-07: "document all the types of ground you made
as it'll help with procedural gen rework later on").

- **In the code today**: the next four sections. `web/test/foley.test.ts` fails if a ground is missing from this file.
- **Proposals for the rework**: the sections marked so. Nothing uses them yet. The rework's plan: docs/GROUND_PLAN.md (not started).

Where it lives: the surfaces are `SURFACES` in `web/src/lib/character/cues.ts`; what wet and cold make of them is `underfoot` in
`web/src/lib/ambience/foley.ts`, with their loudness (`GROUND_DB`); how each sounds is `GROUNDS` in
`web/src/lib/ambience/foleySounds.ts`. To hear them: the sound tester's Character tab (`web/sound.html`).

## The twenty surfaces

What a place can say its ground is. "Loud" is a walk's step against one on packed earth, as the ear weighs it.

| Surface | What it is | Under a boot | Loud |
|---|---|---|---|
| `sand` | Dry loose sand | Hardly a blow; grains sliding out, an airy hiss | -4 dB |
| `soil` | Packed bare earth | A dull thud, a few crumbs | 0 |
| `grass` | Living turf | A soft thud, blades swishing aside, a stem snapping | -2 |
| `leaves` | Dry leaf litter | Sharp crackles, leaves torn and settling back | +3 |
| `moss` | Moss, soft low growth | All but silent: a deep soft press | -7 |
| `mud` | Wet mud | A flat smack, air squeezed out; the boot sucked as it leaves | +1 |
| `gravel` | Loose stones | Stones turning over and knocking, a coarse crunch | +4 |
| `rock` | Bare rock, grit on it | A short dull tock, grit under the sole | +1.5 |
| `ash` | Volcanic ash and cinders | A puff of powder, light glassy clinkers crushed | -3 |
| `salt` | A dry salt crust | It holds, then breaks in plates and crumbles | +2.5 |
| `crystal` | Crystal, glass, shards | Glass-hard, chips ringing as they scatter | +3 |
| `snow` | Lying snow | Near freezing a deep soft crump (below: frost and thaw) | 0 |
| `ice` | Hard ice, a little frost on it | A tight high knock, frost crushed, now and then a hair crack | +2 |
| `puddle` | Water to the ankle | The slap, small bubbles, the spray falling back | +3.5 |
| `slab` | A platform's thick stone | Deep, dense and clean | +1 |
| `concrete` | The SGC's painted floor | Tighter and higher than stone; a sole squeaks as it turns | +2 |
| `grating` | The SGC's ramp | It rings and clatters, the hollow deck under it booms | +4.5 |
| `steel` | Plates, rails, treads | A shorter, brighter clang | +3.5 |
| `gate` | The stargate itself | Tonnes of it: a dead knock, a faint low note far down | +2 |
| `seabed` | The sea's floor | A soft thump, the sand heaved up and slowly falling | 0 |

## The five that wet and cold make

No place asks for these: they come from a surface above, its wetness (0 to 1) and the warmth.

| Material | What it is | From | Loud |
|---|---|---|---|
| `dampSand` | Wet sand: firm, a short dull crunch | wet `sand`, wet `ash` | -2 dB |
| `wetLeaves` | Soaked litter: dull pats, no crackle | wet `leaves` | -1 |
| `slush` | Melting snow or brine: squashed, watery | `snow` in a thaw, wet `salt` | +1 |
| `film` | A thin film of water: a spit, the sole peeling off | laid over a wet hard ground | 0 |
| `coldSnow` | Snow in a hard frost: a dry creak climbing under the weight | `snow` in the cold | +2 |

## What wet and cold do

Two materials at most sound at once, each by its share.

| Surface | As it gets wet |
|---|---|
| `sand` | Turns into `dampSand` |
| `ash` | Mostly `dampSand` |
| `leaves` | Turn into `wetLeaves` |
| `soil` | `mud` comes in from about 0.45, mostly mud by 0.85 |
| `moss` | A little `mud` from about 0.45: it squelches |
| `grass`, `gravel` | Themselves, some `film` over them |
| `salt` | Softens under `slush` (brine) |
| `rock`, `slab`, `concrete`, `grating`, `steel`, `gate`, `crystal`, `ice` | Themselves, more `film` over them |
| `mud`, `puddle`, `seabed` | No change |

Snow follows the air at the gate:
- colder than about -5 °C it starts to creak (`coldSnow`), all of it by -14 °C;
- between about -5 °C and freezing it packs (`snow`);
- from about 0 °C up, or once it is wet, it is `slush`, all of it by 2.5 °C.

## What else the code knows of the ground

Each was made for one need, so they overlap. The rework could make them one.

| What | Where | Its values |
|---|---|---|
| What the rain falls on | `lib/ambience/world.ts` `groundOf`, by biome and look | shares of leaves, hard, water, soft |
| What hail falls on | `lib/ambience/textures.ts` `HailSurface` | hard, soft, leaves, water |
| What covers the near land | `lib/ambience/world.ts` `coverOf` | shares of leaves, needles, grass, open ground |
| What grows round the gate | `lib/ambience/world.ts` `plantsOf` | 15 kinds of plants and how much of each |
| The land to the wind | `lib/ambience/world.ts` `reliefOf` | how rough, how hollow, how many edges |
| What the wind lifts | `SoundWorld.grains` | sand or snow |
| The far land's cover | `packages/shared/src/palette.ts` `landCover` | forest, grass, soil, rock, snow; each echoes thunder its own way (`REFLECT`) |
| The bedrock | `packages/shared/src/environment.ts` `rockOf` | granite, basalt, sandstone, limestone, slate, quartz |
| What lies on the ground now | `packages/shared/src/ground.ts` `groundWetness` | wet, puddles, ice, snow, hail, flood, 0 to 1 each |
| Patches drawn on the near ground | `lib/mount.ts` `patches`, `lib/groundCover.ts` `Soil` | a colour and a share: what they are made of is not said |
| Its hollows and rises | `lib/puddles.ts` | heights, filled with water from the lowest |
| What the character walks on | `lib/character/ground.ts` | heights, steps, edges: shape only |

The patches drawn on the near ground are the gap that matters: the scene draws moss, lichen, silt or bare earth as colours, so nothing can tell
what is under a given point.

(`lib/` is `web/src/lib/`.)

## Proposal: which grounds each biome has

The code gives each biome and look one surface, the same all over (`lib/character/surfaces.ts` `groundKind`, since 2026-12-07); nothing has
patches yet. This is drawn up from what the scenes show round the gate. "Mostly" is the
ground between things, "in patches" what breaks it up. Everywhere: `puddle` where water stands, `snow` where it lies, `ice` where
a puddle has frozen, `slab` on a platform.

| Biome | Look | Mostly | In patches |
|---|---|---|---|
| Desert | sand sea | `sand` | `gravel` |
| | canyon country | `sand` | `rock`, `gravel` |
| Forest | summer, spring | `soil` | `moss`, `leaves`, `grass` |
| | autumn | `leaves` | `soil`, `moss` |
| | winter | `leaves` under `snow` | `soil` |
| Jungle | lowland, cloud forest | `soil` (nearly always wet) | `leaves`, `moss`, `mud` |
| Grassland | grass, flowers | `grass` | `soil` |
| Ice | glaciers | `snow` | `ice`, `rock` |
| | frozen sea | `ice` | `snow` |
| Beach | tropical shore | `sand`, wet by the waves | `gravel` (shells, pebbles) |
| | cliffed coast | `gravel` | `rock`, `sand` |
| Volcanic | ash and cinders | `ash` | `rock`, `gravel` |
| | lava world | `rock` (crust) | `ash`, `crystal` (glassy crust) |
| Rocky | barren, pillars | `rock` | `gravel`, `soil` |
| Crystal | shards | `crystal` | `rock`, `gravel` |
| | glass plain | `crystal` | |
| Swamp | cypress, mangroves | `mud` | `puddle`, `moss` |
| Savanna | dry season | `grass` | `soil` |
| | rainy season | `grass` | `soil`, `mud` |
| Taiga | summer, thaw, larches | `moss` | `soil`, `rock` |
| | snowbound | `snow` | |
| Tundra | summer, autumn | `moss` | `gravel`, `rock` |
| | thaw lakes | `moss` (soaked) | `mud`, `puddle` |
| | polar winter | `snow` | `ice` |
| Mediterranean | maquis | `soil` | `gravel`, `rock`, `grass` |
| | stone pines | `leaves` (needles) | `soil`, `rock` |
| Fungal forest | columns | `moss` (felted humus) | `soil` |
| | lichen barrens | `rock` | `moss`, `gravel` |
| Frond forest | fronds, fans | `soil` (silt) | `gravel`, `moss` |
| Lantern marsh | marsh, grove | `mud` | `puddle`, `moss` |
| Heath | moor | `grass` (heather) | `soil` (peat), `rock` |
| | bog | `moss` (soaked) | `mud`, `puddle` |
| Salt flat | crust | `salt` | |
| | mirror | `puddle` | `salt` |
| Geothermal | springs, geysers | `salt` (a sinter crust is close to it) | `moss`, `mud`, `grass` |
| Floater grove | tethered, drifting | `moss` | `leaves`, `soil` |
| Spire reef | reef, towers | `sand` (mineral) | `gravel`, `rock` |
| Under the sea | coral, kelp, abyss | `seabed` | `rock` |
| Cavern | dark, shaft, magma | `rock` | `gravel`, `moss` (under a shaft) |
| | crystals | `rock` | `crystal`, `gravel` |
| | fungi | `soil` | `moss`, `rock` |
| Ice cave | blue, gloom, moulin | `ice` | `gravel`, `snow` (under a moulin) |
| | fumarole | `ice` (wet) | `puddle`, `gravel` |
| Earth's gate room | | `concrete` | `grating`, `steel` |

## Proposal: grounds still missing

Things the scenes show, or will, that have to borrow another's sound:
- **Lava crust**: ropy or broken basalt, brittle and glassy, hollow in places.
- **Sinter**: the pale crust round hot springs, thin over hot mud.
- **Shells and coral rubble**: lighter and more hollow than gravel.
- **Conifer needles**: a soft dry mat, not crackling leaves.
- **Peat and felted humus**: springy, damp, dull.
- **Heather and low shrubs**: wiry twigs brushed and snapped.
- **Wood**: logs, driftwood, roots; then planks and bridges.
- **Permafrost**: earth frozen hard as stone.
- **For the civilisation layer**: cut stone and tiles, sand over stone, wooden floors, metal decks, rubble, carpets.

## Proposal: what one ground could say

One record a ground, so the scene, the sound, the prints and the character's feet all read the same thing. `SurfaceKind` can be
its name. The sound's figures exist; the others are estimates to start from.

- **Hardness**: how far a boot sinks (rock 0, soil 0.5 cm, sand 3, mud 5, deep snow 20).
- **Loose or whole**: grains, blades, plates or one solid piece; the size of its pieces.
- **Water**: how much it soaks up, how fast it drains, what it becomes when wet, when it freezes, when it bakes dry.
- **Traces**: whether it keeps a print and for how long; what it throws up (dust, sand, spray, snow, ash).
- **Grip**: how easily a boot slides on it, dry, wet and frozen.
- **To the ear**: its step, what rain and hail sound like on it, how much of a thunder it sends back.
- **To the eye**: its colours from the bedrock and the plants, its relief, what lies scattered on it.
- **Where it belongs**: the warmth, water, slope and bedrock it needs, so a world's grounds follow from its climate, not from a
  list by biome.

Then a place asks one question, "what is the ground at this point?", from the planet's seed: the same answer for every player,
for the picture, the sound and the feet.
