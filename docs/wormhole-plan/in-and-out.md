# In and out of the wormhole

Part of [the wormhole's plan](../WORMHOLE_PLAN.md): step W3 of [Through the gate](../rust-plan/14-finishing-the-game.md#through-the-gate), in the Rust game, by Game - Wormhole look.

**What the owner asked** (2026-12-25, with two clips of another maker's gate): "Here you can see the effect of having the camera or player through the event horizon, it doesn't initially fully start the wormhole effect, you have
that eerie effect on the other side first, then [it kicks in] (we'll keep ours, this is just work for entry and exit). Same for the exit, you can see the character move through the event horizon on arrival, then stop right on its
outside and not too far like today, this should help [with] the transitions smoothness".

So: the tunnel stays as it is; only going in and coming out change. **Agreed the same day** ("Build it"), with three things more:

- **His outline left in the water** as he comes out, and **the traveller drawn out into lines** as the tunnel takes him (with a clip of "The Ark of Truth": "it shows the effect clearly").
- **Room to step back**: "user should be able to get right through the event horizon a little bit without triggering the actual trip, giving him the opportunity to step back". So it goes by how far in one is, never by the time.
- **Nothing shows through**: "anything that crosses the event horizon shouldn't show on the other side (that'll be good groundwork for the jumper later on for example)".

**Asked for once it was tried** (the owner, the same day): "When entering the wormhole, the view should smoothly switch back to first person actually, and the player getting OUT of the wormhole should be automatic, he shouldn't
have the control, it's only for getting in that he should have control, and can enter and keep control to go out as long as the body isn't fully on the other side". So:

- The switch to one's own eyes was taken back the same day ("Disregard the switch to 1st person on its own, keep the current view as it is"): the view stays as the player has it, in, through and out.
- One is one's own master to 0.5 m past the water (all of one's body through it: `sim/src/passing.rs`, `THROUGH`); from there one goes on by oneself, and is taken 1.3 m in.
- Coming out, nothing is taken from the player till one stands 0.7 m outside.

## What the clips show

(Kept with the show's references, `clips/`: `in-through-the-water`, `out-through-the-water` and `drawn-out-into-lines`, tag Wormhole, with the frames that count: [workflow/10](../workflow/10-show-references.md).)

Two recordings, 60 pictures a second, seen from behind the one walking. Times are the clips' own; colours are of 255, the mean of the view's right side. Distances are guessed by eye from his height.

**Going in** (28.1 s):

| When | What |
|---|---|
| to 4.4 s | He walks up to the water. Nothing of the view changes till the camera itself is at it |
| 4.4 to 4.8 s | The camera reaches the water's plane: its blue pales within 0.4 s, (2, 93, 157) to (170, 227, 242). The plane, seen edge on, is a thin upright line of white; a soft pale glow stands to either side of it, the world going into it through pink and blue |
| 5.4 to 5.8 s | The camera is through. (It stood in the plane for half a second: he walks slowly there) |
| 5.8 to 25.5 s | **The place behind the water.** Bright, with no floor and no far end: pale cyan, (190, 236, 247) and steady to 7 in 255, with long soft streaks of a deeper cyan drifting across it. Behind him the water's back: paler still, its white glints crisp on it. He himself is nearly white, faded into it. He stays there some 20 s, to show it |
| 25.5 to 26.05 s | **The tunnel takes him**: the streaks blur and rush, the pale turns to the tunnel's colour, then to its dark, from the way ahead backwards; he is drawn out into thin straight lines running ahead |
| 26.05 to 26.35 s | In the tunnel, his lines still fading at its side |

**Coming out** (5.8 s):

| When | What |
|---|---|
| 2.25 to 2.4 s | The tunnel's end fills the view, then all white |
| 2.45 to 3.05 s | The white thins, in 0.3 s, into **the same place**, not into the world: he stands in it, walking at the water's back, which is ahead |
| 3.05 to 3.15 s | The camera goes through the water: the same white line, the same glow, in 0.1 s |
| 3.15 to 3.8 s | He comes out of the water after the camera, a limb at a time, in one or two steps. His outline stays in the water behind him, and closes within some 0.6 s |
| from 3.8 s | He stands right outside it, some 0.7 m from its plane |

**The 1994 film** (the owner, 2026-12-25; `clips/film-1994-water-and-ride`, 62 s): a hand in the water at 0 to 7 s and his face going through at 34 to 38: fine crisp rings, some 2 cm apart, close round what is in it, gone within a hand's width; the rest of the water has its own waves only. **The ride's stars**, from the first of them (46.45 s): the hole closes, round then flat, its width least at 2.0 s, shut at 3.5; the bands come at 3.2, straight above and below; the stars lie thick to the two sides till 3.6, then are fewer and fainter, all gone by 5.0; still, small stars of the night show from 4.3; the bands stand straight till some 5.5, swing from 6 and are on their side at 7.5.

**Drawn out into lines** ("The Ark of Truth", 22.6 s, the clip [the plan](../WORMHOLE_PLAN.md) began with): from 2.5 s on what is ahead breaks up first, into fine level lines, each keeping the colour of the picture it came from, a
head's shape still told at 3.7 s; all is lines by 4.2 s; from 4.7 s the dark comes between them, and they thin out and close in ahead as the tunnel's mouth comes into sight, gone at 5.4 s.

## What the game did before (read in the code)

- **In** (`sim/src/passing.rs`, `DEEP` and `EYES`): one is taken 0.47 m **before** the water, never through it. All white in one picture, half a second of it, then one's last view comes back bleached and breaks up into streaks (`ENTRY`).
- **Out**: the white fades straight over the world, 0.3 s held and 0.85 s going (`ARRIVAL`); one starts 0.3 m **outside** the water already, so never comes through it, and stops 1.1 m from it (`STEPS_OUT`).

## The steps

| Step | What it brings | How it stands | Hours |
|---|---|---|---|
| W3a | **Nothing shows through the water**: of whatever crosses it only the part on the eye's own side is drawn, its shadow with it; one rule, for the jumper to take later | Built and seen, 2026-12-25 | 0.5 |
| W3b | **The place behind the water**: bright pale cyan, long soft streaks drifting, the water's back with its glints behind one. The same by day and by night: it is lit by itself. The white line and its glow as the eye crosses the water | Built and seen, by day and by night | 0.5 to 1 |
| W3c | **Going in**: one walks through the water and may stand there, look round and step back out; only further in does the tunnel take one, by how far in one is. No white flash: the place itself is drawn out into lines, the traveller with it | Built and seen, the end of one's say once through with it | 0.5 to 1 |
| W3d | **Coming out**: the tunnel's white thins into that place, the water ahead; one walks through it by oneself, and stops right outside, 0.7 m from it in place of 1.1. The water ripples, and the outline of one's body closes in it | Built and seen, by one's own eyes and from behind, with no say of the player's | 0.5 to 1 |
| W3e | **Seen and timed**: through one's own eyes and from behind, both sides, by day and by night, the new light off and on, the browser; no freeze; the sound put in step by Game - Sound | Seen from behind and by one's own eyes, by day and by night, the new light off and on; what a browser is given compiled there, not walked through in it; the sound told, its own | 0.5 to 1 |
| W3f | **The water goes into the place behind it** (the owner, with a picture of its hard rim seen from inside: "The way the event horizon blend with what's behind should be improved"): no rim, whole in its middle and thinner outwards, its light going on into the place | **Done**, 2026-12-25: seen from both its sides | 0.3 |
| W3g | **The water ripples round whatever is in it, for as long as it is** (the owner, 2026-12-25: "When the character is in contact with the event horizon, it should have a constant ripple effect playing, visible in 1st and 3rd person, shaping like what is getting inside"): by the body's own cut through the water's plane, limb by limb; seen from both its sides; one rule, for the jumper to take later. Small waves of the water itself, close round the body: rings drawn over it were refused ("use the one that actually affects the event horizon, not fake ripples on top"), then a touch's own waves, all over it ("WAAAY too strong, refer to the video"): in the clip, 3.4 to 4 s, a thin rim along his outline with small crisp glints, gone within 0.2 m, the rest of the water as it was; and in the 1994 film (the owner, the same day: "inspire yourself from it"), many fine crisp rings close round his face, hand wide at most | **Done**, 2026-12-25: seen through one's own eyes and from behind, from both sides and coming out; through one's own eyes its waves reach 0.24 m, or none would be in view (`STIR_OWN`). The owner on the one before: "a tiny bit too discreet"; put up by 0.4 of itself since | 0.7 |
| W3h | **Its sound in step coming out** (the owner, the same day: "the moment the character goes through the event horizon of the arrival gate should be perfectly synced with the sound of getting out of it"): the recording's splash falls as the body goes through. Each of the seven has some 0.22 to 0.26 s of near silence before it, so it was late by as much | **Done**, 2026-12-25: held by `sound/tests/beyond.rs` (all seven within 0.02 s) and the trip's test (foretold within 0.01 s); not judged by ear | 0.3 |
| W3i | **The ride's stars closer to the film's** (the owner, 2026-12-25, with a clip of the 1994 film: "improve the 'stars' effect of the wormhole trip (match it closer to the movie, stars appear, spread as the top and bottom bands go straight, then the stars disappear gradually as the bands starts bending)"): the way straight ahead from the first star till the slit has spread and the bands stand above and below; then the stars go out one after another, some 1.5 s, and only once almost none is left do its bends come back (the owner, the same day: "the bending should start really when the stars are really almost not there anymore"). In place of stars streaming out between the bands to the end (2026-12-13) | **Done**, 2026-12-25: looked at beside the film at 20 moments in the Wormhole Viewer | 0.5 |
| W3j | **The water's foot goes into the ground** (the owner, 2026-12-25, with a picture of the hard line there: "have a little 'blending' effect at the bottom of the EH where it meets the ground"): it goes down into the ground's own relief and thins out there over 7 cm (at 13, the owner: "maybe a bit too soft"; all of it over the ground: "it looks like the EH cuts too high ... should be more 'in the ground'"), a little unevenly, the ground itself seen through it; along the ground as it lies there, not along a level line. Nothing painted on either. And its light on the ground right at its foot, where a dark line lay by night (the owner: "that dark 'shadow' shouldn't happen as the EH still emits light") | **Done** (2026-12-25; seen in an open copy on world 3000, day and night, near, afar and at the water) | 0.2 |

**Asked for since** (the owner, 2026-12-25): a Wormhole Viewer in the Ascended Editor, after the web's (`web/src/tuner/wormhole/`), so that all this is judged without a trip each time: Tool - Ascended Editor's, told the same day.

## What was found while building

- **The switch to the world there** was one picture of 574 ms, which the white hid. Cut in four, five pictures apart (`desk/src/tripping.rs`, `Part`): in the trip's test 116, 72, 51 and 65 ms, a frame of the ride 9.8 ms at the half and 22 at 99 in 100.
- **A shader tried without the game**: its text put together by the build's own script, then compiled and drawn by a page of a browser with stand-ins for the water and the world. Each look was judged in seconds, and what
  a browser refuses is known at once.
- **The view's way** (`fr.u_way`) is the sky's: its last number to the north, against the land's z.
- **One's view** (own eyes, from behind) was lost at each trip: it is kept now.
- **The camera behind one jumped** at the water (a fresh reader's finding, then summed): 0.2 m as it left the water behind, metres where one looked along the gate, and at once as the gate opened or shut behind one. Its rule
  (`sim/src/passing.rs`, `eye_held`) is continuous now, and it takes 0.3 s to come round as the gate opens or shuts. One case is left: a camera looking along the gate within some 6° of its plane, going past the ring's edge.
- **Laid over him in the new light**, the place washed him out whole: a share laid over light is not the share the screen shows. It is worked out by the screen's colours (`pass/beyond.wgsl`).

## For who comes next

- **The Wormhole Viewer** (Tool - Ascended Editor, AW1 to AW3 of its plan): the doors it needs are there: `Tunnelled::with` (its `numbers`, its `lines`), `draw::through::Look`, `Crossing::told` with a `Seen` of plain figures, and the
  moments: `sim::passing::{TAKES, STEPS_OUT}`, `sim::trip::{LINES, ENTRY, ARRIVAL}`, `desk::crossing::CLOSES`. The streaks' own sizes and counts are still in `pass/beyond.wgsl`.
- **The jumper through the gate**: a `Cut` of its own in the block, `cutAway_` at the head of its pixels and of its shadow's.
- **The sound** (Game - Sound): the place behind the water a medium of its own; no flash to mark any more.

## What must hold, and where it may go wrong

- **It answers at once**: in the picture in which the eye meets the water. One still moves by one's own keys in that place, so nothing stands still.
- **The world there is gone over to behind the first white picture** (`desk/src/tripping.rs`, `rides`), a long picture that the white hides today. With no white, it must fall where it does not show, or be cut up: to be timed first.
- The place is not left by the clock on the way out: one gets there only once that world is ready, as the tunnel's end does today.
- Its streaks stay long, soft and nearly straight: never marbled. The swirling lines on the clip's own water, seen from very near, are not taken.
- No flicker: one rise of light going in, one fall coming out.
- The trip's numbers are held to the web's by `sim/tests/trip_told.rs`: the new moments go beside `ENTRY` and `ARRIVAL`, or that test says what is no longer the web's.
- What the sound goes by (`sound/src/ride/parts.rs`: `BACK`, `DRAWN`, `GONE`, `TURNS`) moves with them.
- Ticket 114 (the gate shuts once nobody is near it): who has just come out stands nearer than before. Its distance must count that.
- The jumper does not go through the gate yet: on foot alone.
