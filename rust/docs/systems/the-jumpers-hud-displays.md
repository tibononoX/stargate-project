# The jumper's HUD: displays

## Job

The displays [the jumper's HUD](the-jumpers-hud.md) calls out of the pillar: the land's, the system's, the orbit's; their rows, the cursor that picks one,
the target kept. As the second round's `display`, `row` and its flow ([its mockups](../../../docs/jumper-plan/14-hud.md), `edge.html`, `edge-flow`);
[part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md), phase 6. **Not its job**: the keys read and the mouse freed ([the window](window-and-devices.md));
the places and the path they tell of ([places](the-jumpers-hud-places.md), [in space](the-jumpers-hud-space.md)).

## Owns

- `desk/src/hud_display.rs`
- `desk/src/hud_rows.rs`

**Door**: `desk::hud_display`: `Displays` (`call`, `next`, `point`, `by_itself`, `lay`, `hurry`; `mode`, `out`, `kept`, `rows`), `Shown` (`title`,
`called`), `calls`, `Row` (`of`), `Kind`, `To`, `Kept`, `SOON`; `desk::hud_rows`: `rows`, `Told`.

Door sum: `131d44f9`

## In and out

In: the display key at the controls (the address book's, H, while the HUD is up: `Flown::hud_call`), the use key held (F: `Flown::hud_cursor`, the
window then frees the mouse and tells where it is, `hud_pointer`), the mode, its path in space, the land's places, the sky's bodies, the rail on the
window. Out: marks; the target kept, marked gold as a destination ([places](the-jumpers-hud-places.md)); the hints (`Flown::hud_keys`).

## How it is built

**Called** (`Displays::call`): the mode's displays in turn, then put away: hover and flight THE LAND then SYSTEM, space ORBIT then SYSTEM; a display
the mode does not call is put away. **Coming out**: the rail lit where it leaves (0.25 s), its tab and spine (to 0.5 s), its rows. Its tab is raised
off the rail 2.8 m up the glass (its reckoning), its name underlined gold, what the key brings next faintly after it; its spine runs along the pillar
64 points in; its words begin 34 points past the spine where it is farthest in, its rows' arrows 200 points on, short of the figures beside the nose.

**Rows** (`hud_rows.rs`): ORBIT its apoapsis and periapsis (amber, "under the ground", where it is), how fast at the lowest it comes (as the stars see
it), and where it meets the ground and how soon, to pick; SYSTEM the system's bodies nearest first, six at most; THE LAND its places nearest the jumper
within 2,000 km, three, each with its fact (phase 7 adds the land's own rows). A pick: a node on the spine, its line to an arrow, its name over the line,
its fact and how far under it.

**Picked**: the use key held with a display out frees the cursor; a row under it is lit, its line runs on dashed to its place on the glass; let go there,
its place (or body) is kept as the target, gold, docked when out of sight, again to let it go. **By itself**: where the path meets the ground within
3 min, the rail flashes amber where the orbit's leaves, 1.5 s, then it comes out; put away by the key, it waits till the path no longer does.
**Put away**: 10 s after it was last looked at (its middle within 15 % of the window's width of the view's) or used, it fades over 1 s.

## What is modular

Another display: a `Shown`, its place in `calls`, its rows in `hud_rows::rows`.

## What must hold

- The key brings each display in turn, `the_key_brings_each_display_in_turn`; the orbit's comes by itself once the rail warned, not again till the path
  changed, `the_orbit_s_comes_by_itself_when_the_ground_is_near`; a row let go over is kept, again no longer, `a_row_let_go_over_is_kept_as_the_target`;
  not looked at, put away, `a_display_not_looked_at_is_put_away`.
- From the seat: the land's display called in flight, its rows; the orbit's out by itself in space: `it_shows_from_the_pilot_s_seat_in_each_mode`.

## Why so

H and F as the second round has them: at the controls the address book is not what one reaches for, and F does nothing while seated. The cursor only
while F is held, so the view is never left without the mouse.

## Cost

Its rows made each frame into a list kept; a few dozen marks.

## State

Written on 2026-12-22 (the owner: "Finish the HUD plan"). Seen in pictures by `desk/tests/hud.rs`. Not yet: the orbit's sketch of the second round;
the dimmer of the holo displays (the cockpit's dimmers cannot be turned in the Rust game yet: `hud_seen` waits for them); the cursor tried by hand.
