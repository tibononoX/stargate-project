# How the game must look

The owner's rules for anything that is drawn: what holds now. Read "Everything", then the part you are about to change. How each thing was made, with its
figures, is in the plan named beside it. Out of CLAUDE.md since 2026-12-12 (the owner's choice), where every session loaded them all.

A rule the owner replaced is taken out of here, not left beside the new one.

| You are about to change | Read |
|---|---|
| Anything drawn | [Everything](#everything) |
| Something the live app has too | [Redone since the live app](#redone-since-the-live-app) |
| The event horizon, the kawoosh, the gate's light | [The open event horizon](#the-open-event-horizon), [The kawoosh](#the-kawoosh), [The gate's light](#the-gates-light) |
| The tunnel between two worlds, in Play in 3D | [The tunnel one travels through](#the-tunnel-one-travels-through) |
| A cave, a gate under the sea | [Rare gates and caves](#rare-gates-and-caves) |
| Clouds, wind, rain, snow, puddles, plants in the wind | [Weather and ground](#weather-and-ground) |
| Trees, grass, any plant in Play in 3D | [What grows, in 3D](#what-grows-in-3d) |
| The sky in Play in 3D | [The sky in 3D](#the-sky-in-3d) |

## Everything

- **The game as it is now is the reference** (2026-12-12). Never change or simplify how it looks unless the owner asked, not even with a stand-in for a while. What was
  never redone (the page's layout, its menus, the SVG gate) still matches the live app: `git show origin/dev:frontend/...`, or the site itself. Play in 3D is not held to
  the 2D game's look. **In the Rust game its light is the new one** since the owner's yes of 2026-12-25 (rust-plan/15-the-new-light.md).
- **The style to follow is the game's as it looks now** (the owner, 2026-12-30), no painting's and no other game's: one coherent style, never photographic, never marbled (no wavy contour lines).
- **No light comes from nowhere** (2026-12-08): the land, the gate, the DHD and its panel, the characters, the clouds and the rain have only what shines there (the suns,
  the moons, a giant, the aurora, the night sky as it is drawn, the gate's lamps, his flashlight in Play in 3D): never a minimum, though a night without a moon or a dark cave be pitch black. The clouds
  and the weather keep their look.
- **Nothing makes the whole view flicker** (photosensitive players). A light rises once and falls once; a warning changes hue, never brightness; two flashes of lightning are
  never within 900 ms.
- A biome shown in one season is shown in all of its seasons.
- The gate and its DHD wear their place all over (the owner, 2026-12-26, [how](rust-plan/22-how-plants-look/10-the-gate-s-wear.md)): greened by the plant that climbs them and in its colours, mossy where it is
  damp, dusty or sandy in dry lands, rimed and under snow in the cold, with the season; bare metal between the patches, less on a chevron's glass, next to none while it is lit, the signs and the chevrons always to be read. Under it, for good (the owner, 2026-12-30): fine scuffs, stains, edges
  rubbed smooth; never chipped or flaking, their metal being very durable; no scuff ends abruptly.
- What stands on the ground takes its ground at its foot (the owner, 2026-12-13; camera/foot.ts): its colour and grain, most at the very base, less and less up
  it, ragged; a rock's up to some 45 cm, the gate's a metre, the DHD's half that, wholly its ground at the base. Rocks lie sunk in it, the worn ones the deepest.
- The ground is pushed up round each rock sunk in, and as little round the gate's legs and the DHD's feet (the owner, 2026-12-13): a low, narrow, ragged lip, a few
  centimetres high and a decimetre or so wide; each world its own; a little darker where it meets them, on the ground and the stone, softly. Round the gate it is the rocks'
  own, by the true outline of its legs, which are thin inside the ring (the owner, 2026-12-25, ticket 155: "it looks black and squary because of an old parallax bulged
  I asked in the webgl version, but it doesn't look right"; the Rust game). Never a wide mound ("it shouldn't be that wide"), never the mesh moved ("pure displacement
  ... tanks framerate"): seen in depth.
- The ground's relief is seen in depth near (the owner, 2026-12-13; glTrial.ts GROUND_LAY, detail.ts parallax): its painted stones, grit and ripples stand out,
  hide what lies behind them as one moves and shade themselves from the sun, a decimetre or so deep at most (groundPaint.ts DEPTHS), where they are painted.
- No small debris scattered as things on the ground near (twigs, branches, pebbles, sprigs): the owner's no, 2026-12-13 ("not individual branches"); small sticks are painted in a wood's floor (their yes on pictures, 2026-12-25). In
  woods, bigger things instead: fallen trunks, its own dead trees' (trees/ageing.ts; the hand-made logs are gone, 2026-12-16).
- The ground near: procedural, every world its own, with controlled layers of detail that make it believable (the owner, 2026-12-13: "I'm not
  aiming for photorealism, but controlled layers of detail that adds to the world"): sizes, materials, how they meet, wetness, colour; never photographic.
- What stands on the ground never has a ruled flat bottom, its foot curves down (shapes.ts `footBack`, `grounded`), and never stands on something else (mount.ts and scene.ts
  keep solid things clear of each other: `reach`). No flat ovals on the ground.
- No text stays over the gate. The planet's name and time are small in the window's bottom right corner (features/Dhd.tsx `whereabouts`); what the player must know (a gate
  dialling in, a wormhole open, an abort, the connection lost, a planet to make) comes in a slim strip, then stays in that corner (lib/gateAlert.ts, features/GateAlert.tsx).
- **No grass painted on bare ground** (the owner, 2026-12-15; Play in 3D): none on a world where nothing grows, an airless one, a Mars, one of rain without plants
  (landParts.ts `PLANTS_ON`); on a living one, none on its dunes, its beaches, its cold and polar deserts (foot.ts `UNGROWN`): their own earth, gravel and crust. (Moss under 2 cm is the ground's own skin and may be painted: the owner, 2026-12-23, [the ground's choices](rust-plan/20-the-ground/07-risks-measures-choices.md), 3.)
  Dunes and beaches are sand in ripples, as a desert (`SANDY`). What stands there for real, a tuft, a shrub, stays.
- **An airless planet is bare** (the owner, the same day): no green in its colours either, its dust and its rock plain grey to its rock's own hue, no mist in its
  valleys: its far ground as clear as its near (cover.ts `unrusted`, glsl.ts `airAt`).
- No buildings or ruins in the land: they will be a layer of their own, later ([BACKLOG](BACKLOG.md)).

## The interface

Menus, panels, tools and status pages: [UI_STYLE](UI_STYLE.md), the gate room's computer (the owner, 2026-12-17: "this kind of UI is now our baseline"). Not the 2D game's.

## Control hints

- **What the keys do sits in the view's bottom right corner** (the owner's rule, 2026-12-13, after the star map's "Press Esc to exit", MapScreen.tsx): a row each, "Press
  F to use the DHD", "Hold F for the mouse", in plain light text with a dark shadow and no box, the key in a key cap, the controller's button in its place when one is
  used (CameraTrial.tsx `camera-trial-hints`, dhdUse.ts `dhdHints`). Never in the middle of the view: there only what happens is said, a moment (the gate opening, a
  wormhole one way: `camera-trial-told`). A new hint anywhere in Play in 3D goes in that corner, in that form.
- **A hint shows only as its key is ready** (the owner, the same day): what that key would do now, not all a place allows at once. Through his eyes at the DHD, "Press
  F to press the symbol" while one that can be pressed is in the middle of the view, "Press F for the address book" on its red button while it is idle, "Hold F for
  the mouse" on nothing; a key that works anywhere (the address book's) is not hinted. **Few** (the owner, 2026-12-25: "declutter the hints at the bottom right and make
  them more contextual"): in the Rust game three at the most, four with a display out; what works at any time is told for a few seconds as one comes to where it does,
  then goes.

## Redone since the live app

At the owner's request, so never put back as they were.

| What | Since | Its plan |
|---|---|---|
| The land behind the gate: its biomes, air, day and night; then its ranges and hills, the old seeded hills and colours gone | 2026-12-03, 12-04 | [rebuild-plan/03](rebuild-plan/03-planet-environments-the-owner-s-request.md), [05](rebuild-plan/05-admins-the-super-admin-and-unique-seeds.md) |
| The event horizon; the wormhole opening and closing | 12-03, 12-07, 12-09 | below, and [rebuild-plan/04](rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md) |
| The SGC's ramp in front of Earth's gate, with the clamps that hold it | 12-06 | [character-plan/01](character-plan/01-what-was-chosen.md) |
| The DHD: the show's, its proportions the owner's pictures'. Earth, and the planets that dial as it does, have the SGC's keyboard: an old PC's with the symbols on its keys, as in the owner's photographs | 12-07 | [DHD_PLAN](DHD_PLAN.md) |
| The gate: our own, in 3D | 12-08 | [GATE_PLAN](GATE_PLAN.md) |
| Each gate's own point of origin: a picture of something as cut in stone long ago, as simple as the glyphs, none like one of them nor of anything of today, a special place's now and then of what it is known for; on top of the ring at rest, between other symbols on each gate, and anywhere on its DHD | 12-17, 01-01 | [GATE_PLAN](GATE_PLAN.md) |
| A red warning light turning in the SGC while a gate dials Earth, in step with the alarm: only its hue moves (lib/glWarning.ts, features/SgcWarning.tsx) | 12-08 | [DHD_PLAN](DHD_PLAN.md) |

Players whose graphics card doesn't draw the scene keep the SVG gate and its flat event horizon, unchanged, for now.

## The open event horizon

(lib/eventHorizon.ts; how it was made: [rebuild-plan/04](rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md))

- Water lit from behind its middle, as in the show: solid white glints scattered over it, merging in the middle, small and close along the ring, where it curves away; soft
  steel blues measured in the clips. Calm, no rings: only what touches it makes some.
- **By day it clearly gives off light, as the chevrons do, and no shadow shows on it** (Rust game; the owner, 2026-12-25): stronger than by night, its colour untouched, as built that day (`glows.wgsl`): "stay on that line".
- Its back kills, in the 2D game and in 3D. In 3D it is a little see-through from behind once calm, never while it is deep water (`seeThrough`, vortex.ts `clearAt`).
- **In 3D it is a real sheet held by the ring** (gateWorld.ts `SHEET`, vortex.ts `bendAt`): drawn out to the kawoosh, then swinging back, its ripples and its wave standing on
  it, and its calm water's waves, the very ones its picture draws: one function for both (`CALM_WATER`, `TOUCHED`), as high as the editor's "Waves in 3D" (`relief`). Where its
  waves fold over, one layer of it shows at each pixel: its depth is drawn first, then its colour where it is nearest.

## The kawoosh

(lib/vortex.ts, lib/glVortex.ts; how it was made: [rebuild-plan/04](rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md); in 3D, [GROUND_PLAN](GROUND_PLAN.md))

- **Keep its two passes** (glVortex.ts `u_pass`: first which of its hundreds of layers shows, then the colours of that one alone). With all its layers in colour it froze the
  owner's graphics card, and the PC had to be restarted (2026-12-09).
- Its numbers and its moments are the owner's, set by hand along the sound: `web/src/defaults/horizon.ts`, over vortex.ts's own.
- **First the flecks**, in clusters, a little before the gate's sound (`TIMINGS.openSound`): at the ring, then further and further in, up to the middle; the white after them.
- **It is the event horizon stretching out**, never a shape that appears on it: the white disc fades from the rim to the middle, and what is left of it there is the kawoosh.
- It comes as a flux of bubbles over one another, never one shape pushed along. No splash, no turning. Streaks on its sides only: nothing on its front runs to its tip.
- Its bubbles are merged into one mass, one pattern running over them all (`merge`), of the open surface's own fine water catching the light inside it (`SLOPED`). Its outline
  is a little blurred, its inside crisp (lib/glBlur.ts).
- It gives off its own light, as the event horizon does: never see-through, never lit from outside. One rise of light, never a flicker.
- It goes back looking reversed, sucked inward, but by other movements than those of its way out (each puff its own), its form kept (in the 2D game never spiky), with a wave
  over the surface, out to the rim and back. The surface at rest never changes for it.
- **Behind it, deep blue water churning with torn foam**, in the 2D game too (2026-12-09; `behindAt`, eventHorizon.ts `DEEP_WATER`): never still, never rays, no flecks, no
  stretched fabric; one pattern in space with the kawoosh's foot. It is there from the moment the disc is all white, under that white, which tears into its foam from the ring
  to the middle, until it calms into the open surface, the last flakes thinning out into that surface's own glints. Its moments are offsets from the opening's
  (`DEEP`), on the tool's timeline too.
- No two alike, each the same for every player (`ownOf`).
- **In 3D it is the same from every side**, after the owner's picture and clip of the show (2026-12-09): an even column that boils all along, a steel grey-blue cloud, pale on
  top and at its front, soft and dark below, its edges frayed into tufts that never leave it; its foot the disc's own water drawn out, solid, lying down on it; going back,
  drawn out into streaks. Crests of foam on its sides (`crests`), a torn front (`spiky`): the owner's numbers are the most, each kawoosh anywhere from none to that
  (`spikyVaries`). The 2D game's, seen from in front alone, keeps its own look ("In the 2D game too" is at 0).
- **Closing**, as in the owner's clip (`whitenAt`): its glints gather, in arcs round the middle, the light there overexposes, and its white runs out to the ring, its edge
  uneven, its light spilling over a paling, crinkling blue; all white, then it tears. No flecks, no turbulence before the white (tried, refused).
- It kills the character it catches, and only their smoking boots are left there. Nobody steps through until it is back in (4 s).
- Its sound stays in step with its picture, both by the server's clock (`CueMessage.due`, web lib/soundDelay.ts). All of it starts 150 ms after the button, so that every page
  has the sound ready.
- Its tool (/tools/horizon) keeps a few sliders a phase, folded, the opening's and the closing's (`PHASES`), and the moments as keys dragged along the spectrum of the sound
  (src/tuner/SoundTimeline.tsx).
- Off, kept for later: the movie's whirlpool out of the back of the gate (`whirlAt`, `spiral` at 0; `spiralWater`: the movie's flecks, or the black hole episode's smooth cone
  and misty tail). No longer a rule: the disc as it was before the deep water, its flakes, flecks and fabric; the tool's "Deep water" at 0 still shows it.

## The gate's light

(2026-12-08, after a clip and pictures of the show; lib/gateSpill.ts; how it was made: [rebuild-plan/04](rebuild-plan/04-the-open-event-horizon-as-in-the-show-th.md))

It lights what is round it: the event horizon both ways, throwing its own waves out of focus, soft drifting patches, the whole evenly lit; the kawoosh floods the place blue, once
up and once down; the chevrons warm what is by them. Violet-blue, strong at night, faint by day.

In the Rust game, in the colour of what gives it (the owner, 2026-12-25: "should light up based on the color of the light source, right now it's only white/pale"): the water's own blue, white while the disc is white, the chevrons' orange; and in step with how big and how bright the disc and the kawoosh are seen, as it opens and as it shuts ("really in synch with the volume and brightness"). The calm water's light flickers a little (the owner, the same day: "following the actual normal ripples and flecks of the event horizon"): in soft patches, each at its own moments, never the whole view at once.

In the Rust game, **the ground right at the water's foot is lit the most by it**, by night above all (the owner, 2026-12-25: "that dark 'shadow' shouldn't happen as the EH still emits light").

In the Rust game, by night (the owner, 2026-12-24: "fix the gate's overly bright issue and the flashlight at night too", then the jumper's headlight): what a lamp lights is never washed to white, its colours kept, as an eye
used to that lamp sees it; the land and the stars outside its light stay as they are without it (2026-12-22: "not make anything outside the beam dark"); by day nothing of it changes.

## The tunnel one travels through

(Play in 3D, 2026-12-12 and 13, after clips of the show; lib/wormhole/; how it was made: [WORMHOLE_PLAN](WORMHOLE_PLAN.md))

- One travels to the world dialled through the wormhole, and its bends are that address's own way through the galaxy, as the galaxy explorer draws it (`wormholeWay`): **every turn
  of it, in order and to its side** (the owner, 2026-12-13: "make it follow the curve better, even if the trip takes longer"), each as a bend no sharper than the tube bears; a
  winding way makes a longer trip, up to 15 s of tunnel, past which its smallest zigzags are eased first. The eye leans into the bends as a flier does.
- **Behind the water there is a place first** (the owner, 2026-12-25, by two clips; the Rust game: [In and out](wormhole-plan/in-and-out.md)): bright pale cyan, lit by itself, the same by day
  and by night, no floor nor far end, long soft straight streaks drifting, the water's back with its glints behind one. Seen as soon as the eye, one's own or the camera, is
  through the water; a thin white line and a soft pale glow as it goes through.
- **The water has no rim seen from in there** (the owner, the same day: "The way the event horizon blend with what's behind should be improved"): whole in its middle, thinner and thinner outwards, the
  place's streaks showing through it more and more, its glints finer, then gone, its light going on into the place. Never a disc with an edge.
- **Its foot goes softly into the ground** (the owner, the same day: "a little 'blending' effect at the bottom of the EH where it meets the ground"): it goes down into it ("more 'in the ground'", never cut over it) and thins out there over 7 cm (13 were "a bit too soft"), a little unevenly, along the ground
  as it lies, that ground seen through it; no line, no foam, nothing painted on either.
- **The water ripples round whatever is in it for as long as it is** (the owner, the same day: "a constant ripple effect playing, visible in 1st and 3rd person, shaping like what is getting
  inside"): small waves of the water itself, tilting its glints and its blue, close round the body's own cut in it, a rim or two a hand wide and none 0.3 m away, as in the owner's clip; seen from
  both its sides; standing still in it too. Never rings drawn over it ("not fake ripples on top"), never waves over the whole of it ("WAAAY too strong").
- **Coming out, the water's splash is heard as the body goes through it** (the same day: "perfectly synced"), not after.
- **One may step back out of it as long as one's body is not all through the water** (the owner, 2026-12-25): one is one's own master to 0.5 m past it, for as long as one likes; from there one goes
  on by oneself, and the tunnel takes one 1.3 m in. By how far in one is, never at the touch nor by the time. No white flash going in.
- **The view stays as the player has it** (the same day), one's own eyes or from behind, in, through and out: never changed by itself.
- **It takes one drawn out into lines** ("The Ark of Truth"): the place and whoever is in it break up into fine level lines, what is ahead first, each in the colours of the picture it came
  from, then the dark between them, over the tunnel. Nothing of it stands still.
- **One comes out as one went in**: the white thins into that place, one walks out through the water by oneself, the player with no say in it till one stands right outside (0.7 m), and one's outline stays in the water
  a moment, closing in (0.6 s).
- **Nothing that crosses the water shows on its other side**, whatever it is: cut at its plane, its shadow with it.
- The tunnel keeps the modern look, "The Ark of Truth"'s and "Continuum"'s: blue cloud, crisp rings of light, the stars through its wall. **It feels fast** (the owner, the same
  day: "make it feel faster overall"): 25 radii a second, specks of light rushing past one, a slight tremble.
- **Half way, the stars close in to a slit**, as in the 1994 movie and season 1 (slit.ts): a black hole ringed with stars, squeezed flat (its width stays, its height goes), then a band of
  bluish cloud above and one below, a paler steel blue than the tunnel but as crisp as it; the light at the end comes between them, or the tunnel closes round one again.
  **Straight, then bending, as in the film** (the owner, 2026-12-25: "stars appear, spread as the top and bottom bands go straight, then the stars disappear gradually as the bands starts
  bending"): the way runs straight ahead from the first star till the slit has spread and the bands stand above and below; then the stars go out one after another, and only once almost
  none is left do its own bends come back ("the bending should start really when the stars are really almost not there anymore"); none is left between the bands. Never a jump from the one to the other, never a still moment.
- It hides that world's loading: its end never comes before that world is there, and nothing holds its drawing up (a thread of its own).
- Its bands of light, each lighting the whole view, pass one at a time, never more than 1.5 a second whatever the sliders say (trip.ts `FLASHES`).

## Rare gates and caves

- Under the sea (`undersea`: coral, kelp, abyss) and underground (`cavern`; `icecave` where the ground is frozen where the gate stands, shared `gateTemperature`) are very rare:
  about 1 world in 500 each (`UNDERSEA_ODDS`, `CAVERN_ODDS`). About half the caves are tight chambers (realms.ts `caveCloseness`).
- **The Rust game's caves are held to its limestone walls** (the owner, 2027-01-01: "the new reference for cave quality"): realistic, after photographs, rock with relief at every size, never smooth painted
  walls ([how](rust-plan/27-caves/13-the-photographs.md)).
- A cave's shaft of daylight fills its hole and follows the sun, fading (never stopping) as the sun gets too low for the shaft's depth, and dimmed to the sky's diffuse light when
  the clouds over the cave hide the sun (realms.ts `shaftBeam`, `sunShows`; drawn by lib/glBeam.ts).

## Weather and ground

(2026-12-06; [WEATHER_PLAN](WEATHER_PLAN.md))

- Water is a mirror only in a dead calm: the least wind ruffles it. A hurricane blows the puddles away as a faint, low mist, and none fills until it calms down.
- The wind strikes plants in sudden fronts and lets go slowly, never springy.
- Clouds move only with the wind and change gently, never in steps. Towers as in photographs: a broad heaped skirt, a waist, a swelling leaning head, one side white and the
  other blue-grey, flat tops flaring into anvils; their bases uneven and soft, never a straight cut.
- Every real sky must be believable, not a scene set by hand: judge clouds on the hub's Skies (/tools/skies), dozens of worlds each with its own weather.
- A wide sun's glow fits the sky's colours. At dawn and dusk the sky lights the land in its colours.
- What lies on the ground (hail, snow, ice, puddles) gathers and goes gradually, by the heat it gets.
- Craters as each world keeps them (2026-12-14, [CRATER_PLAN](CRATER_PLAN.md); rule 2.9): an airless world's full of them at every size, an Earth's few and worn;
  each a real hollow of the land, walked in, never painted; its floor of the ground it lies in; only an airless world's young ones bright, with rays.

## What grows, in 3D

(Play in 3D; the owner, 2026-12-13; decided, drawn from the biomes plan's phase 2 on; which plant in which biome:
[biomes-plan/08](biomes-plan/08-what-grows-in-each.md); each plant: [FLORA](FLORA.md))

- What grows makes a biome look as it does, for the most part: each biome has its own trees and plants.
- Trees stand at their real height, and no two the same: young, grown and old, each a little more or less tall.
- Grass as tall as such grass grows on the Earth, by its world's rain, warmth and gravity: a lawn's to elephant grass's plumes 4 m up, lower round
  the gate; one walks through it, pushing it aside, and it stands again behind (the owner, 2026-12-22: "make grass as tall as it could get in real
  life, and depending on the conditions of the planet"; [plant-maker-plan/15](plant-maker-plan/15-tall-grass.md)). It was the thigh at most.
- Two worlds of one biome need not have the same plants: cacti on some, hummock grass on others, never both.
- A spruce as photographs of many show it (the owner: "look at many spruces"; [flora/06](flora/06-woods-the-trees.md)): its boughs level half way,
  rising near the top, sagging low down, every bough's end turned up; under each a tidy comb of twigs hanging down; never a mess of sprigs.
- Each grass type and each tree the same at every distance (the owner, 2026-12-14; terrain rule 9, decision 12): its own far cards or octahedral
  impostor, gathered into chunks farther off; its leaves' colour, its heads, straw, flowers, fruit and autumn colours through every level.
- What grows colours its ground past where it is drawn, grass as trees (the owner, 2026-12-16): the same from the boots to space. What is still drawn is not painted as well.
- Every plant's colours are its own under its star, as trees' are (the owner, 2026-12-22: "all vegetation should behave realistically according to their star
  lights etc, like trees do"); the ground where grass grows takes its colour from its grass, never the grass from its ground ([plant-maker-plan/14](plant-maker-plan/14-colours.md)).
- Leaves smaller than one a card, bigger than life (nine to a twig: an oak's some 25 cm), the crowns as full as ever; cheap to draw.

## The sky in 3D

Real, nothing in it set by hand (2026-12-10; [REAL_SKY_PLAN](REAL_SKY_PLAN.md)): the planet turns on its axis as it goes round its sun, its moons go round it on their own orbits,
all at their real sizes; its sky from the ground is its own air, the same as from space. The 2D game keeps its own sky.

- The northern lights are shown stronger than they are, in the colours of their own gases, never greyed (the owner, 2026-12-25: "bumped visually", then "a bit too strong"), and light their land ("they should light up their ground"; `northern.wgsl`, `world/src/sky/northern.rs`).
- The sun's glare is as strong as its disc is seen (the owner, 2026-12-13): none through the gate's stone, the land or what stands on it, broken by the
  crowns as the leaves hide it. Its light comes through the gaps of what stands before it and round its edges, spread from the bright sky round it
  (camera/sunSeen.ts, sunShafts.ts; render tricks part 04). Behind a moon or the giant, its glare comes from what is seen of it, never from its hidden middle
  (the owner, 2026-12-14: "The sun glows through that giant"; heavens.ts seenMiddle).
- Out in space, and on a world with no air, each kind of star has its own glare, as the owner chose them one by one (2026-12-30; the table in rust-plan/19-the-suns/11-the-glare-in-space.md): discreet, faint from far
  away, stronger as one comes until the star is a disc. No rays on a pulsar, no beams through the air, and dirt on a windshield holds it. It lies behind all that is solid: a ship's frame, the land, a world
  or a moon hides it (the owner, 2026-12-30: "Star outline shows above cockpit").
  Kept: the soft light of its first part over a world's edge, the corona. What the next line says of a glow is of before.
- Out in space the eye meters the sun's glare where it looks (the owner, 2026-12-15: "Rework the sun's look in space"; glSky360.ts sunVeil, Stiles and
  Holladay's veil): looking at the sun it closes, the disc crisp with a small glow. A sun's glare there only from within some 60 degrees of where the eye
  looks (glareInView). From the ground as before.
- All in the sky moves every beat, the planet's day and night with it, never in hops (the owner, 2026-12-15; world.ts skyPlaced, placedAt: skySmooth.test.ts).
- High up the stars, the Milky Way and the galaxies are always seen: at least a fifth as bright as an eye opened for the dark sees them (glSky360.ts
  STARS_IN_SPACE; the owner, 2026-12-15: "a middle ground ... 15 or 20%"), the eye itself set as before, so a sunlit jumper is never blown white. Looking at
  the sun they go as the eye closes. They come as one climbs, from 40 km to 120 (STARS_RISE), never all at once.
- The stars are sharp points, never soft dots, and shimmer a little under an air, less and less as one climbs, not at all in space (the owner, 2026-12-29).
- Every body of the system that could be seen is drawn (the owner, 2026-12-14: "In the sky, every possibly visible bodys should be visible"): from the
  faintest star drawn up, wherever the eye is, as big and as bright as it is there; none left out by the drawing's own shortcuts (docs/real-sky-plan/12).
- A world is drawn alike by its own page and by the others where a ship goes over from one to the next (docs/real-sky-plan/11 phase 5): an airless
  one's land from high up by its dust's law, as its ball; a planet with air by its phase as its own air lays its light, a crescent bright round its limb.
- A small moon (under 300 km) is the rock it is up close (2026-12-14, docs/real-sky-plan/11 phase 3): lumpy as Phobos is, its world's ground on it,
  cratered as rule 2.9 has it (docs/terrain/2-geology.md: by its surface's age, a young system's hardly), fresh craters crisp and bright, a few with rays,
  old ones worn shallow; its craters finer than its mesh by its light alone (camera/glRock.ts).
