// Where ice has lain for long enough to stand, to break and to end in a wall (the owner, 2026-12-25: "ice towers etc should only be in icy biomes, places constantly iced, and not on
// frozen rivers etc (those towaers take time to exist and can only happen under certain conditions)"): on a glacier or a sheet, never on a river's, a lake's or the sea's; and
// only where the land itself is icy, not where a tongue has run down into a green valley. Asked by what stands and lies on it (iceStands.wgsl), its open cracks
// (iceOpens.wgsl) and its walls (glaciers.wgsl); docs/rust-plan/20, part 15.

// How many °C warmer than its snow line its tongues reach down its valleys, by its snow (rain, m a year): the Earth's dry ranges' glaciers end
// some 400 m under their snow line, its wet coasts' over 1,200 m (New Zealand's into the rain forest).
fn glacierReach(rain: f32) -> f32 {
  return 3.0 + 5.0 * smoothstep(0.2, 1.5, rain);
}
// How icy a glacier's land is, 0 to 1, by its own warmest month, °C, no ice to cool it: frost's bare ground at the most, no moss nor grass.
fn iceYears_(summer: f32) -> f32 { return 1.0 - smoothstep(2.0, 4.0, summer); }
// The same of any ice, by what its land tells: `summer` the warmest month there, as cold as its ice keeps it; `bare` how far down its tongue it is (ice.wgsl `bareIce_`; 0: a sheet's, or
// over its snow line), its own land's warmth by that; a sheet only where it is thick, as its cracks have it.
fn iceLasts_(summer: f32, rain: f32, bare: f32) -> f32 {
  return select(1.0 - smoothstep(-6.0, -3.0, summer), iceYears_(bare * glacierReach(rain) - 1.0), bare > 0.002);
}
