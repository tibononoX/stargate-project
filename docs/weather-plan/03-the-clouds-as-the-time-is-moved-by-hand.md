# The weather engine, rebuilt (OK'd by the owner, 2026-12-05; phases 0 to 5 done, phase 6's measures put off): The clouds as the time is moved by hand

A part of [WEATHER_PLAN.md](../WEATHER_PLAN.md), its index.

## Phases (continued)

**The clouds as the time is moved by hand** (the owner, 2026-12-06: "If I move the time slider too fast, the clouds stops
moving"). Moved slowly, they raced by accident: each step of the slider threw away a picture drawn up to a second ahead,
but kept how far the wind had carried them in it; moved at every frame, no picture was drawn ahead, and they went at the
wind's own crawl. Now (`web/src/lib/rush.ts`) what is thrown away is taken back, and they go on, or back, with the time moved
(their shapes a third of it), at most 160 px/s overhead however fast it is moved, slowing down within a second of being let
go; another moment picked at once (a click, another day) leaves them where they are. What hangs among the mountains goes
along. The viewer's faster paces move them so too.


## The owner's decisions (2026-12-05)

1. **Year length**: each planet its own, by seed: from about 8 hours to about 5 weeks of real time (a planet can
   go round its star in 8 hours, another in 5 weeks).
2. **Seasonal looks**: forests, taiga, tundra and savanna go through their seasons over the year. The manual pick
   of a season goes: the season comes from the year, which new sliders control (its length, the planet's tilt,
   the time of year). Biomes whose looks are not seasons (canyon, mangroves...) keep their pick.
3. **Gas giant moons**: all of it (eclipses and their cooling, the giant's seasons, tidal heat, more aurorae).
4. **Order**: phases 1 to 5 in turn (each still with its OK; the owner's go for phase 1 came with these answers).
5. **The sun's height through the year** (the owner's note): from the planet's axial tilt and the gate's latitude:
   the sun's declination follows the year, so its daily path climbs in summer and sinks in winter, with polar
   days and nights where the latitude and the tilt make them.
6. **The low sun's shimmer** (the owner's request, 2026-12-05): the sun near the horizon flattened by refraction,
   its edges rippling and slicing in the turbulent air (as photographed at sea).
7. **Aurorae** (the owner's request, 2026-12-05): made more realistic and better looking, in phase 3 (the sky).
8. **The look of it** (2026-12-06, seeing phases 4 and 5):
   - Flat, crisp, one coherent art style: nothing photographic ("don't make it too realistic"), no flat ovals on the
     ground.
   - Water is a mirror only in a dead calm; the least wind ruffles it. A hurricane blows the puddles away, as a faint
     low mist, and none fills again until the wind has calmed down.
   - The wind on plants has attack: sudden fronts, a slow release, not springy.
   - A wide sun's glow fits the sky's colours.
   - Clouds move only with the wind and change gently. Towers as in the owner's photographs: a broad heaped skirt, a
     waist, a swelling leaning head, one side white and the other blue-grey, flat tops flaring into anvils. Bases
     uneven and soft, never straight cuts.


## The gusts seen in what falls (done 2026-12-07, for the owner to look at)

The owner: "the falling rain, hail and snow visuals should also convey these gusts visually, right now everything on the screen follow the
same direction and changes at the same time". One gust's number slanted every drop of the view at once.
- A gust is a front (`web/src/lib/gusts.ts`): it reaches the side the wind blows from first and crosses the view in one to three seconds, the
  near drops sooner than the far ones; its edge is uneven, the air aloft a little ahead, small eddies tumble in it, each layer of drops a little apart.
- As it comes the drops lean more, go faster and streak longer, and gather into a sheet; in a downpour a pale curtain crosses with it. Behind it
  they are fewer and steeper. Splashes come and go with it. Next to nothing in a light air.
- The gusts are the sound's and the plants' own (shared `gustFactor`), a few seconds of them past and to come given to the drops' shader
  (`lib/glDrops.ts`), which takes at each place the moment that is there. Still at set slants, never turned.
- Cost (GTX 980, 1920 × 1080, a ×5 storm with hail): the drops about 1.5 ms a frame on the card, 1.1 to 1.4 before. Looked at in Edge without a window.
- Lighter (2026-12-08, the owner: "my gpu is heating up"): each drop is a small quad of its own (`lib/glDrops.ts`); before, every pixel of the view asked which of eight drops it
  was in, five times a frame. On P4G-881 in its storm (RTX 4060 Ti, 2560 × 1310): the drops 2.55 ms a frame, now 0.5; the whole scene 4.7 ms, now 2.8 (5.5, now 3.1 with the gate open). The same picture,
  compared pixel by pixel in eight weathers: drops are no longer cut in two where a gust's edge crosses them.
- With it the ground lit by the gate, drawn only where its light falls (`castBox`, lib/glLand.ts `Cast.within`): a calm night with the gate open 2.9 ms a frame, now 2.0. The event horizon's own shader is 0.2 ms.


## Squalls (done 2026-12-07, for the owner to look at)

The owner, of a ×5 storm: "not scary, not impressive enough, and the gusts need to be more obvious, both in sound and visuals". A violent world's storm (a mean
wind past 24 m/s, where no ordinary world's goes) strikes in squalls (shared `squallsBetween`, `gustIntensity`; docs/SOUND_PLAN.md says what they sound like):
- As its front crosses the air pales, with no edge to it; while it blows the rain is far denser, a mist of fine threads driven flat (`DropsLook.whips`), its drops no bigger (first long white
  streaks and a curtain; the owner: "these gusts are still too visible and with big raindrops, raindrops shouldn't be bigger, just denser, and the gusts should fade in a little bit more"). More spray comes off the ground.
- Raindrops everywhere are thinner and fainter, a pixel or so wide (the owner: "more thin and realistic, right now they're too big and bright").
- What grows there would be held flat by such a wind, no gust showing: it gives in each squall and gets up between two (`lib/sway.ts` `stands`), thrown farther
  than by any gale, its crown streaming downwind (`thrown`).
- What the storm tears loose flies past (`lib/debris.ts`, `lib/glDebris.ts`): fronds, leaves, twigs, straw or grit by what is there; some thirty at once in a squall, hardly any in a lull.
- The rain and the spray show at night, torn white.
- Its lightning is nearer and strikes the ground more; the 900 ms between two flashes kept.
