# 12, phase 5: places and destinations

Part of [12. The jumper's HUD](../12-the-jumpers-hud.md): what phase 5 was built as, and how it was checked. In the game:
[the jumper's HUD, places and destinations](../../../rust/docs/systems/the-jumpers-hud-places.md).

The owner, 2026-12-22: "Finish the HUD plan". In every mode; as the second round's `place`, `brackets` and `dock` (`edge.html`).

- **The land's places, once a world** (`desk/src/hud_places.rs`), from its making alone, none named (the world names none): its lakes from 100 km² (lake,
  salt lake, frozen lake, salt flat; the area), its volcanoes from 2,000 m or burning (active, dormant or extinct; the height), its calderas, craters and basins from 15 km wide, its
  mountains (a map cell higher than the eight round it, over 2,500 m and rugged; the height), its great rivers' mouths (5,000 m³/s or more to the sea).
- **Drawn**: within 400 km, or nearer than 40 times their size (lakes and mountains seen from orbit); none behind the planet or off the glass; the 24
  nearest the view's middle; within 12° of it three at most open (a stalk, the name white, the fact cyan), never over the figures; the rest a bare cyan
  diamond.
- **Destinations**, gold, never folded: the gate in every mode; in space its world's moons and the giant always, the system's planets where seen. Bracketed
  as wide as they are seen, the name, how far to its ground and, closing on it within an hour, how soon; out of sight, docked on the glass's edge as phase 4
  docks, docks kept 130 points apart.
- **Units** (the owner, 2026-12-22, while it was built: "The units should be ly, ls, km, m and speed switched to c when above 1000km/s"): distances and
  heights in m, km, light-seconds past one, light-years past a tenth of one; speeds in m/s, km/s, then c.

**Checked by itself**: a number parted by thousands and a distance in its units (`a_number_is_parted_by_thousands`); the figures' units
(`figures_are_said_as_the_second_round_shows_them`: "999 km/s", "0.0050 c", "1.5 ls", "2.00 ly"); mountains are the highest cell round
(`mountains_are_the_highest_cell_round`); from the pilot's seat what is behind, under the sill or aside is docked on the glass toward it, what is ahead is
not (`what_is_out_of_sight_is_docked_on_the_glass_s_edge`). In the pictures of `it_shows_from_the_pilot_s_seat_in_each_mode`: world 3000's places found
(827); hovering by its gate, "Stargate 11 m" docked on the pillar; flying at 1,185 m, the gate docked under the sill; in
space at 101 km, Moon II and Moon III docked apart at the top, Moon I and the gate apart on the sill, Planet 9 bracketed at 13,262 ls; the HUD 0.22 ms in space's middle frame, 0.36 in flight's, the docks found by long steps then halved. **By the
owner**: from the seat.

The target kept came with [phase 6](05-displays.md). Not yet: a river's way; peaks finer than the map's cells; a place hidden by hills past 6.5 km.
