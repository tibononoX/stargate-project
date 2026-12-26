//! uses: kit, made/cover, made/inputs, sums, world

// The cover that has most of a place of a planet's map, its number in the land's table: the land's own covers there (coverWeights), their borders unbroken,
// without what water or fire lays; of two alike, the first. Its summer's warmth and half its year's swing, °C; its rain, m a year; what its rain's season adds
// to its dry edge and how much of its rain its driest month has; how mountainous; so high over its sea, m.
fn coverMost(summer: f32, half_: f32, rain: f32, season: vec2f, belts: f32, above: f32) -> i32 {
  let warm: f32 = summer - half_;
  let wets: f32 = rain / max(0.02, 0.02 * warm + season.x);
  formTold_ = vec2f(0.0);
  coverWeights(summer, warm, warm - half_, wets, growingWarmth(warm, half_), dryOf(rain, season.y), season.x, belts, 0.0, 0.0, above);
  var all: array<f32, 24> = array<f32, 24>(cw0_, cw1_, cw2_, cw3_, cw4_, cw5_, cw6_, cw7_, cw8_, cw9_, cw10_, cw11_, cw12_, cw13_, cw14_, cw15_, cw16_, cw17_, cw18_, cw19_, cw20_, cw21_, cw22_, cw23_);
  var most: i32 = 0;
  for (var k: i32 = 1; k < 24; k++) {
    if (all[k] > all[most]) {
      most = k;
    }
  }
  return most;
}
