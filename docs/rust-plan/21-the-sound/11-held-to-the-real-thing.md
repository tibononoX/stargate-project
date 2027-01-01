# 21, part 11: held to the real thing

Part of [the sound, held against today's games](../21-the-sound.md), after [what was built since](10-what-was-built-since.md). The owner, 2026-12-29: "Do a whole pass to improve every aspect of our sounds,
making them more realistic, but don't touch the stargate, DHD or the ships". So every sound but those, and the ride through the gate, which is on hold.

## How each was judged

Not by ear alone: each lasting sound was written bare, and a boot on each ground (`sound/examples/textures.rs`), and three things measured of it, before and after.

- **How it comes and goes at each pace**, once in four seconds to sixty times a second, band by band: a real wind, a real brook change at every pace, great and small; ours changed at one or two and were a hiss in between.
- **How uneven its grain is**: a few loud among many faint, as real drops, leaves and bubbles are, or all alike.
- **Its colour by octaves, and how long it lasts**: the made boots beside the real pair the game already has (`sound/recordings/takes/steps`), on eight grounds.

## What was wrong, and what was done

| | It was | It is |
|---|---|---|
| **The wind over the land** | One band of noise on two slow turns: from a quarter of a second to the next its highs moved by 1 % | Four bands, buffets, body, torn air, breath, each on eddies of its own that break from great to small; its whistle comes and goes with a buffet |
| **One's own wind** | None: a run was as still as standing | At one's ears, a run's and a fall's own way through the air (up to 9 m/s; none carried, none in a ship) |
| **Leaves, grass, twigs, sand** | A side fluttered as one branch; all touches near one loudness | Five branches a side, each by itself; most touches faint, a few loud |
| **Brooks, rivers, breakers, surf, the open sea** | Rush, splashes and foam steady, or all together | Each of the three tumbles by itself; foam's bubbles a few loud among many |
| **A wood's air** | None: a bird called in a wood as over a plain | Trunks and leaves give back a dull soft tail, over in a second, the more the farther the call; none in the open: no late echo |
| **What is far off** | As steady as at one's feet | Wavers, its highs more, by how far and how hard it blows, each sound by itself |
| **The made boots** | Over in a third of a real step's time, a hole from 200 to 700 Hz where a real one is loudest, too bright on rock | The sole gives there; what was moved comes to rest over a quarter of a second; hard ground keeps no more highs than rubber leaves. A step on grass lasts 112 ms by the same measure, a real one 104 (it was 55) |
| **Crowds of insects, frogs afar, wings** | Level for minutes; a wing's tone still | The air between moves them; a bee is nearer and farther, its tone strays |

**Left as they are**: the night's callers and the rare sounds (each already its own draw), what lives as nothing on the Earth does, flocks, breath and cloth, all the recordings.
**The gate, the DHD, the ships**: their files and makers untouched, and `sound/tests/airs.rs` holds that the air and the woods do nothing to them.

## What it came to

- **As loud as before**: a half hour of play is −23.7 LUFS in Normal (−23.8 before), no part of it more than 0.6 dB from what it was, no peak higher.
- **A ship's pass is as it was**, to the tenth of a dB, by the same test on the game without this work and with it. The first try was not: the new wind counted for less where a place tells of no side it blows
  from, the ear got used to a quieter place, and all else was let out a little otherwise. What the ear is used to sets everything's level: a change to any wide sound is to be checked on the ships and the gate too.
- **It costs what it did**, timed alone before and after: the fullest scene 4.26 % of a core through headphones (4.23), 4.11 in 7.1 (4.09), 5 at the most; a wood at dawn 1.79 (1.58), for what its trees give back. The new wind's bands
  are worked out side by side (`Biquads`), so it costs less than the old one did.
- **Heard in an open copy**, by its figures: a jungle at dawn stood in, then run through (steps at 58 dB, one's own wind at 40), the open sea, a wet range under its insects; on world 28 a quick river from some ten metres off, then walked up to (its bank 54 dB, then 64).

## What no measure tells

- Whether a wood's tail is right or too much: `WOODS` (75 m: how far off the tail is as loud as the call) in `sound/src/score/airs.rs`.
- Whether what is far wavers too much: `WAVERS` (3.6 dB) there.
- Whether one's own wind at a run is pleasant for minutes on end: `OWN` there.
- Nothing free of terms was at hand for wind, leaves, brooks and surf: they were held to how such sounds are known to go, not to a recording. Ten were fetched the same day, on the owner's yes, and settled it: [12](12-beside-real-recordings.md).
