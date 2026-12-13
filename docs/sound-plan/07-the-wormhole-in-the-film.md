# The wormhole in the 1994 film, heard closely

The owner, of the tunnel's first sound (2026-12-13): "a really good first shot, but still needs some improvements, listen closely to the sound on the 2nd example of the
video (from the stargate movie), there's a lot of details missing for us". Then the stars that close in half way were added to the trip (docs/WORMHOLE_PLAN.md, section 5): the
sound has to follow them too. What the tunnel already had is in docs/WORMHOLE_PLAN.md, section 11; this part is the film's clip taken apart, and what was made of it.

## How it was taken apart

The clip's sound (28 s, from the face meeting the surface to the white at the end), with tools written for it (no recording of it is kept in the repository):
spectra a few milliseconds apart, each tone followed through time, the two sides compared, the same moment measured against the others.

**The show's first episode uses the film's very effect**, 4.3 % faster and higher (a film's 24 pictures a second played at Europe's 25), found by laying one on the other
at every speed and pitch: the stars' first sound, the bands' coming and the clouds line up to within 3 ms once slowed back. Continuum has part of the clouds too.
So what the two have in common is the effect itself. **What only the film has is its music** (David Arnold's score): the short pings in the first tunnel, the tones that sing
and glide over the stars, the notes over the clouds (943, 1180, 1221, 1367 Hz...), the moan at 800 to 950 Hz, the note falling from 1115 to 1064 Hz under the light at the end.
None of it was made at first; the owner then asked for them all the same (below, "The second listen"). Patches with straight edges above 8 kHz are the recording's own compression.

## Moment by moment

Times from the face meeting the surface. "Over the tunnel": against the tunnel's own level at that pitch.

| s | Seen | Heard (the effect) |
|---|---|---|
| 0.15–3.9 | the face through the surface, slowed | water: splashes up to 8 kHz, gurgles of 30 ms at 400–2500 Hz, a hiss rising to the step |
| 3.95 | through: white, streaks | **a zip**: a buzz on about 780 Hz, its harmonics from 2.3 to 10 kHz, each plunging some 12 % in 50 ms, the high ones gone in 0.1 s, the low in 0.25 |
| 4.2–5.1 | the streaks | **a whoom**: tones at 260, 300 and 400 Hz, wavering, 13 dB over the tunnel at its height (4.8), going from left (−9 dB) to right (+8 dB) |
| 5.4–6.1 | the tunnel opens | **the deep swell**: 30–90 Hz, 10 dB over the tunnel |
| 5.3–10.7 | the soft tunnel | **swoops** about every second: the 1–3 kHz part climbing from 1.4 to 2.3 kHz in 0.4 s and back in 0.45, 6 to 10 dB up and down; **a jet** in the highs, a comb whose teeth are 0.1 to 0.6 ms apart, sliding slowly |
| 10.85–11.5 | white, then black | **into the dark**: the lows (30–250 Hz) up 10 dB for half a second, then the mids 8 to 10 dB down, the highs 10 |
| 11.6–12.4 | the first stars | **a metallic swell**, as a cymbal played backwards: some twenty tones that make no chord, 2.5 to 13 kHz (2550, 3038, 3211, 3677, 3824, 3991, 4337, 4744 to 4801, 5708, 6036, 6461, 7173, 8677, 9654 to 9845, 10427...), a few gliding up 1 to 2 % |
| 12.2–16.4 | the ring, the slit | **a sizzle**: a smooth hiss at 5 to 10.5 kHz, 7 dB over the tunnel's highs, slowly swelling; a low hum at 90–180 Hz stays; the mids 8 to 10 dB down |
| 15.6–16.3 | the bands close in | **a broad whoosh** at 1 to 5 kHz, rising |
| 16.4–16.6 | the last stars go | **a swish** falling from 9.5 to 6.5 kHz |
| 16.6–25.6 | the clouds, the light | **glassy ringing**: narrow bands at about 5.9, 6.5, 6.7, 7.25, 7.9, 10.2, 10.7, 11.3, 13.1 and 14.4 kHz, each sliding into place in a quarter of a second, held up to a second, fading; **big whooshes** every half second to second, sweeping from 1 kHz up to 5–9 kHz and back; once a buzz like the zip, on 837 Hz; all of it swelling and sinking two or three times slower than the tunnel |
| 25.8 | white | a low blow, 40–500 Hz, over a second |

## What was made of it (2026-12-13)

All by code, in `web/src/lib/wormhole/sound.ts`, played by `tunnelSound.ts` in step with the trip (docs/WORMHOLE_PLAN.md, section 11):
- **stepping in**: the zip (`zip`), the whoom (four wavering notes, the two highest drawing together, going from left to right, held to 1.2 s), the deep swell at 1.7 s;
- **the tunnel**: its air given the jet, its delay sliding from 0.08 to 0.56 ms and back over the loop, each side its own way. Its swoops are the whooshes the bands of light already
  had, about one a second;
- **half way** (`slitSound`, made for each trip and each time the stars come, at their pace): the blow as the tunnel's mouth goes by; the swell, 40 to 55 tones from 2.5 to 10.5 kHz,
  the higher the later, each blurred and fluttering; the sizzle and the hum until the last star; the rush rising from 1 to 3.5 kHz over the last stars, the swish as the last goes;
- **its walls** (`slitLevels`): from the mouth on, their sound 8 dB down and the rumble 5, no whoosh at all, as no band of light is drawn there; back with the bands;
- **between the bands**, a loop of 8.7 s (`cloudLoop`): the tunnel's roar brighter, swelling three times slower; whooshes every half second to second, up to 4–9 kHz and back, a fifth of
  them sharp; wide glassy bands (mostly 5.9 to 8 kHz), two to four at a time, sliding into place; once, the buzz on 837 Hz;
- **the tube closing round one again** while the world isn't there (`closeSound`): a sweep from 5.2 down to 1.3 kHz over its 1.6 s, a soft blow as it is round.

The water is the recorded splash the game plays as one touches the surface (`sounds.ts`, `travelWormhole`): nothing more of it.

**Measured against the film**, each part against its own tunnel, half octave by half octave (a whole trip mixed by code as the game plays it, the world there at 3 s, then at 20 s):
the whoom, the dark, the stars, the rush and the clouds within about 3 dB of the film's from 90 Hz to 11 kHz, but for these: the stars' swell 4 to 6 dB strong at 2.8 kHz and weak at 4 kHz;
in the dark, 1.4 to 2 kHz 5 dB under the film's (its tunnel had just flashed white); the clouds 3 to 5 dB bright from 5.7 to 8 kHz; our step's highs 4 to 8 dB over the film's, as our picture's
streaks are. Then **walking through two dialled gates** in Edge, recorded from what the page played: in step, no fault, the mids 8 to 9 dB down where there is no wall, no whoosh
there, the swell 9.5 dB over what was before it, the blow 5 to 9 dB over the lows before it. The owner listened to it then.

## The second listen (2026-12-13)

The owner: "The sound still lacks punch. Entering the gate isn't right, existing it isn't right either, and it sounds a bit too quiet and simple during the trip. Again refer to
the movie's sound, there's like eerie voices far away but still loud etc, it gives presence and feels like you're actually traveling through space", with a minute of sound
called "All Stargates wormhole (vortex)". Laid on the first recording: its first 22 s are the film's trip, the same sound, cleaner; 22 to 30 s Continuum's; 30 to 55 s a show the
first recording lacked, its tones many and close together from 400 Hz to 1.5 kHz, with whistles falling from 3 to 1.3 kHz.

**The voices**, followed finely in the film's trip: single tones, 473 Hz wavering ±1.6 % 6.6 times a second, on the right; 600 Hz held steady, on the left, with 1192 Hz over it
(its octave) wavering ±1.2 % 7.8 times a second; the moan, two tones near 835 and 950 Hz warbling against each other some 8 times a second, on the left, as loud as the roar's
peaks. Voices as a singer's are: a tone, its vibrato, now and then its octave, coming and going over a second or two.

**How loud**, walking through a gate: the tunnel was only 2 dB over the world one left (its gate open), the stars none, stepping in 8: in the films the trip is the loudest of all.

**What was made**:
- the far voices, a loop of 18.7 s (`voiceLoop`): sixteen tones from 450 Hz to 1.6 kHz, a few up to 2.4, wavering 5.5 to 8 times a second by 0.6 to 1.8 % or held steady, half
  with their octave, to the left and to the right in turn, some gliding up into their pitch; two moans; three whistles falling. Given back by a space 3.2 s long, round the loop's end,
  4 dB louder than what comes straight: far, but loud. In the tunnel at 55 %, round the stars and between the bands whole (`slitLevels`);
- the tunnel's body swoops about once a second, 1.4 to 2.3 kHz and back;
- stepping in: a deep blow at once (the gate's hum stops then: nothing low was left), a rush pulling one in from 200 Hz to 3.5 kHz, the whoom 2 dB stronger; the roar there at 75 % at once;
- coming out: a rush climbing into the light, a deep thump and a crack as all is white; then, as the world shows, the gate's own recorded sound as one steps in (below);
- all of it about 9 dB louder, held in by a compressor (16 dB down, 3 to 1).

**Measured walking through two gates**: stepping in 14.5 dB over the world one leaves, the tunnel 9, the stars 6, the rise to the white 11, the white and out 14; its loudest
sample 10 dB under the most (the game's volume at half); in step, no fault. Against the film's tunnel, ours is now 5 to 9 dB under its level in the recording (it was 12 to 14).

**Then the owner, in the tool:** "Save as new defaults" with the rumble 11 dB up, stepping in 10, the stars 9, the clouds and the voices 8, the body and the whooshes 6, the air and the
streaks 4 (`web/src/defaults/wormholeSound.ts`, with the trip's own numbers): louder still, as they want it. And: "The water drop sound at the end needs to go and be replaced by
the sound made when entering the gate (we have it in 2d I think)". So the splash and the bubbles are gone; the tunnel plays the gate's own recording as one steps in
(`sounds.ts` travelWormhole, one of seven for each trip), set on the audio clock ahead. First set as the world shows, 0.3 s after the white; then the owner: "The white flash
at the end is supposed to be when you exit the arrival gate, synced". The flash takes under a tenth of a second (the end from 3.6 to 1.4 radii off at the trip's speed); each
recording is quiet for 0.15 to 0.22 s before its burst, so it is started that much ahead, measured on the sound itself (`burstOf`: the first 5 ms at a quarter of its loudest).

- **Its moment.** The white is told ahead, as soon as the world is there, and what is heard of it set by it: a world there just as the tube should have closed round one again
  after the stars (the plan counting it closed, its bends still drawn wider) had the white come 0.22 s after the plan, too late to be put right. Its moment is now followed
  ahead as the trip's steps will take it (`trip.ts` `whiteFrom`): within a picture for worlds ready at any moment, saying their time right, too soon, or not at all (1,692
  trips at 30 to 165 pictures a second; it had been 0.22 s off in a window of 2.5 s, about when a 3D world is there). Walked: the burst within 10 ms of the flash.
- **How loud.** At the gate's own level, as stepping in, it was 5 to 18 dB under the tunnel at the flash in every band (with the saved levels): synced, and not heard. It goes
  through the tunnel's own level and its compressor (`SURFACE_LIFT`): 6 to 8 dB over the tunnel in its body (150 to 400 Hz), level with it to 2.5 kHz, the peak there as it
  was (held in with the rest); the "Coming out" slider over it, and the gate's trim in the game's mix.
