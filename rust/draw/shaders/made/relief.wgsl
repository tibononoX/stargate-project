// Made from the game's shaders by tools/today/modules.mjs.
//! uses: relief

fn rolled(over: f32) -> f32 {
  return bySea_(over, 600.0, 1000.0);
}

fn shored(over: f32, mid: f32, relief: f32, mean: f32) -> f32 {
  let own: f32 = relief - mean;
  let off: f32 = 0.04 * max(0.0, 1.0 - abs(over) / select(12.0, 40.0, over > 0.0)) * own;
  let o: f32 = over + off;
  let x: f32 = rolled(o) * mid + hilled(o) * select(own, relief, o > 0.0);
  let adds: f32 = off + select(x, -o - o * o / (4.0 * x), o > 0.0 && x < -0.5 * o);
  let h: f32 = over + adds;
  return adds + select((4.0 * h) / (1.0 - h), 0.8 * min(1.0, h / 0.06) * max(0.0, 1.0 - h / 40.0), h > 0.0);
}
