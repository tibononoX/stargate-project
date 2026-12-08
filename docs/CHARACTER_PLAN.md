# The character (asked for by the owner, 2026-12-06)

The owner's request: a character the player walks about in front of the gate, with the basics of a platformer (walk,
run, jump, crouch), an experimental feature players turn on or off in the settings. He walks on all the foreground, from
the gate's foot to the bottom of the screen and to its sides, in perspective: the gate is the ruler (6.7 m across), he
is an average man of 1.80 m. Keyboard, or a controller if one is connected. No server sync at first (asked for with
phase 2); the plants and stones are to be redone, so he ignores them for now (he passes in front of all of them).

One phase at a time, each tried by the owner before the next one starts (the working rules). No new dependency: his
figure, his gait and his drawing are our own code.

## What was chosen

- **Who he is:** an SG team member in olive fatigues, dark vest and boots, a cap, a small pack, the iris code on his left
  forearm. A figure in three dimensions made by code, in flat tones, so that he turns and walks as a person does from
  any side and stays crisp however near.
- **The view** is the one the platform was already drawn in (`lib/mount.ts` VIEW): from 1.7 m up, 12 m in front of the
  gate. True perspective, so he is big at the bottom of the screen; to be softened if that feels wrong.
- **WebGL only** (the owner's rule): without the graphics card he does not show, and the settings say so.
- **Keys by their place on the keyboard** (WASD, ZQSD on a French one). Crouching is to be C, not Ctrl: Ctrl+W closes
  the tab.
- **Off by default**, kept in this browser (`character`, `characterFigure`, said on /legal). The players on the same planet
  who have theirs on see him, with the player's name; the others see what they saw before, that the player travelled.

## Phase 1: walk and run (done 2026-12-06, for the owner to try)

(His body and its drawing, `body.ts`, `figure.ts` and `glCharacter.ts` then, were redone in phase 4.)

- `lib/character/ground.ts`: the ground in metres and its perspective, the planet's own rolling edge, the platform's
  landing, steps and walls, the screen's sides and bottom. `moves.ts`: a brisk walk (1.7 m/s), a run (5 m/s), slower on
  steps, off an edge by the planet's gravity. `controls.ts`: keys and controllers (left stick, its tilt the speed, or
  the cross; right trigger runs), never while typing.
- `body.ts`: his bones and gait, from measured walking and running: heel, sole, toes; a foot stays where it was put, each
  whole on its tread, its sole along a slope; hips that ride the line of the steps. `figure.ts`: his shape.
  `glCharacter.ts`: one layer of the scene's canvas, no bigger than he is, drawn again only when something of him moves
  (his breath as he stands; none with reduced motion), lit as the gate's stone is by the hour, the sun and the haze.
  The soft shade under him was brought forward from phase 2: without it he seemed to float.
- Settings > Experimental; he also walks in the scene viewer when he is on.
- Cost measured in Edge (GTX 980, the development build): 0.15 to 0.25 ms of the page's time a frame.

### Added by the owner while it was being built (2026-12-06)

- **The SGC's ramp in front of Earth's gate** (with pictures of the gate room; "just the ramp", then the clamps): an
  owner-made exception to "Earth looks as in the live app". Shown to everyone, character or not, when the graphics card
  draws. `lib/sgcRamp.ts` is its shape, in the perspective of the owner's front view: the deck's near edge 2.1 times as
  wide as the far one, seen from 1.23 m up (the first try, seen from 1.7 m, looked steep). A grating deck, handrails with
  their light boxes (they bloom), three open steps. `lib/glRamp.ts` draws it once for each window size.
- **What holds the gate:** the four red clamps on the ring's edge, between the lit chevrons, with their arms, hoses, posts
  and base, part of the same model.
- **Through the gate** (`lib/character/crossing.ts`): he walks into the open event horizon, which hides what of him is past
  it and ripples where he touches it, and is taken through as a click on it does; on the other side he walks out of the
  gate. The server's rules hold: wormholes are one-way, so stepping back into an incoming one is the end of him, as is an
  iris shut at the other end; another stands by the gate two seconds later. To go back, close the gate and dial. The
  key he went in with does nothing until it is let go, so it can't turn him back in. In the scene viewer, which has one
  world, he comes back out of the same gate.

## Phase 2: jump and crouch (done 2026-12-07, for the owner to try)

- Space or A/Cross jumps, higher if held; C or B/Circle crouches while held, and he walks crouched. The planet's gravity
  sets the jump: about 1.1 m on Earth, just enough to get onto a platform, 2.75 m at 0.4 g. He steers a little in the
  air, can ask for a jump just before he lands or just after an edge, and can vault the ramp's handrail.
