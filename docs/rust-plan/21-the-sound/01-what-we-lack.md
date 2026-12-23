# 21, part 1: what we lack

Part of [the sound, held against today's games](../21-the-sound.md). The Rust game's sound as it is on 2026-12-23, point by point beside what good games do, and
for each gap how much a player would hear it. Marks: **[C]** read in our code or our systems pages that day; [R] a page read that day; [S] a search's summary
only, the page itself not opened; [M] from memory, a guess. The sources are named at the foot of [part 7](07-risks-ear-choices.md#sources). **Nothing here was
heard: I cannot hear. "How much a player hears it" is reasoning from what the sound is told, to be proved by the owner's ear.**

## What stands, and is good

The groundwork of [10-sound](../10-sound.md) holds up beside what was read, and none of it is to be made again [C: `rust/docs/systems/the-sound-mixer.md`,
`the-ways-to-the-ear.md`, `what-is-heard.md`, `sounds-made.md`]:

- **Loudness in the world's own units.** Every sound has its level in dB at a metre; the ear gets used to the place (up in 1.2 s, down in 12 s) and what it is
  used to comes out at -42 dBFS; 1 dB louder in the world is 0.4 dB out. This is the idea other games reach with a "high dynamic range" bus [M], built in from
  the start. Few small games have it.
- **A medium for every sound**: the air's density and its damping of the highs (ISO 9613-1), none in the void, the body's own way, the deep way under 100 Hz.
- **Echoes by the place**: 64 rays once a second, a tail by the room's size and how shut it is, and none under an open sky, which is the owner's ear
  ("the open air is dry").
- **Beds in ambisonics turned with the head**, points through a model of the head or between speakers, 2.0 to 7.1.
- **Nothing loops**: wind, leaves, sea, surf, river, every call and every step are made by rule as they play, so no stretch of sound ever comes twice.

## The gaps, the one a player hears most first

| | What we lack | What the game does today [C] | What good games do | How much a player hears it |
|---|---|---|---|---|
| 1 | **The sound does not know the land it is on** | `desk/src/round.rs`: a place is sea if it lies under the sea's level; else its trees and grass are two numbers **by the world's one biome**, the same everywhere (`cover(biome)`). No river, lake or pond is told to the sound. The 32 covers of the map are never read. One's steps sound on **one ground a world** (`ground_of(biome)`) | The ambience is driven by the game's own data: Horizon Zero Dawn's "game-data-driven spawn logic places large parts of the content automatically" [R] | **Most of all.** One walks from a wood onto a meadow and down to a river: nothing changes. The stream one sees is silent. Rock sounds as grass. Every place of a world sounds the same |
| 2 | **Nothing comes from the thing that makes it** | A bird's phrase comes "from one of its places round the ear", drawn by chance; leaves are a wide bed on four sides; frogs a bed | Horizon spawns "virtual birds" by the environment detected, each keeping "a static world position" as the listener turns [R]; Unreal's Soundscape spawns sounds round the listener by rules, up to a set distance [R] | **Much, above all in headphones.** No tree one can walk up to and hear; a bird never where a bird could be; no pond that croaks from its side |
| 3 | **Nature is made by a few recipes** | 25 kinds of phrase made of notes, 8 choruses of pulses, wind and water as noise through filters; the only recordings are the gate's, the DHD's, the alarms' and the screens' (40 clips) | Recordings layered: Horizon's team went through 750 birds and picked a set for each habitat [R]; rain recorded on conifers, pines and palms apart [R] | **Much, for birds, beasts and steps**; little for wind, sea and insects, which are noise and pulses by nature ([part 2](02-better-sounds.md)). Only the owner's ear can say how thin today's are |
| 4 | **No weather in it, and life deaf to it** | The wind is steady, one way a world; `Family::Weather` is empty; `life.rs` waits for the weather | Rain by what it falls on and how hard, in real time [R] | Much. **It is the weather plan's work** ([rust-weather-plan/10](../../rust-weather-plan/10-sound.md)), not done again here; the line is drawn in [part 6](06-the-steps.md#the-line-with-the-weathers-sound) |
| 5 | **Life does not answer anything** | Phrases fall by chance (a rate, the hour, the season, the richness). No bird hushes as one comes near, at a kawoosh of 122 dB or under the jumper; none answers another | "Each bird is an interactive sound patch that monitors its surroundings" [R] | Middling, and it is what gives a made world away: birds singing through the gate's opening |
| 6 | **Things hide nothing** | The rays that hide and echo meet the land's coarse heights alone: not a trunk, a rock, the gate, the DHD, a wall of the jumper seen from outside | One ray a sound by default, with what is hidden dulled and three bands let through walls (Steam Audio) [R]; a trace, a low-pass and a level (Unreal) [R]; rooms joined by doors, the sound bent round the door's edge (Wwise) [S] | Middling near large things (behind the gate, behind a boulder, round the jumper), nothing in open land. Woods should dull what is far inside them: they do not, since the sound is told of no tree |
| 7 | **Loudness is never measured as others measure it** | No figure in LUFS anywhere; a soft guard (tanh) above 0.9 stands for a limiter; no true peak held | Console games are asked for -24 LKFS, give or take 2, measured over 30 minutes at least; -18 on portables [S: Sony's ASWG-R001, through an ITU report and blogs]; broadcast -23 LUFS and a true peak of -1 dB [R]; players' music services -14 LUFS [R] | Little if it happens to be right, much if not: a game far quieter than every other program makes one turn the volume up, then the kawoosh arrives. **Cheap to know**: a meter |
| 8 | **The mix has one rule** | The loudest at the ear keep the 24 voices; six volumes (the whole and five kinds); three ranges (Night 0.3, the default 0.4, Cinema 0.55 dB out for 1 dB in) | Priorities by meaning, not by level alone: what the player must hear first, other sounds lowered under it [M]; a priority by distance and a focus by where one looks (Unreal) [R] | Little today (few things sound at once). It grows with every sound added: a crowded dawn could steal the DHD's voice |
| 9 | **No rare event, no rule for silence** | Far beasts 0.7 to 3 km off are the only rare thing; a place's quiet is whatever is left | Layers by how often they come: a bed, placed voices, and one-off events minutes apart [M]; music and world "take turns" [R] | Middling over an hour's play: a place with nothing that happens once feels a recording, even when nothing repeats |
| 10 | **Ears that are a model, beds that are blurred** | Headphones: a model of a head (delay, shadow, a shelf and a notch), three sets; beds in first-order ambisonics, 4 channels | Measured ears (HRTF), one's own set loaded from a file (SOFA) [R]; first order is "quite low" in sharpness, exact over an area smaller than a head above 600 Hz, third order above 1,800 Hz [R] | Unknown until the owner hears the three sets. Up and down, front and back are where a model fails first [M]. Beds being wide by nature, first order suits them; it would not suit placed things, which are points |
| 11 | **Its cost is not known** | 3.6 to 3.9 s of a core a minute (6 %) for a full scene, measured on a busy machine; the aim is 5 %; its test fails until measured alone. In the browser the mixer runs on the page's own thread | Reflections traced live are "very compute-intensive" and get threads of their own [R]: ours are 64 rays a second where Steam Audio's guide sets 4,096 | Nothing heard, but every step below adds voices: it must be known first |
| 12 | **No way to hear a thing alone, nor to judge it** | Scenes rendered to files by tests (loudness, spectrum, left against right). No page to listen to a cover, an hour or one layer; **the owner has heard none of it in the Rust game** | A mixing desk beside the game: each layer alone, levels metered, changes heard at once [M] | The first gap to close: it is what lets every other be judged ([the tuner](../../ascended-editor-plan/10-the-audio-tuner.md)) |
| 13 | **No music** | None, anywhere | Music that follows the play, by pieces in sequence or layers added [R]; quiet music so the world is heard [R] | The owner's choice ([part 7](07-risks-ear-choices.md#the-owners-choices)). The show's own cannot be used |

Not found, and not counted as gaps until checked: **the pitch of what flies past** (no word of it in `score.rs` or `mixer.rs`; a point's delay line may give
it by itself as the distance changes: to be heard with a jumper flown by); **other players' sounds** (their steps, their jumper), which wait for the game to
have other players.

## What the gaps have in common

Three of the first five are one fault seen from three sides: **the sound was moved onto the Rust game before the Rust game had its land**. It still asks the
questions the older world answered (one biome, one ground), while the map now holds 32 covers by place, rivers and lakes with their flow, and every tree where
it stands. The first step in the game is therefore not a new sound: it is to tell the sound what the map already knows
([part 5](05-each-sound-from-its-place.md)).

The other large one is material: what a voice is made of ([part 2](02-better-sounds.md)), and what each cover should hold ([parts 3](03-how-a-place-sounds.md)
and [4](04-the-covers.md)).

## What is not a gap

- **A late echo in the open**: left out on purpose, by the owner's ear (2026-12-13).
- **Reverberation worked out beforehand and stored** (Steam Audio's bakes of 32,768 rays [R], rooms and doors laid by hand [S]): our worlds are made by rule
  and are whole planets; nothing can be laid by hand or stored a world. Rays at play time, few and spread over time, are the right way for us.
- **A sound engine bought or borrowed** (Wwise, FMOD): they are tools to place and mix recordings by hand. Ours is driven by rules from a made world, which
  is what they do least; and they are dependencies with licences. Nothing in this plan needs one.
