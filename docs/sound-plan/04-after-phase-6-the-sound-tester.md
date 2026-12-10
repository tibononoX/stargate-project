# The planets' soundscapes (OK'd by the owner, 2026-12-05): After phase 6: the sound tester

A part of [SOUND_PLAN.md](../SOUND_PLAN.md), its index.

## Phases (continued)

**After phase 6: the sound tester** (the owner's requests, 2026-12-06: "make it more complete and user friendly", then "a
way to finetune the mix so I can give you what sounds best"): **done 2026-12-06.** `web/sound.html` remade
(`src/tuner/sound/`):
- Ready-made scenes, one click each, and one's own saved; any planet (by hand, a canon world, any seed) and weather;
  thunder struck by clicking a map; the gate dialled, opened and stepped through; all 139 sounds of the game one by one.
- A mixer always in view (only this, mute, a level each), the one-off sounds just heard (again, or flagged).
- **The mix by hand**: a fader for each family of sounds, far thunder's, how far the rest drops under a close thunder and
  under the gate (down to off), one strike over a steady rain every 12 s, that mix and the game's in turns. "Copy my
  notes" gives every figure moved: what to set in the game. The game's own mix is unchanged until then.
- Open: the owner finds the rain too loud against the thunder, and thinks of dropping the dips altogether: the figures
  to come.

**Storm cells** (the owner, 2026-12-06: "sometimes a lightning can be isolated, but sometimes a whole cell will break out
very close in time and space and will give longer, better rumbles"): **done 2026-12-06.** Each second used to draw its
own flash, anywhere in the storm. Now (shared `lightning.ts`, so the sky shows what is heard):
- A storm has three cells at a time, each in its place for six minutes, drifting with the wind. Its flashes come as one
  alone (a cell's, or anywhere) or, as often in a full storm, a cell breaking out: 3 to 14 flashes about two seconds
  apart, quickening then slowing, within a kilometre or two, striking the ground more towards the end; then a lull (20 s
  now and then, rarely a minute). About ten flashes a minute at full strength (eight before). Far storms the same.
- Never two flashes within 900 ms (each flickers twice: over three flickers a second can harm a photosensitive viewer).
- In an outbreak only the first and the last may be spider flashes (those belong to a storm's wider, quieter part): the
  rumbles run into one without a dozen buffers of 50 s. The thunders are made up to 10 s ahead (six ready at most), so
  several coming at once keep their cracks; 32 one-off sounds at a time (16 before).
- The tester: "A whole cell breaking out", where one clicks on the Thunder map, and over a steady rain in the Mix tab.
- Measured in the mixer: a cell of 13 flashes in 28 s, one unbroken rumble swelling and falling. A storm costs what it
  did. Not checked: by ear, in the scene by eye.

**Rain on water and the leaves' drops remade** (the owner, 2026-12-06: "rework and improve the rain on water sounds and
drops from the leaves sound drastically"): **done 2026-12-06** (`waterDrops.ts`).
- What was wrong: on water, 40 whistles a second ringing 6 to 20 ms (a bubble of that size: 1 to 3 ms), mono, a loop of
  4 s: glass plings, 5 dB over the rest. From the leaves, sines falling in pitch: cartoon "boops".
- On water a drop's splash is all but silent; the air it traps is what is heard (Phillips, Agarwal and Jordan, 2018). Each
  bubble by its size: its pitch (Minnaert), how soon it dies (van den Doel, 2005), its small rise. A drizzle is a fine
  sizzle (650 drops a second); as it pours, big drops' cavities close on lower bubbles, their spray falling back. Over
  open water the far hiss has no thrum. Puddles apart from open water: a thin film's wet slaps, few bubbles.
- A leaf's drip is about 4 mm (broadleaved trees' median; a raindrop about 1): a crisp tap and the leaf giving under it,
  the soil's dull thud with the litter's crackle, or a plunk into a puddle. From drip points, each letting go at its own
  pace on the same spot, and strays. Fewer, not fainter, as the leaves dry; a gust shakes a shower loose; a conifer's
  are finer.
- Loops of 7 to 16 s, stereo. A storm costs what it did (4.6 % in Edge, 3.3 in Firefox, a calm plain 4.6 and 3.7 beside
  it, the machine busy). The tester: "Rain on open water", "After the rain", and each by itself in Every sound.
- **The leaves' drops softer** (the owner, 2026-12-06: "drip still sounds a bit weird, or maybe is it too loud?"): both. After
  the rain each stood 20 dB over the quiet wood, from a few points a couple of metres off, always at the same note, a tenth
  of a second of hiss behind each. Now dull pats (no click, hardly a note, never twice the same), a few faint returns off the
  trunks, scattered all round from 5 m off; about 9 dB quieter, a gust's shower too.
- Not checked: by ear.

**Every water remade** (the owner, 2026-12-06, after the rain's: "Great, please do a pass on all liquid sounds to make them
sound much more realistic too"): **done 2026-12-06** (`liquids.ts`, of waterDrops.ts's parts: bubbles by their size,
splashes, spray). What was wrong everywhere: bubbles ringing 10 to 60 ms and sliding up by half, strewn evenly; waves,
surf, falls and geysers plain filtered noise.
- **Cave drips**: short and dry (the ringing is the cave's), each point into its pool (always about the same bubble), a
  film or on rock. **Marsh gas** in trains from one spot, each bubble breaking with a small spit. **Springs** boiling in
  surges from six vents. **Meltwater** babbling: runs of bubbles of one size, then another. **Undersea bubbles** in fine
  streams, a big one now and then. **Lapping**: small waves, a slosh, sometimes a slap, the water gurgling back.
- **Waves** (made in the worker, five kept, each time at another pace): the heave, the break running along the beach, the
  foam fizzing up the sand, the drain back, 9.5 s; against cliffs a boom, the spray raining back, the water sucked out of
  the rocks. **Far surf**: breakers overlapping over 34 s, not one swell like a machine. **Falls**: a torrent's air and
  splashes over a lower roar. **Geysers**: heaves and slops, a pulsing jet, its water raining back, steam, last gulps.
- **Under the sea**: the rain heard from below is its own drops on the surface; two swells crossing; the kawoosh's air
  coming up in a rush, the biggest bubbles first.
- Left: hail on water (redone 2026-12-07, below), the lava (matched to the owner's recordings).
- Levels within about 3 dB of what they were (the cave drips' average lower: shorter). The cost the same or less (cliffs
  in a storm 4.0 % in Edge, 2.9 in Firefox; a reef in the rain 2.8 and 2.1). Not checked: by ear.

**Sounds left from the last planet** (the owner, 2026-12-06: "sometimes I switch planets and I still hear the sound of the
previous one, like a bug"): **fixed 2026-12-06.** Measured in the browser:
- In development, a file of the sound saved while the page was open left the old sound manager playing its last scene
  under the new one, out of Stop's reach: the new one now closes it and plays on (`AudioManager.replace`).
- In the tester, two scenes of one world (17 of the 56) shared a chain, and Stop only stopped the steady sounds: the
  thunder rolled on, as loud as the storm for over 10 s. Each scene picked is now a place of its own, and Stop silences
  all of it (the gate, the recordings, the library's loops). In the viewer another weather picked starts afresh too.
- In the game: a planet left with the volume at 0, or while the browser had paused the sound, stayed loaded and came back
  for a moment with the sound; and a voice whose buffer came as it faded built sources never taken down (silent, but
  work). A planet left while the sound ran was already cut within a second.

**The gate's sound by the air** (the owner, 2026-12-06: decision 2, changed): **done 2026-12-06.** `gatePlaceOf` takes the
planet's air as the soundscape does (world.ts airOf): no air, no sound at all (the chevrons, the DHD, the kawoosh, the
hum, going through); a Mars 22 dB down, nothing above 720 Hz; a Titan 2 dB up. Three canon worlds are airless and six
under 0.1 bar, about 1.5 and 3 % of the seeds' worlds. The page's own sounds (the chat's bell), the SGC's room (Earth's
air) and the sea (its water) as they were.

**Every animal remade** (the owner, 2026-12-06: "do a pass on all animals sounds so far, and improve them a lot"): **done
2026-12-06** (`vocal.ts`, `creatures.ts`). Each call was one oscillator sliding in straight lines, its notes random.
- **Phrases made whole in the worker** (2 to 18 ms each, 64 kept), as animals make sound: a syrinx's tone (curved glides,
  breath, a little wobble, faint harmonics, two voices); a throat (vocal folds never quite even, breaking, wild in a
  roar, through a mouth that opens); pulses ringing a body; breath. Built as song is: a species' own syllables, repeated
  and strung in its own order, each time a little different (three takes).
- **Birds**: a tit's couplet over and over, small tunes, slurs; one-syllable trills that swell; a thrush's fluty phrases
  and thin twitter; sparrows; a dove's lilt, some purring; hoarse crows; a wood owl's long hoot, wait and quaver, or a
  great owl's rhythm; a nightjar changing gear; a gull's long call; redshanks, curlews bubbling over. **Far animals**:
  wolves joining on notes of their own, a lion's moans, roars and grunts, a hyena's whoop, an elk climbing by steps then
  grunting, a great reptile's bellow. **Under the sea**: a fish's drumming, the deep's slow bending units. **Alien**:
  tethers sticking and slipping, scales rattling, counted knocks on stone, caps popping, floaters' valves fluttering.
- **Choruses**: a file struck tooth by tooth, a tymbal buckling in and out, a vocal sac ringing (bullfrogs now); some near,
  twice as many beyond; in bouts, frogs answering each other. **The warmth** quickens them without raising their pitch (a
  faster loop did: on a hot night crickets were half as high again, on a cold one a third of it).
- **Bees** come, hover, land and leave, bending as they pass; the bladders breathe. **Startled birds** scold or seep, their
  wings beat the air and clap. **The dawn chorus** fuller: each song bird 6 to 12 phrases a minute at its height (3 to
  11 before), two to four of each kind within hearing.
- Checked by their spectrograms against what such animals' look like, and their loudness against the old ones (within a
  few dB). Cheaper: a calm plain 2.0 % of a core in Edge and 1.3 in Firefox (2.8 and 2.4 before), a forest at dawn 2.2 and
  1.3 (2.7 and 2.1). Not checked: by ear.

**The wind, plant by plant** (the owner, 2026-12-06: "more variety, more details depending on biomes and if there's trees
etc, trees can make a lot of noise under the wind, sometimes louder than the wind itself"): **done 2026-12-06**
(`plants.ts`, `plantVoices.ts`). Leaves, needles and grass were filtered noise inside the wind's own voice, as loud as it.
- **Fifteen plants**, each a bed of its own, by what the scene draws there and its season (`world.ts` plantsOf): a summer wood,
  its young spring leaves, dry autumn ones, bare winter branches; hard evergreen leaves; palms; conifers; larches and
  cypresses; green and dry grass, reeds, heather; alien fans (the old `fronds` drone's place), film-thin leaves, streamers.
  Each planet's a little its own.
- **Two ways of sounding**: leaves touching, one by one, in bunches as a branch trembles and eddies sweep the crown (a branch
  here and there in a light air, all of them in a wind); and the sough off needles and twigs, 0.2 times the wind's speed
  over their thickness, so it climbs with each gust.
- **Gusts go by**: the trees upwind first, those here, then those downwind.
- **Wood**: trunks creak (a few trees, each its own voice), branches knock or snap, dead fronds slap, dry leaves scuttle the
  way the wind blows (not when wet or under snow). Soaked leaves are duller; grass under snow is silent.
- **The land**: smooth (a salt flat) a low rush, rough (cinders, boulders) hoarse, hollow (a canyon, sea cliffs, crevasses)
  moaning at its own notes, edges whistling; a gale buffets. All from one loop of turbulent air, wide.
- **How loud** (measured, A-weighted): bare land as before; a summer wood over the wind itself by 10 dB at 5 m/s, 12 at 9, 7
  in a gale, where it is about as loud as the heaviest rain; under that rain, 4 dB less.
- Cost, on a busy machine: a calm plain 1.9 % of a core in Edge and 1.1 in Firefox, a forest at dawn 2.7 and 1.8, a forest in a
  gale 2.9 and 2.0. Loops made in the worker in up to about 0.3 s each, the last eight kept. Not checked: by ear.

**Each cave its own** (the owner, 2026-12-06: "do they always have the dripping sound tho? If so, make it varied, not all
caves should have it. Also if you think you can improve cave sounds, go ahead"): **done 2026-12-06** (`caves.ts`). Every
rock cave dripped.
- **Its water**, by seed and look, none where its world has none: of 80 caves of the game's worlds, 28 dry, 21 damp (one to
  three drip points, a drop every 4 to 17 s), 24 wet (the drips as they were), 7 with a stream in their passages (half of
  those drip too). Fungi always have some, magma little. A dry shaft drips only as the rain falls in.
- **A draught** in closed caves, always in a dry one; pebbles tumbling, grit trickling, the rock settling, about every two
  minutes; a magma cave's hot rock cracking, a drop boiling away on it; bat-like things in half of the fungal ones (the
  only caves with animals). A dry crystal cave's crystals ring only now and then.
- **Ice caves**: most lie far below freezing, yet their meltwater always ran. A fumarole's still does, and about half of the
  others' (fed from under the ice); the rest freeze in the cold. Frost tinkles down under about -3 °C.
- The drips, the echoes and the rest of what was there are unchanged. Not checked: by ear.

**Under the sea, and what is in it** (the owner, 2026-12-06: "redo the 'something large in the deep'"; "redo the underwater
stuff too, bubbles are too clear etc, it partially sounds like underwater"; "don't forget sound travels faster
underwater"): **done 2026-12-06** (`undersea.ts`, `vocal.ts`). Only the highs over 5 kHz were taken off: all of it came
through nearly as clear as in air, the bubbles at 2 to 5 kHz.
- **The water muffles everything**, steeply (24 dB an octave) over 950 Hz on the reef, 720 in the kelp, 480 in the deep.
- **The sea**: a hollow murk, its resonances drifting, pressing in and drawing back with the swell; on the reef the sand drawn
  over the bottom, the waves' weight on the surface overhead. The deep all but still.
- **Bubbles**: columns of great dull ones rumbling up past (200 to 600 Hz), none in the deep. The shrimps' crackle soft pops;
  the rain on the surface a far drumming.
- **At water's speed** (1480 m/s): a strike on the sea is heard 4.3 times sooner (3 km: 2 s, not 9) and as a short thud, its
  channel's sounds that much closer together; echoes come back sooner; a sound reaches both ears all but at once, so hardly
  to either side.
- **Something large**: it was a few hummed notes of two seconds. Now a call of 8 to 14 s from a body whose every part takes
  seconds, one of three kinds by its planet: one sings (a moan climbing, a long fall), one groans (slow knocks running together
  into a note and apart again), one sounds a horn (two notes throbbing, then a far wail); then off the surface a second
  later, off the floor, rolling away into the dark. Louder over a quieter deep.
- Not checked: by ear.

**The characters** (asked for by the character's session for the owner, 2026-12-07: "bring it to a really nice and immersive
level"; and the owner: "make sure the footsteps sounds take into account the ground type etc, and the new sounds should
behave like other: depending on its medium (that's a main rule for this project)"): **done 2026-12-07** (`foley.ts`,
`foleySounds.ts`). They play from the character's cues (`lib/character/cues.ts`): the character says what it does, on what,
how hard; nothing of its files calls the sound.
- **Every ground its own**: twenty surfaces, and what wet or cold makes of them: wet sand and leaves, earth turning to mud, a film
  of water spitting on anything hard, slush in a thaw; snow packs near freezing and creaks from about -5 °C down, the
  colder the more. Heel then ball in a walk, one strike in a run, the toes leaving, a foot turning, a skid, landings; hands
  and knees on what is climbed; cloth, gear, breath (a man's, a woman's; an effort hardly voiced). Seven takes of a step,
  never the same twice running, the same on every page.
- **Its medium**: the planet's air carries them or hardly, and its gas sets a breath's pitch; the sea muffles them, from no side, a
  breath let go there bubbles; a cave and the gate room ring with them and make them louder. Without air the others are
  silent, and one's own are a dull thump through one's boots and body.
- **How loud** (measured, A-weighted, over a stride): a walk on grass as a light wind there (3.8 m/s), on sand 7 dB under the
  desert's, on gravel 5 over the plain's; a run on grass 7 dB more than a walk; on the ramp just under the gate room's air handling.
  The others by how far they are from one's own (12 dB less at 5 m), cloth and breath only close by.
- **Cost**: 24 players running at once, with one's own, 300 cues a second: 7 ms of the page's time a second, 20 sounds at once
  (30 at most, 14 of them the others': the quietest give way). A ground's sounds made in the worker in 0.1 to 0.3 s as it is first
  walked on (a first step may be missed); the last 48 strips kept.
- The tester's Character tab: every ground walked, run, jumped on and climbed, in any scene, dry to soaked, a level each.
- Not checked: by ear, and with the character itself (its cues are being made).

**Hail falling in water** (the owner, 2026-12-07: "sound of hail dropping in water needs rework"): **done 2026-12-07.** It had
long rising plops, up to 70 ms each. Now stone by stone (`waterDrops.ts` `hailPlunge`), 5 to 25 mm, most of them small: a hard
slap, the crown's hiss, then the hollow closing 15 to 60 ms later on a torn bubble, a short dull "tock", the bigger the stone the
later and the lower; the spray falling back. Puddles have their own: too shallow for a hollow, so the stone knocks on the ground
under them. As loud as before. Two loops of 9 and 8 s, made in the worker in about 0.3 s each. The tester: "Hail on water", "Hail in
puddles". Not checked: by ear.

**The SGC's keyboard clicks** (the owner, 2026-12-07: "make the sgc keyboard key click"): **done 2026-12-07.**
`lib/keyboard/clicks.ts`: an old PC's keys, the cap's clack as it goes down, a lighter one as it comes up (when the finger lets go); each key
a pitch of its own, on its side of the board; Enter lower, its wire rattling. Another player's press clicks too, 6 dB fainter, as
its key goes down on one's own board (not a whole address dialled by the computer). Played with the gate's own sounds
(`audio.ts` `keyStroke`), so whether the planets' ambient sound is on or not, through the place as they are, with less of its echo:
at hand (`GatePath.near`); none without air. About 15 dB under a DHD's press (measured), its highs still 9 dB or more over the SGC's
alarm and the ring turning. Nothing recorded. The tester: "The SGC's gate room". Not checked: by ear.

