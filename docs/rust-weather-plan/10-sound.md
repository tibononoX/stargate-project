# 10. The weather heard

Part of [RUST_WEATHER_PLAN](../RUST_WEATHER_PLAN.md). The sound of rain, hail, snow, wind and thunder in the crate `sound` ([rust-plan 10](../rust-plan/10-sound.md)), which kept a
place for it. Sources `[W…]` in [part 14](14-sources.md). Nothing is made again from the 2D game's soundscape: the science is read anew, and the sounds are made or
recorded as rust-plan 10 says of every family (recordings free, true to the show's ear).

**The line with the rest of the sound** was drawn on 2026-12-23 ([rust-plan 21, part 6](../rust-plan/21-the-sound/06-the-steps.md#the-line-with-the-weathers-sound)): this part keeps the wind's strength and gusts, all that falls, thunder, the medium and "Life listens"; what each cover's wind plays on, which voices a cover has to hush or rouse, and how each ground sounds wet or frozen are that plan's.

## What there is

- **The place kept**: `Family::Weather` in `sound/src/table.rs`:13, empty ("rain, hail, thunder, snow. None yet"), in the volume group of the wind, water and life
  (`score.rs`:94). The owner, 2026-12-17: "weather will be a thing of itself … leaving place to expend later".
- **The wind**: `wind(spot, hour)` (`sound/src/wind.rs`), its hour unused, a breeze of 6 m/s at 10 m with a log profile; one bed, `18 + 40 log10(v)` dB; "steady,
  no gusts" (`made.rs`:101). Its way is the seed's (`desk/src/round.rs`:54-60), not the climate's.
- **The air a sound goes through**: `Air {density, speed, celsius, damp, under_water}` (`place.rs`:63-71), from the gate place's warmth, its damp a constant 0.5;
  rays to the ear and its echoes to 400 m; none without air; the lowest octave a way of its own, thunder among it (rust-plan 10).
- **The mixer**: 24 points and 16 beds of four streams; a point made late by its way by at most a second, longer ones started late by the game; what counts most
  at the ear keeps its voice, the rest counted but not played; **5 % of a core** for all sound.
- **The crate stands on `base` and `rules`**: it reads the weather as plain numbers of a `rules` type (part 04), filled by `world` and handed over by desk.

## What it is made of, measured

- **Rain on water** by drop size [W135, W136]: under 0.8 mm silent; 0.8 to 1.2 mm a ringing bubble of 13 to 25 kHz; 1.2 to 2 mm a weak tap; 2 to 3.5 mm a tap and
  loud ragged bubbles, the second ones 50 to 80 ms after the strike; larger, a loud tap, bubbles and a jet. Drizzle's ring goes in winds over some 8 to 10 m/s.
- **Rain in the open** [W137]: mostly above 0.5 to 1 kHz, flat from 1 to 4 kHz at 30 mm/h; **some 10 dB louder for each tenfold of the rate**; near trees 5 to 10 dB
  louder than over gravel. On a bare steel roof in heavy rain 74 dB, loudest at 200 to 800 Hz [W138].
- **How to play it** [W139, W140]: a field of how many strikes a second at each loudness round the ear, played as grains; single strikes only within a metre or
  two; the drops' sizes and rates are the renderer's own (part 08: 1,300 drops over 1 mm a m² a second at 10 mm/h [D]).
- **Hail** [W147, D]: a stone strikes with some 1 mJ at 5 mm, 20 mJ at 1 cm, half a joule at 2 cm: a click on contact and the knock of what it hits, a hammering
  on metal.
- **Snow**: falling, silent; lying, it swallows the highs (some 2 dB(A) in all, 4 dB more at 1 kHz and 7 at 4 kHz [W150]): a snowy wood is hushed and dull.
- **Wind** [W142, W143, W151]: in conifers a whistle at some 0.2 U / d of their needles (770 to 1,000 Hz at 5 m/s); in broadleaves a soft roar with a clatter of
  leaves at 3 to 4.5 kHz; in bare branches low tones; whistles round edges grow as U⁶; at the ear, mostly under 150 Hz and some 12 dB louder for each doubling,
  loudest with the wind on the ear's own side.
- **Thunder** [W40, W141, W149]: some 3 s a km, heard to some 16 km as a rule, up to 40 in quiet air (part 03); a crackle before the clap, then the roll as the channel's farther parts arrive;
  listeners judged thunder built from recordings' shapes more real than a physical model's (6.15 against 5.0 of 10; recordings 8.17), and asked for more
  randomness.
- **Dust** [W148]: grains striking in bursts, heard through a band of 2 to 4 kHz, under a wind of 20 to 60 Hz (a dust devil on Mars).
- **Other airs** [W144]: on Mars a sound some 20 dB weaker from the same source, the highs lost at 1.8 to 3.7 dB a metre from 3 to 15 kHz, two speeds of sound
  (240 m/s under 240 Hz, 250 above); under water, rain on the surface heard as a hiss rising some 15 dB for each tenfold of the rate [W152].
- **What games did** [W145, W146]: Battlefield 1 put wind in the microphone and rain on the hood for a storm felt from within, its ambience found by rays as roofs
  break; The Last of Us Part II hundreds of rain emitters on their surfaces over thin beds; Ghost of Tsushima's gusts run along paths and take the sound of the
  ground they cross.

## The design

### 1. The wind

- **`wind(spot, hour)` answers from the weather** (part 08's one wind): its mean, its way and **the gusts, heard where each patch is: upwind first**, each plant
  bed swelling as its own patch arrives. Its hour is used at last.
- **By what it blows through**: conifers, broadleaves in leaf or bare, grass, rock edges, the gate, the jumper's hull; the debris it carries, tumbling and striking (part 08); at the ear by the head's turn.
- **At speed**: the wind at the ear is the air's speed past the head or the hull, one's own speed less the wind; the jumper's own air over its hull is the
  jumper's sound, the weather's gusts added to it.

### 2. Rain, hail, sleet, snow

- **A field of strikes round the ear**, by cover, from the rate, the drops' sizes and the ground: leaves, grass, bare ground, rock, water, snow (silent), sand, the
  hull, the gate. **Beds per cover** farther out (some 10 dB a tenfold of the rate, trees louder than gravel), **single strikes** within a metre or two, the
  bubbles on water by size.
- **Open or under cover**: open sky, under crowns (drips from leaves, which go on after the rain), under a roof or the gate room's ceiling, in a cave, in the
  jumper. Desk's rays meet only the coarse land today and its cover is the biome's (`desk/src/round.rs`:64-86, `the-ways-to-the-ear.md`:48), so weather 12
  first has the ear's cover told by the processor from what it holds (the near trees' crowns, roofs, the gate room, caves: the cover the steps read, part 05);
  until then rain is heard by open sky and the biome's cover only. **In the jumper**: the drops' and the hail's blows go into the hull's plates and the cabin's air; the planet's air sets
  how hard they strike, the cabin's what is heard.
- **Hail** as clicks and knocks by size and what they hit; **sleet** as small hard taps; **snow** falls silent and its cover dulls everything (the ground's
  softness in the ways to the ear, as fresh snow is very soft ground); **steps** on wet, muddy, snowy or icy ground from the ground's state at the feet (part 05;
  law 5, the processor's). **In a cave**: the wind moaning at its mouth, thunder muffled, drips. **At the fastest paces** a shower's beds keep a few real seconds to
  rise and fall.

### 3. Thunder

- **From its bolt**: the flash's place and the bolt's shape are known before it shows (part 09), so its thunder is made from them: the clap from the nearest part,
  the roll as the farther parts arrive, a crackle first when near; **started late by its distance over the speed of sound in that air**; through the lowest
  octave's way; its highs lost by the air's warmth and damp (rain's air, 88 to 97 % damp, carries them farther than dry air [W137]); echoes off the slopes from
  the rays.
- **The same for all**: the flash is a hashed event of the model, so every player at the same distance hears it at the same moment.

### 4. The medium, always

- **Every weather sound goes through the place** as the rest does: the air's density and speed of sound from the world, **its damp from the weather** (no
  longer 0.5), its warmth from the place; **none without air**; on a world of thin air, rain and wind faint and dull, thunder short; under water, rain as a hiss
  from above; in a sealed cabin or suit, only what comes through it or one's own body.
- **Bent by the weather** [W158]: upwind, sound bends up into a shadow some hundreds of metres out; downwind and under a night's inversion it carries far; by day
  thunder bends up and is seldom heard past 15 to 25 km; gusts make far sounds come and go. A term a way, from the wind along it and the air's fall in warmth.
- **Life listens** (`life.rs`:333 waits for it): birds hushed in heavy rain and before a storm, the chorus after it; frogs after rain; insects' pace by the warmth
  [W166]; all hushed in a blizzard; snow squeaking under the boots below some −10 °C [M].

## What it costs

On the processor's sound thread, within the crate's 5 % of a core for all sound: fair weather under 1 % (the wind's beds), rain or snow 1 to 3 %, a storm 2 to 5 %
[D]; the beds and points shared with everything else, what counts most at the ear kept. A thunder made once a flash on a worker, before it is heard.

## How it is held

- None without air; under water and in the cabin through their walls alone; thunder heard at its distance over its air's speed of sound, after its flash.
- Rain's level by its rate (some 10 dB a tenfold), quieter under cover, louder on the hull; snow lying dulls the highs.
- The gusts heard where they are seen (the same one wind); the same thunder at the same moment for two players at the same distance.
- Every weather sound a row of `Family::Weather` and through the place (the medium rule of CLAUDE.md); each held to its numbers (level by rate, spectrum,
  delay by distance and air), as phase 7's sounds were; the owner's ears when they choose.
