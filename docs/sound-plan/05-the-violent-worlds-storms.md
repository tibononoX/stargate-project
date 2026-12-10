# The planets' soundscapes (OK'd by the owner, 2026-12-05): The violent worlds' storms

A part of [SOUND_PLAN.md](../SOUND_PLAN.md), its index.

## Phases (continued)

**The violent worlds' storms** (the owner, 2026-12-07, of a ×5 storm: "too gentle and not scary enough, doesn't sound super
dangerous; in normal storms etc tho it's really good"): **done 2026-12-07.** Shared `stormPower` goes up to 5 (a mean wind of 50
m/s, gusts over 100, 270 mm of rain an hour), but every wind sound stopped growing at an ordinary gale's 22 m/s: there it stayed, flat,
half masked by the rain. Ordinary storms are left as they were; what comes on top starts past an ordinary world's worst (`furyOf`:
from a mean of 30 m/s, 80 mm an hour, a power of 1.5), grows with the storm, and is whole at the worst of a ×5 one.
- **The wind** (`tempest.ts`, `tempestVoices.ts`): a deep roar beaten by the eddies; a howl of three voices, two so close that they beat,
  climbing with each gust (an octave and more from a lull to a 60 m/s gust), a scream over them in the worst; the rain flung past in sheets. It
  follows every gust and lull, over some 15 dB.
- **Blows** (`tempestHits`, the same for every player): each strong gust lands as it rises, as the plants bend under it; trees
  break and come down where there are tall ones; stones and broken wood fly past the way the wind blows, some of it into the gate.