- Space also presses the button that has the keyboard: the buttons let go of it after a mouse click while he is on.
- Only real gamepads are listened to (the browser's `standard` mapping): a flight stick or a throttle can rest with a
  button held down, which kept him from jumping on the owner's machine.
- By an edge his foot stays on what he stands on (it used to reach for the floor below, and he sank to one knee).
- Standing still he is drawn about 11 times a second, for his breath (until then it was at every beat, by mistake).

### Added by the owner with it (2026-12-06 and 2026-12-07)

- **The other players' characters** ("basic multiplayer sync"; `lib/character/others.ts`, `features/OtherCharacters.tsx`,
  shared `characterState`, server `character:move` and `characters`). Each page moves its own and tells the server where he
  is and what he is asked to do, only when that changes (every 0.4 s while he goes on the same way, 15 times a second at
  most). The server checks it, sends what changed together every 66 ms to those on the planet who have theirs on, and
  keeps only the present state, in memory. The other pages go on from there by the same rules, easing out what differs;
  without news for a second he stops. Each has his player's name over his head, in the chat's colours; 24 are drawn at
  most. They pass through one another. On a screen that shows less of the ground in front, one who stands lower is shown at
  its bottom edge.
- **A woman** to pick instead of the man (Settings > Experimental, "Your character"; the others see the one picked): 1.68 m
  tall, in the same uniform cut to her, her hair tied behind her cap and swinging. She moves by his rules, worked out in
  shares of her size (`body.ts` BUILDS, `ground.ts` groundFor), her steps a little shorter and quicker; as fast as he is,
  and she jumps as high.

## Phase 3: part of the scene (done 2026-12-07, for the owner to try)

- **The sun's shadow** (`lib/character/glShadow.ts`): the character seen from the sun (a depth map of 512 texels each),
  looked up on the ground as it rolls, the platform, its steps. Crisp at the feet, softer further off and under a wide
  sun; fainter as the sun gets low, none under clouds, in fog, indoors, under the sea or in a cave. Everyone's in one layer
  under the characters; what falls behind the gate in another, under the gate.
- **The gate's light** (`lib/gateShine.ts`): the event horizon lights them along their edges, flickering as it does, and the
  lit chevrons close by; on Earth both light the ramp too (the event horizon's light a layer added as light, laid as
  strong as it shines: `Surface.gain`). An iris keeps the light in as it closes (`lib/horizonGlow.ts` irisOver), on the
  planets' ground too, which shone through it before.
- **The near rain, snow, hail, dust and fog pass in front of them**: a layer of its own while there are characters.
- **`web/character.html`** (`src/tuner/CharacterTuner.tsx`, development only): a slider for each of his speeds, his jump
  and how he answers, changed live as he is played on Earth's ramp, a platform, a buried ring, a light and a heavy world;
  copied out to become `MOVES_DEFAULTS` (`moves.ts`).
- Cost in Edge (GTX 980, the development build): 0.1 to 0.25 ms of the page's time a frame; 24 others walking about, 1.6 ms.

### Added by the owner with it (2026-12-07)

- **Everyone hears the gate crossed, and sees it ripple.** The server picks the whoosh (`cue.n`), the same for everyone, and
  says where on the event horizon (`cue.at`) and who (`cue.by`). A character's is heard as he is halfway in
  (`gate:touch`), and on the other side as he steps out there, 3.5 s later at most; a click's, on both at once. Those
  there also hear one who dies in it (only he did before).
- **Out at the same place of the other gate** (`crossing.ts` comingOut): as far from its middle, on the other side of it
  (one goes in with one's back to the viewer and comes out facing), as high if he jumped in, as fast.
- **A few metres behind the gate** (4 m): round the ring, or through it while it is empty (not as a wormhole forms, nor
  with its iris shut), as far as there is land (not the sea, nor a cave's wall). The gate hides him there. Walking
  into an open gate from behind kills him (the owner's rule), iris or not: the server's `gate:enter` with `behind`.
  Behind the ramp and the platforms are steps up to it (`ground.ts` stepsBehind), not drawn: the deck hides them. Where a
  narrow window shows no way back round Earth's ramp or a platform, the ring stays shut.
- **Walk, run, sprint** (`controls.ts`): he runs (3.8 m/s); Left Alt tapped (the left bumper) walks, and again runs; Shift
  held (the left stick pressed, until it is let go: the owner, 2026-12-08) sprints (6.2 m/s), and ends the walking. Alt counts as it is let go, so Alt+Tab changes nothing.
- **The scene viewer's button**, on the render's right edge: the character on or off.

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
