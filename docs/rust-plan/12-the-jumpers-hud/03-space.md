# 12, phase 4: space

Part of [12. The jumper's HUD](../12-the-jumpers-hud.md): what phase 4 was built as, and how it was checked. In the game:
[the jumper's HUD in space](../../../rust/docs/systems/the-jumpers-hud-space.md).

The owner, 2026-12-22: "Finish the HUD plan". In space mode only; as `edge-space` shows it (`edge.html`, `trajectory`), its numbers the flight's own.

- **Its path** (`desk/src/hud_orbit.rs`): Kepler's, from where it is and how it goes as the stars see it (the planet's turning added, the drive's speed
  along its nose counted as the figures' apoapsis counts it), 64 places ahead of it: to where it meets the ground, else one turn round, or as far as 20
  radii for a path that leaves. Each place's time by Kepler's equation; each told in the land's frame at that time (the planet turned under it
  meanwhile), so the X lies on the land it will meet. The ground: a sphere as high as the land where it last met it (`Under::coarse`), or the sea. None
  far out or where a moon carries it (their pulls rule there).
- **Drawn** (`desk/src/hud_space.rs`): each place as the frame draws it, none behind the planet nor within 200 m of the eye; gold, fading to half as it
  goes, a chevron every eighth place pointing its way; its highest and lowest where it comes there, a diamond and "AP"/"PE" with the height; where it meets
  the ground an amber X, "meets the ground", how soon, the periapsis under the ground; rings round it within 3 min.
- **Docked on the glass's edge** (`desk/src/hud_dock.rs`): what is not seen through the glass (its way from the eye meets the frame's face outside the
  glass's outline, or it is off the window) is docked where its way from the view's middle leaves what is seen, 34 points in from the window's edge: an
  arrow, its name and how far beside it. Where it goes ("going", gold) in every mode; the X ("meets the ground", amber) when out of sight. Phase 5's
  destinations are docked the same way.

**Checked by itself**: a round orbit keeps its height and takes its period (`a_round_orbit_keeps_its_height`); a path into the ground meets it where a
step-by-step flight of 0.05 s falls, within 2 km and 2 s (`a_path_into_the_ground_meets_it_where_it_falls`); where it meets is on the turning land
(`where_it_meets_is_on_the_turning_land`); its highest then its lowest, each at its height (`its_highest_and_lowest_come_in_turn`); a path that leaves has
no highest (`a_path_that_leaves_has_no_highest`); a time said as "42 s", "4 min 10 s", "2 h 05 min" (`a_time_is_said_in_its_units`); climbing out of
world 3000 into space mode at 101 km on a path that falls back, where it meets the ground is marked while it is still high: "in 1 min 45 s", its highest
111.7 km (`it_shows_from_the_pilot_s_seat_in_each_mode`, picture `out/hud-space.rgba`; the HUD 0.25 ms in its middle frame, 584 marks). **By the
owner**: beside `edge-space`.

The rail's warning in amber before the orbit's display comes out by itself came with [phase 6](05-displays.md). The path is that of its present speed: the
drive's push while it is held is not foretold.
