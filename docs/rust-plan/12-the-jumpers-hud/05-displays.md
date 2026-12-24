# 12, phase 6: displays

**Replaced on 2026-12-23** by the three displays of [16, part 6](../16-flying-better/06-the-displays.md), which the owner chose from their mockups; what follows is how the first ones were.

Part of [12. The jumper's HUD](../12-the-jumpers-hud.md): what phase 6 was built as, and how it was checked. In the game:
[the jumper's HUD, displays](../../../rust/docs/systems/the-jumpers-hud-displays.md).

The owner, 2026-12-22: "Finish the HUD plan". As the second round's `display`, `row` and `edge-flow` (`edge.html`).

- **The key** (`desk/src/hud_display.rs`): the address book's (H), at the controls while the HUD is up, brings the mode's displays in turn, then puts
  them away: hover and flight THE LAND then SYSTEM, space ORBIT then SYSTEM. On foot, or with the power down, it is the address book's still. Its hint
  says what it brings next; the "?" of the controls' page says it.
- **Out of the pillar** in three steps (the rail lit where it leaves, its tab and spine, its rows), hung 2.8 m up the glass, its spine along the pillar,
  its words on one edge past it, its rows short of the figures (beside the nose then, in the sill's tab since [the polish](07-the-polish.md)).
- **Rows** (`desk/src/hud_rows.rs`): ORBIT its apses (the periapsis amber, "under the ground"), how fast at the lowest, where it meets the ground and how
  soon; SYSTEM its bodies nearest first; THE LAND its places nearest, each with its fact (its own rows are phase 7's).
- **F held** (use, which does nothing seated) frees the cursor while a display is out; a row under it is lit and its line runs on dashed to its place;
  let go there, it is kept as the target (gold, docked when out of sight), again to let it go: the plan's "target kept".
- **The orbit's by itself** where the path meets the ground within 3 min: the rail flashes amber where it leaves for 1.5 s, then it comes out; put away,
  it waits till the path no longer does.
- **Put away** 10 s after it was last looked at or used, fading over 1 s.
- **Letters**: a sixth size, 20 points, for a display's heading and figures; "²" and "³" added to the HUD's letters (phase 5's "km²" and "m³/s" had none).

**Checked by itself**: the key brings each display in turn and a display the mode does not call is put away (`the_key_brings_each_display_in_turn`);
the orbit's comes by itself once the rail warned, and not again till the path changed (`the_orbit_s_comes_by_itself_when_the_ground_is_near`); a row
let go over is kept, again no longer (`a_row_let_go_over_is_kept_as_the_target`); not looked at, put away (`a_display_not_looked_at_is_put_away`); the
fastest speed of a round orbit is its own (`a_round_orbit_keeps_its_height`). From the seat (`it_shows_from_the_pilot_s_seat_in_each_mode`,
`out/hud-flight-land.rgba`, `-space-orbit`): in flight the land's display called, its three nearest places; then the system's, then put away; in space
at 101 km, falling back in 1 min 45 s, the orbit's out by itself, five rows. **By the owner**: from the seat, the keys by hand.

Not yet: the orbit's sketch; the holo displays' dimmer, as the cockpit's dimmers cannot yet be turned in the Rust game (`hud_seen` waits for them).
