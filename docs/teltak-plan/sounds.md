# The Tel'tak's sounds

Part of [the Tel'tak](../TELTAK_PLAN.md) (T6, "heard") and of [the sound's plan](../rust-plan/21-the-sound.md). By Game - Sound, begun on 2026-12-28.

The owner, 2026-12-28, with a cut of the show of 3 min 41: "Here's some sound samples I tried to get you for the new Tel'Tak (very hard to get ones plus there's music on top so I'll try to
describe)"; "I hope these help, it's very hard to get decent samples for the Tel'Tak". Kept whole: `clips/sounds-the-owner-s_tel-tak-sound.mkv` in the owner's references (tags Tel'tak, Sound).

**Made anew from what is measured there, as the jumper's are** (`sound/src/craft/made.txt`): the music lies over nearly all of it, so none of it can be played as it is, and nothing of the show goes in the
repository.

## What the owner named, and what is measured there

Times as the owner gave them, mine beside them where the sound is a little off. "Music?": not told apart from it.

| At | The owner's words | Measured |
|---|---|---|
| 0:09, 0:23 | Main hatch opening | A low knock (90 Hz) at 0:10.6 and 0:24.7, then 3.2 s of a broad, gritty slide, as loud at 90 Hz as at 8 kHz; the same both times |
| 0:33 | Uncloaking | At 0:32.4 a hiss over 3 kHz, 25 dB up in a tenth of a second, gone in 0.6 s, its lows some 6 dB up with it; again fainter at 0:34.3 |
| 0:47, 1:18, 1:29 | Inside hum (mostly bass, round hum) | A note at 40 Hz (37.7 to 40.4 by the scene), 25 dB over what is round it at 1:18, two weaker by it at 48 and 59, so that it turns slowly; soft noise from 25 to 250 Hz. And a faint ring on the multiples of 51.1 Hz: 306, 460, 614, 767, 920, 1228. It is there at 0:47, 2:06, 2:29 and 2:50, scenes of several episodes: the ship's, not the music's |
| 0:50 | Taking off | A broad roar, level from 60 Hz to 5 kHz within some 10 dB; notes at 65, 130, 195, 261 (music?) |
| 1:06, 1:22, 2:25 | Fly by | A swell of some 3 s, 15 to 25 dB up at its height, its highs coming last and staying longest |
| 1:37 | Out of hyperspace and fly by | A burst at 1:38 level from 60 Hz to 3 kHz, notes at 81 and 161; the ship by at 1:39.7 |
| 1:58 | Manoeuvres | Surges of 0.5 to 1 s between 90 and 350 Hz, 10 to 15 dB up, next to nothing over 2 kHz (some may be the mines) |
| 2:29, 2:46 | Key presses | Three blips of 30 to 40 ms end to end: a pair (7.9 and 8.7 kHz), a comb (4.37 to 5.46 kHz, 272 Hz apart), a comb (6.17 to 7.72, 386 apart); the second time all of it at three quarters of that |
| 2:29, 2:48 | Power up | 0.35 s after the keys a knock (1.4 to 2.8 kHz, 0.25 s); then notes that climb together, from 223 to 295 Hz, 390 to 458, 1030 to 1230, over a roar that swells |
| 2:36 | Power up fails | At 2:36.4 a crackle from 2 to 8 kHz; then notes that fall, 650 to 300 Hz in 2 s, and the roar dies from its highs down |
| 3:01 | UI sound | At 3:02.9, four blips 45 to 90 ms apart: 2.46, 3.27, 5.25, 5.74, 7.37 kHz at once; 11.9; 2.42, 3.67, 9.77, 11.0; 5.32, 10.6. The same at 2:33.1 and 2:51.3. At 3:00.7 it is somebody who speaks |
| 3:07 | Slow fly by | Lost in the music |
| 3:21, 3:37 | Fly by, slowing, hover on the ground | A roar level from 60 Hz to 1.6 kHz, 5 dB less at 4 kHz, 20 at 8; the same as taking off |

## What it is to be in the game

- **Its hum in its cabin**, the 40 Hz and its two neighbours, the soft noise, the faint ring; **its roar** from outside, that swells as it is pushed. A fly by is that roar going by, by the way every sound travels there.
- **Its power**: the keys in the cockpit, the knock, the notes that climb; going down, the notes that fall.
- **Its hatch**, as long as it moves in the game (what slides aside, 1.6 s, then the hatch, 3.6); the hold's door, of which there is no sample, a shorter one of the same kind.
- **Its wings and its skids** (4.4 s): no sample either; made of the hatch's grit, lower, under a surge of the manoeuvres'.
- **Its screens**: the four blips as its mode changes.
- **Kept here for when the game has them**: the cloak and hyperspace.

## Where it stands

Measured and made on 2026-12-28 ([the ships heard](../../rust/docs/systems/the-jumper-heard.md)): each ship's own in one place (`rust/sound/src/craft/ships.rs`), its notes and noise in `teltak.txt`; the jumper's as they were, but its engine louder and its wind quieter from outside, asked for the same day. Heard in an open copy by its figures; not by the owner yet. Judge first the wings and the hold's door, that have no sample.
