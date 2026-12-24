# 10. The sound, reworked

Part of [RUST_PLAN](../RUST_PLAN.md). The owner, 2026-12-17: "Phase 7 implements sounds, can we lay out a rework for this as well, since our current engine is lacklusting?" **Agreed the same day, as groundwork**: "I would mostly lay the groundwork of sound for now tho, weather will be a thing of itself
so let's not work on any weather related thing for now, the current version has ambient wind & animals for each biomes, we'll keep it as this for the new version too, but with the enhancements you listed and the better framework, leaving place to expend later on when weather will be worked on".
**Where it stands**: the groundwork was built on 2026-12-21 (the four steps of "How it goes in phase 7"; the crate `sound`; its figures in [part 06](06-the-phases.md), "Phase 7"). Left: the owner's ears on it, its cost timed again on a quiet machine, the tunnel's own sound ("Ready to play"), the wind of a true weather. **A deep research on what it lacks was asked for on 2026-12-23** (the owner: "what our game lacks for industry standards, and how we can improve it, having better sounds for ambient etc, localized, what should each biome sound like"), with an audio tuner in the Ascended Editor: done, its plan agreed ([21](21-the-sound.md)). "Today" below is the web game's sound; hours are guesses. What was read: the code and [SOUND_PLAN](../SOUND_PLAN.md); nothing was listened to.

**In phase 7**: the framework (1 to 3 below), and on it today's gate, jumper, steps, screens, and each biome's wind and animals.
**Not in it**: rain, hail, thunder, storms, squalls, snow falling. They come with the weather, in a plan of its own; till then they are not heard in the Rust game. **The sounds themselves are not made again** either, but where the new framework shows one up as poor.

## What holds today's back

| | Today | What one hears |
|---|---|---|
| Place | The gate, the DHD, his steps and the living things have their way round the ear. The wind, the sea, water, thunder's roll and other players' steps have not, or not wholly (sound-plan 06 and 08, "Next") | The world is a backdrop, not a place |
| Loudness | One limiter over the planet's whole sound, then the rest added; the trip has another of its own | The quiet and the huge end near each other: a kawoosh or a strike does not hit |
| Weight | Nothing is made for the lowest octaves alone | Engines, thunder, the gate and landings lack a body |
| Walls | Echoes by one made-up room a world, kept as one moves | A valley, a wood, a cockpit sound much alike |
| What hides | Hills dull the gate's way; nothing else is asked what stands between | A thing behind the ship or a rock sounds as if in front |
| Matter | All but some 40 short clips (gate, DHD, alarms, rings) is made by code | Wind, rain and engines go on for ever without a loop, but hits, animals and steps can sound thin |
| Engine | The browser's nodes, on its clock | Hard to add to: each idea costs nodes, and the kinds are the browser's |

## The design

**Three layers, each alone**: what sounds (the game), how it gets to the ear (the place), how it is mixed (the mixer). Today they are one.

### 1. How it gets to the ear

For each sound that counts, some ten times a second on the pool, never on the sound's own thread:

- **The straight way**: how far, the air's thickness and damp, late by the speed of sound there; a bend in pitch as it passes.
- **What hides it**: rays to it through the land, rocks, trunks, ships. Half hidden is duller and quieter, not cut. Behind a ridge it comes over the top, from there.
- **What sends it back**: rays out from the ear find the ground, slopes, trunks, walls, water; they give the first echoes, each from its side, and how long the tail is. One rule for a valley, a wood, a cave, the cockpit, the gate room: no list of rooms.
- **None without air**, but through one's own body, the ship's frame, the ground under the boots. Under water by where the ear is.

### 2. Wide things are wide

The wind, the sea, woods and rivers are not points. Each is heard from the land that makes it, as sides round the ear that turn with the head (ambisonics): the surf as a line along the shore, a river along its bed, leaves overhead from the canopy. A waterfall and a geyser stand where they are. Phase 7 does it for what today's biomes already sound: their wind, their animals, their water.

### 3. The mixer

Ours, as [part 04](04-the-living-parts.md) has it (48 kHz, blocks of 128, eight voices at a time), and:

- **Real loudness**: every sound has its level at one metre as in the world, from a leaf to a strike. The ear then gets used to it, as the eye does to light: after a storm a wood is silent for a moment. A setting says how wide it goes (Night, Normal, Cinema).
- **What matters is heard**: the sounds that count most at the ear keep their voice; the rest are counted but not played. Nothing is turned down by a squeeze over all.
- **The lowest octave** has a way of its own: engines, kawoosh, thunder, landings, and the subwoofer where there is one.
- **The end**: headphones by HRTF, or speakers, 2 to 7.1. The set of ears is chosen by the owner.

