# The jumper's HUD: displays

## Job

The displays [the jumper's HUD](the-jumpers-hud.md) calls out of the pillar: the land's, the system's, the orbit's; their rows, the cursor that picks one,
the target kept. As the second round's `display`, `row` and its flow ([its mockups](../../../docs/jumper-plan/14-hud.md), `edge.html`, `edge-flow`);
[part 12 of the plan](../../../docs/rust-plan/12-the-jumpers-hud.md), phase 6. **Not its job**: the keys read and the mouse freed ([the window](window-and-devices.md));
the places and the path they tell of ([places](the-jumpers-hud-places.md), [in space](the-jumpers-hud-space.md)).

## Owns

- `desk/src/hud_display.rs`
- `desk/src/hud_rows.rs`
- `desk/src/hud_land.rs`

**Door**: `desk::hud_display`: `Displays` (`call`, `next`, `point`, `by_itself`, `lay`, `hurry`; `mode`, `out`, `kept`, `rows`), `Shown` (`title`,
`called`), `calls`, `Row` (`of`; `bars`), `Kind` (`Bars`), `BARS`, `To`, `Kept`, `SOON`; `desk::hud_rows`: `rows`, `Told`; `desk::hud_land`: `Facts` (`of`),
`Now`, `rows`, `cover_name` (THE LAND's own rows).

Door sum: `81225c4b`

## In and out

In: the display key at the controls (the address book's, H, while the HUD is up: `Flown::hud_call`), the use key held (F: `Flown::hud_cursor`, the
window then frees the mouse and tells where it is, `hud_pointer`), the mode, its path in space, the land's places, the sky's bodies, the rail on the
window. Out: marks; the target kept, marked gold as a destination ([places](the-jumpers-hud-places.md)); the hints (`Flown::hud_keys`).

## How it is built

**Called** (`Displays::call`): the mode's displays in turn, then put away: hover and flight THE LAND then SYSTEM, space ORBIT then SYSTEM; a display
the mode does not call is put away. **Coming out**: the rail lit where it leaves (0.25 s), its tab and spine (to 0.5 s), its rows. Its tab is raised
off the rail 2.8 m up the glass (its reckoning), its name underlined gold, what the key brings next faintly after it; its spine runs along the pillar
64 points in; each row's words begin 34 points past the spine where it is, following it down, its arrows 200 points past where it is farthest in;
under them a faint pane, its near side along the spine, its edges soft and past their words (`Painter::pane_piece`, in pieces 16 points high): 22 % over
sky (the owner: "more faint, more subtle"), up to 2.3 times that as what is behind it is land, sunlit leaves being bright and busy; one answer for the
whole pane, asked of the frame's depth at 96 places (`landBehind_`, `hud_corners.wgsl`). Where it was laid is kept (`took`): no dock goes under it.

**Rows** (`hud_rows.rs`): ORBIT its apoapsis and periapsis (amber, "under the ground", where its path comes down to it; not as it leaves for good), how fast at the lowest it comes (as the stars see
it), and where it meets the ground and how soon, to pick; SYSTEM the system's bodies nearest first, six at most; THE LAND its places nearest the jumper
within 2,000 km, three, each with its fact; with its own rows first (`hud_land.rs`, phase 7): what covers the ground under it (the cover that has
the most of it, or the sea), its air there (hPa at that ground, the pull in g, its haze), its rock and climate (rain a year, summers' warmth), the
ground ahead over 20 km against its height (a bar a km, each its share of the way from the lowest up to it, amber higher), the river nearest under it on
the map (the most flow within two cells where it flows on, which way, of eight, as the chart's compass has it), then one place, not a river's mouth. A pick: a node on the spine, its line to an arrow, its name over the line,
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
  not looked at, put away, `a_display_not_looked_at_is_put_away`; it warns of the ground only where the path meets it,
  `it_warns_of_the_ground_only_where_it_comes_to_it`.
- From the seat: the land's display called in flight, its rows; the orbit's out by itself in space: `it_shows_from_the_pilot_s_seat_in_each_mode`.

## Why so

H and F as the second round has them: at the controls the address book is not what one reaches for, and F does nothing while seated. The cursor only
while F is held, so the view is never left without the mouse.

## Cost

Its rows made each frame into a list kept; a few dozen marks.

## State

Written on 2026-12-22 (the owner: "Finish the HUD plan"). Seen in pictures by `desk/tests/hud.rs`. Not yet: the orbit's sketch of the second round;
the dimmer of the holo displays (the cockpit's dimmers cannot be turned in the Rust game yet: `hud_seen` waits for them); the cursor tried by hand.
