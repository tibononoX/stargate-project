# In and out of the wormhole

Part of [the wormhole's plan](../WORMHOLE_PLAN.md): step W3 of [Through the gate](../rust-plan/14-finishing-the-game.md#through-the-gate), in the Rust game, by Game - Wormhole look.

**What the owner asked** (2026-12-25, with two clips of another maker's gate): "Here you can see the effect of having the camera or player through the event horizon, it doesn't initially fully start the wormhole effect, you have
that eerie effect on the other side first, then [it kicks in] (we'll keep ours, this is just work for entry and exit). Same for the exit, you can see the character move through the event horizon on arrival, then stop right on its
outside and not too far like today, this should help [with] the transitions smoothness".

So: the tunnel stays as it is; only going in and coming out change. **Proposed, waiting for the owner's OK: nothing is built.**

## What the clips show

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

## What the game does today (read in the code, not looked at beside the clips)

- **In** (`sim/src/passing.rs`, `DEEP` and `EYES`): one is taken 0.47 m **before** the water, never through it. All white in one picture, half a second of it, then one's last view comes back bleached and breaks up into streaks (`ENTRY`).
- **Out**: the white fades straight over the world, 0.3 s held and 0.85 s going (`ARRIVAL`); one starts 0.3 m **outside** the water already, so never comes through it, and stops 1.1 m from it (`STEPS_OUT`).

## The steps proposed

| Step | What it brings | Hours |
|---|---|---|
| W3a | **The place behind the water**: bright pale cyan, long soft streaks drifting, the water's back with its glints behind one. The same by day and by night: it is lit by itself. Seen as soon as the eye is past the water; the white line and its glow as the eye crosses it | 0.5 to 1 |
| W3b | **Going in**: one walks through the water instead of being taken before it, and goes on walking in that place for about a second; then its streaks rush, and our tunnel begins. No white flash and no last view of the world left | 0.5 to 1 |
| W3c | **Coming out**: the tunnel's white thins into that place, the water ahead; one walks through it by oneself, and stops right outside, 0.7 m from it in place of 1.1. The water ripples where one came through | 0.5 to 1 |
| W3d | **Seen and timed**: through one's own eyes and from behind, both sides, by day and by night, the new light off and on, the browser; no freeze; the sound put in step by Game - Sound | 0.5 to 1 |

Left out unless the owner asks: his body's outline left in the water; he himself drawn out into lines.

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
