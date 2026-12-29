# 21.12 The made sounds beside real recordings

2026-12-29. The pass before this one ([11](11-held-to-the-real-thing.md)) had held wind, leaves, water and surf to how such sounds are known to go, for want of a recording free of terms.
The owner, asked whether a few could be fetched: "Yes, fetch some". Ten were, all public domain (CC0), all from freesound.org; they are for measuring only: none is in the game, none in the repository
(kept in `stargate-build/sound/recordings/nature`, `from.txt` with them).

| What | Its page there |
|---|---|
| Wind over a plain; the same, strong | 139337, 167684 |
| A tree's leaves close by; pines in a strong wind | 523389, 202989 (and reeds, 483123, of the birds' list) |
| A soft stream, a gurgling brook, a mountain river | 433589, 642776, 414906 |
| Surf on pebbles, small waves on sand, a great surf afar | 121102, 352356, 426074 |

## How each was held to its own

Three measures, the same for the recording and for what the game makes, both as one ear has them (the wind's four sides together, a bank's three places):

- **Its colour**: how loud each octave is beside the loudest, 250 Hz to 8 kHz (from 63 Hz for the far surf).
- **How it comes and goes**: by how much an octave changes from one 0.04 s to the next, and one 0.17 s to the next.
- **Its grain**: whether single drops, knocks or bubbles stand out within a tenth of a second (3 is an even noise; the more, the more they do).

Two stretches of one recording are within 2 dB of one another, two recordings of one kind within some 5: nearer than that is luck, and not looked for.

## What was wrong, and what it is now

Octaves are 250, 500, 1000, 2000, 4000 and 8000 Hz, dB beside the loudest.

| | The real one | It was | It is |
|---|---|---|---|
| **Open wind**, 7 m/s | 0 −3 −8 −13 −20 −28 | 0 −1 −5 −11 −23 −37 | 0 −2 −5 −9 −16 −29 |
| **Pines**, a strong wind | −4 −2 0 −6 −17 −25: a roar near 1 kHz | a hiss at 2 to 4 kHz | −6 −1 0 −4 −13 −26 |
| **Leaves** | −3 0 −1 −3 −3 −3: a rush, a fine crackle over it | crackle alone, nothing under 1 kHz | −3 0 −3 −4 −3 −5 |
| **Reeds** | grain 3.9 to 4.9 | far too uneven, 8.5 | 3.7 to 4.7 |
| **A brook** | −15 −3 0 −1 −4 −6; it changes by 1.7 dB | it changed by 4.7: single bubbles in a hush | −17 −5 −2 0 −2 −8; by 2.0 |
| **A rapid** | −13 −4 0 −3 −7 −12 | 0 0 −3 −6 −8 −15: a rumble | −10 −6 −1 0 −3 −8 |
| **Shingle** | grain 3.7 to 4.6: a clatter of thousands | 20 to 33: a few pebbles rung one by one | 3.6 to 3.7 |
| **Sand** | grain 3.5 to 3.9 | bubbles too loud, too few | 3.2 to 4.2 |
| **A great surf afar** | 0 −6 −9 −13 −17 −24 | a hole at 500 Hz, as much hiss at 4 kHz as at 500 | 0 −5 −6 −10 −15 −19, before the way takes its part |

- **The leaves' grain was not wrong**: one side alone is very uneven, but the game plays four, and those together are as even as a tree is.
- **The open wind was dulled as if it came from hundreds of metres off**, as all that is wide is, by the air's way. It blows at one's own ears: nothing is taken from it now (`score/airs.rs`).
- **A plain's grass hissed as loud as its wind.** On a plain as recorded what lies over 4 kHz is some 20 dB under the wind's body: grass, meadow and heather are 5 to 10 dB quieter (`blown::heard`).
  What each side speaks with goes by how much grows there, as before.
- **Waves on rock** were the only ones hissing up to where nothing is heard: their spray has less and less at the top now, as the others' has. No recording was fetched for them.

Two of the tests' old limits were wrong by the recordings, and are changed: needles are no longer far higher than twigs in a strong wind (a real pine is near 1 kHz), and a rapid is not steadier than a brook.

What holds it: `sound/tests/beside_real.rs`, each measure of each beside the recording's figures, written there; `sound/examples/places.rs` writes whole places as they are heard, `textures.rs` each sound bare.

**As loud as before**: half an hour of play is −23.6 LUFS in Normal (−23.7 before), no peak over −4.5 dB; the ships' passes and the gate hold by their own tests.

**It costs what it did** (timed alone): the fullest scene 4.25 % of a core through headphones (4.26 before), 4.12 in 7.1 (4.11), 5 at the most; a wood at dawn by a brook 1.84 (1.79). A brook's reach is
the one dearer thing, 0.29 a point where it was 0.17: more bubbles ring at once.

## What no measure tells

- Whether they are pleasant for an hour: the measures say that a sound could be the real one, not that it is a good one of its kind.
- **Our far shore comes and goes more than that surf did** (2.6 dB from one second to the next against 0.8): it was miles of beach at once, ours is one whose waves are told apart. Left so.
- Snow, sand blown, a gully, rock edges, lapping, and all that lives were not held to recordings: none was fetched.
