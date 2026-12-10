# The character (asked for by the owner, 2026-12-06): Phase 4: better people (done 2026-12-07, for the owner to try)

A part of [CHARACTER_PLAN.md](../CHARACTER_PLAN.md), its index.

## Phase 4: better people (done 2026-12-07, for the owner to try)

The owner's request: better models and animations, mantling and climbing ("on the side of the ramp"), modular, ready for
assets to come; then "keep the visual tone like the colors", more realistic, the proportions right.

- **The models are files**: `web/src/assets/characters/man.pack` and `woman.pack` (glTF binary, packed: "Light files" below; fetched when
  a character first shows). Their measures are a soldier's real ones (ANSUR II: heads, hands, boots, shoulders, hips). Made by
  our own code, nothing bought or downloaded: `src/tuner/people/` sculpts them (distance fields turned into a mesh,
  simplified, creases baked in), run from `web/` with `npx tsx scripts/people.ts [man|woman]`. Drawn in the same flat, crisp
  tones and the same colours (`glPerson.ts`).
- **The skeleton is a standard one** (`rig/`: skeleton.ts, VRM's humanoid names). `rig/model.ts` also knows Mixamo's,
  Blender's and Unreal's bone names, stands any rest pose (T or A) the same way and turns textures into flat colours, so a
  character made elsewhere can be dropped in. Every motion is worked out on that skeleton, to each one's size.
- **The animation** (`anim/`): feet.ts (the gait, feet that stay put), holds.ts (how one stands, walks, runs, sprints, crouches,
  flies), gestures.ts (thumbs in the belt, hands on the vest, the cap set straight, the device looked at, arms round oneself
  in the cold, a forearm before the face in a sandstorm or as the gate bursts open), springs.ts (the pack, her hair, the
  wind in it), body.ts (all of it together: leaning into starts, stops and turns, out of breath after a sprint, looking at
  an open gate or at whoever is near, knees and back taking a landing).
- **Getting up on things** (`acts.ts` the rules, `anim/acts.ts` the look): Space in front of an edge, or jumping at it, gets
  him up on it (a platform's side, the ramp's), over the SGC ramp's rail, or over the rail from the deck. Holding on
  outside the rail he goes sideways along it, lets go with C or away from it, goes on towards it or with Space. His hands stay
  where they hold: his body goes to where his arms reach (`inReach`). The other players see it too (`characterState.act`).
- **What they leave** (`effects.ts`, `glEffects.ts`, `features/CharacterTraces.tsx`): boot prints in sand, snow, ash and mud
  that fade, dust, snow and splashes thrown up (in the puddles as drawn, lib/puddles.ts `underWater`), breath in the cold.
- **What they do is told** (`cues.ts`: `sayCue`, `onCue`): a step, a landing, a hand on a rail, a breath, with what is under
  it (`surfaces.ts`). The traces listen to it, and so does the soundscape (docs/SOUND_PLAN.md, "The characters"; merged
  2026-12-07): a walk's heel then its sole, a run's one strike, gear, clothes, breath, by the ground and through the place.
- Cost in Edge (GTX 980, the development build): about 1.2 ms of the page's time a beat alone, 3.7 ms with 24 others walking
  in the rain.

- **The kawoosh kills** (the owner's OK, 2026-12-07): whoever it catches as a gate opens (lib/vortex.ts `caught`; a forearm goes up
  before the face at the flash, too late) dissolves in it as it rolls over them, and only their boots are left, smoking where
  they stood (the owner's request: `boots.ts`, `features/BootsLeft.tsx`). Cut out of their own model, scorched, hollow. The
  server tells everyone there who has a character, and whoever comes within 3 minutes; at most 12 pairs a planet, in memory
  only. The smoke thins out over 75 s, leans with the wind; none without air, bubbles under the sea. Another stands at the
  start after a moment, as after any death.

### The animations gone over, and the test planet (the owner's request, 2026-12-07)

- **How the glitches were found:** a made-up player mashing the keys on every ground, every joint measured at each beat
  (a jump, a snap, a foot in the ground, a hand in a thigh). A small one stays as a test (`web/test/characterCourse.test.ts`).
- **Nothing starts or stops at once** (`rig/math.ts` `chase`, `body.ts` `FOLLOWS`): what the rules change in a moment (a turn, a
  kerb, a wall, the start or the end of a climb), his body takes a moment over. A hand moves clear of his legs and of
  walls gently too (`pushed`).
- **Feet** (`anim/feet.ts`): each step is made in the world, from where the foot left to where it will land (`putDown`: whole on
  a tread, on the beam or the ledge he is on, never in a wall), re-aimed as he turns or brakes; a foot on the ground
  turns on its ball, or leaves sooner, rather than twist.
- **The rules:** his knees bend 0.06 s before a jump (`MOVES.wind`); he turns to what he climbs first; a hurdle under 0.6 m is
  jumped, not vaulted; under something low (`Solid.low`) he only goes crouched, and stays down until clear of it; the
  screen's edges and walls stop him without throwing him about.
- **The test planet** (`web/src/tuner/character/course.ts`): the first world of the Character tool (`/tools/character`), not one to
  dial. Blocks of 0.6, 1.15, 1.75 and 2.3 m to climb, a slope, pads to jump between, a narrow beam, a low roof and a bar
  to crouch under, kerbs, hurdles of 0.45 and 0.9 m, steps to a deck with a railing. Time can be slowed to a tenth there.
- Cost: about 0.1 ms a person a beat for the rules and the body (Node, the owner's machine).

### Recorded motion (the owner's request, 2026-12-07)

The owner found his balance unnatural. A first answer, his body's weight pushed about by his feet (physics), did too: it was
taken out. He now walks, runs, starts, stops and turns as people were recorded to.

- **The recordings:** 58 walks and runs of Carnegie Mellon's Motion Capture Database (http://mocap.cs.cmu.edu: free for all uses,
  sold products included; not to be resold as data; credited on /legal). `web/scripts/motion.ts` puts them on our skeleton
  and writes `web/src/assets/characters/motion.pack` (3845 moments, 30 a second, and their mirror images); the
  downloaded files are not kept in the repository.
- **Picked live** (`anim/motion.ts`, `anim/recorded.ts`): ten times a second, the moment nearest to how his legs are and to
  where the rules take him over the next second is played on. The rules (`moves.ts`) still say where he is; the recording
  is kept near them. A foot that is down stays there, heel, sole, then toes on the ground.
- **No jump from one to another** (`Ease`): what differs fades in a moment, from the speed it had; into and out of the
  steps, jumps, crouching and climbs too.
- **Feet that hold** (`anim/footing.ts`; the owner's rule: feet on the ground are what moves him, they don't slide): whatever says
  where his feet should be, each is down, the part of its sole on the ground (heel, ball, toes) not moving, or in the air, clear
  of it. Too far from where it should be, it steps there; his heel comes up for his leg to reach. Turning back, he brakes on
  one foot until the other is down.
- **Ankles** (the owner's remark: `ankled`): the recorded feet lay some 20 degrees on their outer edges, their markers crooked: laid
  flat by the script. A foot goes only as far against its shin as a boot lets it, its sole level from side to side; the boot
  bends at the ball as the heel comes up, the toes flat on the ground.
- **His feet move him** (`body.ts` `driven`, `moves.ts` `LEAD`, `FLIES`): he speeds up, slows down and turns while a foot is down,
  no harder than boots grip, and little ahead of what his legs do; both feet off the ground, he goes on as he went.
- **The rules:** he walks at 1.5 m/s (1.7 before: nearly a run). Starting and stopping as slowly as a person does felt heavy
  (the owner's word): he is at a run in a third of a second.
- **Read in a worker** (`reader.ts`): the models and the recordings, off the page's thread as the game loads.
- **Made to fit** (the owner's idea): the recordings straightened (markers sit crooked on people, and a mirrored recording
  leaned the other way), his hips between his hip joints, his arms by the way theirs point, clear of his vest, his hands
  at ease; the characters a centimetre broader at the shoulders, the vest's side pouches ahead of where the arms swing.
- **A man's recordings for the man** (the owner's request, 2026-12-08: he walked as a woman does; bending her recordings looked unnatural): Ohio State University's ACCAD, Male 2 (accad.osu.edu, CC BY 3.0, credited
  on /legal; `web/scripts/bvh.ts`), in `motion-man.pack` (`holds.ts` `MANNERS.motion`; each player downloads their own figure's). The woman keeps hers as they are. Made to fit by `scripts/motion.ts`: his knees' and
  shoulders' joints lay off where they are (legs never straight, arms swinging behind him), one foot lower than the other, his hands through his holster.
- **Strides that go round** (`motion.ts` `loop`): straight on or turning gently, he stays on one steady stride made to repeat (three walks, a jog, a sprint), never hopping between recordings; those are for setting off, stopping and turning.
- **Fine tuning** (the owner's request, 2026-12-08; `anim/style.ts`): the camera trial (`web/camera.html`) has a slider each for how he walks, jogs and stands (feet apart, step length, hips, back, arms...), live, with a slow
  motion; what the owner copies from there becomes `STYLE_DEFAULTS`. His boots, both figures', as in the owner's photographs (`person.ts`).
- **What he is like** (the owner's request, 2026-12-08: their saved settings are the baseline, the rest simplified and procedural; `anim/style.ts`): the gaits' settings lie along one line by his speed (`VIGOUR`: 0 a walk, 1 a jog,
  2 a sprint). Over it, seven traits (`TRAITS`: energy, step length, weight, width, lean, elbows, how much he reacts), each changing all that goes with it, standing too; and what he feels (`Felt`): gathering speed, braking,
  turning, a slope, walking off a long run. Steady on flat ground with the traits as they are, he goes by the baseline. Pace by pace, the details are folded under them. The woman goes by her recordings.
- **Slopes** (the owner's request, 2026-12-08): soles along the ground, as the first gait laid them (`recorded.ts` `tilts`), both figures'; down, as recorded, back upright; up, leaning in, shorter steps. In the camera trial
  one goes slower up and down them (`rig.ts` `onSlope`, two sliders), a jog staying a jog.
- **Standing**: after a walk everyone's feet stayed 2 cm over the ground, their knees bent (`body.ts`, `stands`): fixed. The man steps into his stance as he stops.
- **Into a recording** from where his legs are (a landing, a crouch: `legsOf`); out of it, his steps go on in time.
- **Still by formulas:** standing, steps, slopes' edges, crouching, jumps, climbs; and until the recordings have loaded.
- The Character tool has a box to see him move as before.
- **More recordings:** their `.asf` and `.amc` in the folder given to the script, their subject in its list.
- **To come, if the owner wants it:** stumbling, catching himself, falling limp and getting up, as Euphoria does.

### Light files (done 2026-12-07)

The owner asked whether his weight was really needed, then to slim him down, his look the same. What a player with a character
downloads went from 1,688 KB (man 1,125, recordings 564) to 430 (man 161, woman 155 for 1,091, recordings 269).

- **Packed** (`pack.ts`, written by `web/scripts/pack.ts`): the numbers as differences, then gzip; undone to the byte in the
  reader's worker, so the server and its build have nothing to do. A plain `.glb` is read too. (Not named `.gz`: Vite's
  server would send it as already unpacked.)
- **Places in 16 bits**, a tenth of a millimetre; the recordings' turns in steps of 0.03 of a degree.
- **About 27,000 triangles for 45,600** (person.ts `LIGHT`): the face and the trousers' hems keep more than the rest. The mesh is cut
  along the lines between two colours (sculpt.ts `cutAlong`), so they stay crisp on big triangles.
- Put right on the way: broken dark marks on the rolled mat (straps too thin for its mesh), and a dark hole at the ankle of the boots the
  kawoosh leaves (their inside came through).

### To add to it

- **A character:** its `.glb` (plain will do) in `web/src/assets/characters/`, its line in `models.ts`, its name in shared `FIGURES` and in
  Settings > Experimental; credited on /legal if it isn't ours. Parts are named meshes (cap, vest, pack...) and can be left
  out when it is drawn.
- **A gesture:** an entry in `GESTURES` (where the hands go, what the back and the head do); in `IDLE` to be done unasked.
- **An act:** its name in shared `ACTS`, its rule in `acts.ts`, its moments in `anim/acts.ts`.
- **Something that stands there:** `groundOf`'s `stands`, what he bumps into and is hidden by (the DHD, which he uses with E:
  docs/DHD_PLAN.md phase 2).
- **Something to climb, or to go under:** a solid in `ground.ts` (`groundOf`'s `props`; `low`: its underside): whatever has an edge
  within reach is climbed. Tried first on the test planet.
- **A ground:** its kind in `cues.ts` `SurfaceKind`, where it is found in `surfaces.ts`, its traces in `effects.ts`, its sound in
  the soundscape's foley.


## Left out for now

Touch controls; bumping into one another; suits for airless worlds and under the sea; bumping into plants and stones
(once they are redone; a boot print can lie over one); climbing the gate itself and its posts.


## Not verified yet

A real controller's presses (its readings are tested), a real phone, how smooth the new characters are in Firefox (they
were drawn and climbed right in a Floorp without a window), and many real players on one planet at once (three were tried,
and 24 made up).
