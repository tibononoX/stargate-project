# 12, phase 7: the land's information

Part of [12. The jumper's HUD](../12-the-jumpers-hud.md): what phase 7 was built as, and how it was checked. In the game:
[the jumper's HUD, displays](../../../rust/docs/systems/the-jumpers-hud-displays.md) (`hud_land.rs`).

The owner, 2026-12-22: "Finish the HUD plan"; earlier, "planetary informations coming straight out of the planet generation system too". THE LAND's own
rows, before its places, as the second round's `landDisplay`, every figure the world's own:

- **What covers the ground** under it: the cover that has the most of it there, as the land's rules read it (`Under::here`), or the sea; named as the
  covers are ("Jungle", "Temperate rainforest", "Frost-broken stone").
- **Its air** there: its pressure at that ground (the world's air, `sim::air::pressure_at`), the pull in g, its haze in words (clear, light, thick).
- **Its rock and climate**: the world's rock (`rules::environment::rock_of`), its rain a year and its summers' warmth there.
- **The ground ahead** over 20 km, a bar a km (`Under::coarse` along where it goes), each its share of the way from the lowest of them up to the jumper,
  amber where higher than it; its height the gold dashed line over them. Only while it goes somewhere.
- **The river nearest** under it on the map: of the cells within two of the one under it, the one with the most flow where it flows on (from 50 m³/s),
  which way it flows of eight (north the planet's pole, east as the chart's compass has it), its flow, how far; to pick, as any row with a place.
- Then **one place** of phase 5's, the nearest that is not a river's mouth.

**Also in this step** (the owner, 2026-12-22, of a picture of Elite Dangerous's HUD: "Notice how the lines, texts etc don't have a black outline, yet
it's still readable because the colors are luminescent at all times. Inspire yourself from that"): no dark edge round any mark. Each is lit in its own
colour, its core laid over what is behind, the light round it (a line's glow, a letter's 2 px edge) its colour too, added (`draw/shaders/pass/hud.wgsl`).
The rule of how it is drawn, 6, says so now. Over a white sky the palest colours (gold, white) stood out less than they did; shown a mockup of them
beside a saturated set, the owner chose it ("Use saturated"): gold #ffbe2e, cyan #16d8ff, blue #2a7dff, pale #9fe0ff, white #ffffff, and danger
red-orange #ff5a36, apart from the gold (`desk/src/hud_painter.rs`). Over cloud the gold figures now hold; at night and in space they glow.

**Checked by itself**: which way a river flows, of eight (`a_river_s_way_is_said_by_the_compass`). From the seat (`it_shows_from_the_pilot_s_seat_in_each_mode`,
`out/hud-flight-land.rgba`): flying at 1,185 m over world 3000, "Jungle", "958 hPa · 1.14 g · light haze", "limestone · 2.1 m rain a year · 31 °C summers",
the ground ahead nearly level against its height, "River · flows S" 10,545 m³/s 248 km off, an active volcano of 3,141 m; six rows. **By the owner**:
from the seat.