### 4. Room for what comes

- **A sound is a row in a table**, not code: its source (made, or recorded), its level at one metre, how wide it is, its ways (point, wide, in one's own body), what drives it. A new one is added without touching the mixer.
- **The weather has its place kept**: a family with no sounds yet, driven by what the weather will say (how much, how big the drops, the wind's gusts, a bolt with its place and hour). The wind is asked by place and hour, `wind(place, hour)`: its speed and its way, so that gusts and storms only change its answer. **To be made in step 3**: today's 3D game has a steady breeze of 6 m/s, whose speed follows the spot (height, ground, crest or hollow: `spatial/air.ts` `breezeAt`), but its way is one number, the same everywhere (`hearing.ts` `BREEZE_WAY`). The planet's own winds by latitude are worked out for its climate (`climate.ts` `windAt`): its way comes from them. Still steady in phase 7, no gusts. The 2D game's weather has gusts and a way for the gate's place alone, its rules already in Rust (`rules/src/weather/wind.rs`): for the weather's plan to take or leave. Rain on each cover, and thunder from its bolt with its roll off the slopes, need only what 1 to 3 give.
- **A recipe** for each: a sound, a family, a recording.

### 5. Recordings

The owner, 2026-12-17: fine "as long as they respect the show's audio print and don't cost anything financially, and sound realistic and good to the ear". So each one:

- is free, and free to ship in a public project: CC0 or public domain first; one that asks to be named, only if the credits' page names it. Where it is from and its terms are written beside it;
- is not taken from the show: it is held beside the show's sound by ear and by its spectrum, and kept only if it belongs there;
- is clean: no hiss, no music, no voices, no echo of another place, for ours is added;
- is heard by the owner before it stays. Never the same twice in a row (pitch, start, order).

In phase 7, few: where a step, a hit or an animal sounds thin once placed. Today's 40 clips are kept.

## How it goes, in phase 7

The sound holds no other phase back, and no picture is compared with it: **so the engine is upgraded as it is moved**. Today's says what is heard and when.

| | Step | Ends when | Time |
|---|---|---|---|
| 1 | The mixer, headphones and speakers, real loudness, the low way, the table of sounds | a test scene plays an hour with no gap, under 5 % of a core; **the owner chooses the ears** | 2 to 3 h |
| 2 | The ways to the ear, rays, echoes by the place | one shuts the eyes in a valley, a wood, the cockpit, and tells which | 2 to 3 h |
| 3 | Each biome's wind, animals and water, from their land | the sea is heard on its side, and stays there as the head turns | 1 to 2 h |
| 4 | The gate, the jumper, steps, screens, moved onto it | each beside today's, the owner's ears | 1 to 2 h |

**In all 6 to 10 h**, where phase 7 had 3 to 5. Steps 1 and 2 need no land drawn: they can go beside another phase, in a session of their own.

**Checked by itself**: scenes rendered to files, their loudness, spectrum and left against right held to what is written; no gap, no click; no sound without air. **Not by itself**: whether it is good. A page of pairs, today's and the new, for the owner to listen to.

**Risks**: rays too dear (fewer, or over more time: one hears it late by a tenth of a second at most); HRTF that does not suit one's ears (several sets to choose from in the settings); more weight that tires (the loudness setting, checked over long listening).

## Later, each with the owner's OK

1. **With the weather**: rain, thunder, storms, snow, in the place kept for them.
2. **Families made again**, one finished before the next, recordings and made sounds together: the gate (weight under its clips, the ground shaken), the jumper (by throttle, strain and air), steps (heel, sole, what lies on the ground), water (by how fast and over what), animals (calls answered, hushed as one comes near).

**Item 2 was taken up on 2026-12-23** by [21, the sound held against today's games](21-the-sound.md), where it now stands: its water and steps are that plan's steps S4 and S7, in the game since 2026-12-24, its animals S5, S6 (the night's, in the game) and S8. That plan also found what this groundwork is not told: the sound hears one biome and one ground a world, and reads nothing of the map's 32 covers, rivers, lakes and placed trees ([its part 1](21-the-sound/01-what-we-lack.md)). The gate and the jumper were made better there too, on the owner's word of 2026-12-24 (S12, S16).