- **The sky** growls without a stop; the thunder is deeper and up to 7 dB louder; its hail
  denser, faster and higher, ice clattering on ice (first made deeper and slower, as bigger stones; the owner: "heavy hail storm sounds much higher pitched
  and fast paced"), big stones shattering close by (`shatter`; "still not as strong as I'd expect"): some 10 dB over an ordinary hailstorm, its peaks rounded off one by
  one (kit.ts `rounded`) so the limiter leaves its waves alone.
- **The rain** a deluge, its water coming down in masses; steady, its waves only adding to it (`rainInFury`; the owner: "I can't hear it enough in violent
  storms, it should be constant but amplify in waves like you did"): its highs some 10 dB over the rest between the gusts, as in an ordinary storm; it covers the howl
  in the lulls (the owner: "that's okay as long as it's realistic"). Trees, blown sand and snow, the surf and a cave's mouth louder with it.
- Measured (the mixer rendered offline, a jungle): an ordinary storm at about -29 dB; a ×2 one 3 dB over it; a ×5 one about 10 over it, 8 in its
  lulls, 16 in its worst gusts. All of it through the limiter then. The audio thread's load in the desktop app: 8.9 % against 6.3.
- The tester: the scenes "Violent storms (×5)", a slider in the weather by hand ("How strong its weather is"), each sound in "Every sound".
- Not checked: by ear; a phone; Firefox's load.

**The wind's change** (the owner, 2026-12-07: "hail during heavy wind storms sounds like it's coming in waves because the wind keeps
changing, actually a change of windspeed should influence rain and hail sound too, not just the speed itself but the CHANGE of it"):
**done 2026-12-07.** The front of a gust catches up with what falls ahead of it and gathers it; behind it the air spreads and thins it. So as
the wind rises the rain and the hail land in a sheet, louder, thicker and harder, and thin out as it drops (`sheetOf`, from `Conditions.change`),
the sheet coming from upwind and crossing to the other side. In every storm: next to nothing in a breeze, 4.5 dB up and 3 down in an
ordinary gale, 7 and 6 in a violent one. It follows the same gusts as the plants and the scene's rain. The tester: "Hail in a violent wind". Not checked: by ear.
The picture shows it too (the owner, the same day; docs/WEATHER_PLAN.md, "The gusts seen in what falls").

**Squalls, and a violent storm to be afraid of** (the owner, 2026-12-07, with a recording of a ×5 storm on a beach: "it's still not enough, not scary, not impressive
enough, and the gusts need to be more obvious, both in sound and visuals"; "on a beach front like this, crashing waves should be very loud"; and a clip of Star Citizen's
thunderstorms: "this is the kind of result we want for thunderstorms etc"): **done 2026-12-07, for the owner to listen to.** Their recording sat between -28 and -36 dB, one gust
fading. The clip (measured as it played, nothing of it kept): never under -22 dB; its thunder rolls on at -14 dB for 5 to 8 s, a fresh boom every half second, its peaks at full
scale; nearly all of it between 60 and 500 Hz, the thunder heard up to 1 or 2 kHz, the steady rain alike in every octave up to 3 kHz and falling off above. What changed, on violent worlds only but for the surf:
- **Squalls** (shared `squallsBetween`): past any ordinary gale the wind no longer swells and eases, it strikes: up in half a second to about twice its mean, held
  one to three seconds, then down to two thirds of it until the next, some seven a minute. The plants, the rain and the sound have the same ones.
- Each is heard coming for two seconds from upwind, a deep roar closing in, then lands in uneven blows (`slam`); the biggest wring the gate's own metal (`strain`). The wind's
  roar and howl go from -32 dB in a lull to -15 in a squall (`blowing`), followed every quarter of a second. Full from a mean of 40 m/s, no longer 52.
- **The rain** has weight, not hiss: its body back, less over 5 kHz, constant as before.
- **The thunder** held (`heavier`, below), less of it lost on the way; its cells within
  2.2 km and three flashes in ten to the ground (shared `stormFlashes`; never two within 900 ms).
- **The sea** (`seasOf`): by the mean wind, not each gust. On every world a gale's waves are 5 dB louder; a hurricane's 18, deeper, longer, a second one breaking between two.
- Measured (the mixer rendered offline, the same beach storm): -17 to -22 dB in the lulls, -10 to -13 in the squalls and under the thunder, peaks at full scale through the limiter; under a
  hundredth of a percent of the samples over it at full volume. The sound's work: 3.3 s for 40 s of it, rendered offline.
- Not checked: by ear; a phone; Firefox's load. (What follows raised it all again.)

**The baseline: an ordinary thunderstorm sounds as the clip does** (the owner, 2026-12-07: "the Star Citizen clip IS ordinary thunderstorms [...] violent storms should be much more scary than the SC
video, SC video is the baseline"): **done 2026-12-07, for the owner to listen to.** The clip had been taken for what a violent storm should be.
- **Any thunderstorm** (`thunderstorm`: lightning and what falls with it; a plain rain, a dry storm, a gale stay as they were): its rain 8.5 dB up, heavier, less hissy; its wind 10; the sky
  growling; its thunder held and up to 8 dB louder. Measured (a jungle, power 1): -20 to -23 dB between strikes, -14 to -15 under the near ones; its octaves within 3 dB of the clip's steady ones from 60 Hz to 8 kHz.
- **A violent one** past it by what loudness alone can't give: a **great squall** about once a minute (`Squall.great`, `onslaught`): heard coming for four and a half seconds, then five seconds of blow upon
  blow, the wind near three times its mean, everything coming loose, the gate straining. Between squalls the wind all but goes and **moans**, three low notes that don't belong together (`MOAN`).
  Its strikes are nearer (within 1.7 km, more than a third to the ground), as loud as there is room for, and let go sooner, or their rolls would fill the lulls. -14 to -17 dB in the lulls, -10 to -12 in a squall or a strike, -9 for a great
  one; peaks eased under full scale (`CEILING_CURVE`), nothing clips.
- **The gate** would be drowned (its sounds at some -24 dB): the storm gives way while it dials, locks, opens or closes (`underStorm`: 7 dB, 11 a violent one), not while a wormhole only stands open.
- The ambient sound's own slider is at 70 % unless moved: 3 dB less of all this. Not checked: by ear; a phone.

**Thunder held, as real strikes are** (the owner, 2026-12-07, with twelve minutes of close strikes filmed by many people: "you can use it to get closer to real thunder"): **done 2026-12-07, on every
world, for the owner to listen to.** 66 strikes found in it and measured (none of it kept): against its loudest 0.3 s, a strike is 5 dB down after one to two seconds and 7 after two to four; ours, 300 m
off, was 12 and 10, 14 and 17 at 100 m. Its weight is from 120 to 700 Hz, 25 dB down at 3 kHz from the first tenth of a second; ours began 4 to 7 dB brighter, then lost its middle.
`heavier` (thunder.ts, after the model) brings a thunder's later peals up towards its blast and drives its blows into a growl kept under 2 kHz. An ordinary one part of the way, as microphones level what they
hear: 8 to 10 dB down after one to four seconds, its crack as the owner liked it; a violent world's all of it, its crack less sharp. Its loudest moment is as loud as before. Not checked: by ear.

Constraints throughout:
- Nothing recorded, nothing new to install.
- Everything a planet plays the same for every player at the same moment.
- No `requestAnimationFrame`; the scene's files untouched.
- Every rule tested; `npm run check` passing.
- /legal true to what the site keeps.


## The owner's decisions (2026-12-05)

The proposed picks, all OK'd with the plan:

1. **The default**: the ambience on for every player, at 70 % of their volume.
2. **Thin air and the gate's sounds**: the ambience follows the air (quieter and dull in a thin one, none without
   one); the gate's own sounds stay as the live app's everywhere, only coloured by the place in phase 5, never
   silenced. (Changed by the owner, 2026-12-05: "the gate's sounds are too loud, halve their volume at least": the
   gate, the DHD and the alarms play at 0.4 of their recorded level, lib/audio.ts GATE_LEVEL; and on 2026-12-06,
   "lower the base gate sound by half again": 0.2, about 14 dB down; the chat's bell keeps its own. And changed on
   2026-12-06: "the gate shouldn't carry sound in airless conditions either, make its sound physically accurate too":
   the air carries the gate's sounds as it does every other, none without air.)
3. **The gate's sounds through the place** (phase 5: echo in caves and the gate room, muffled under the sea): yes.
4. **A hidden tab**: the soundscape keeps playing.
5. **Ducking**: the ambience dips a few dB under the alarms and the kawoosh.
6. **The order**: phases 1 to 6 in turn, each with its OK.
