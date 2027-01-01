//! uses: bound, made/blocks, ground/painting, stones/crystals, stones/courses
// Its rock from a hand's breadth: grain the water etched, alike at every size, pitted in places, chipped in others; no line in it, which read as folded paper
// from near. Told: how pale a grain is, how high it stands.
fn painted(uv: vec2f) -> vec2f {
  let p: vec2f = bent_(uv, 0.01, 13, 1601);
  var grain: f32 = 0.0;
  var k: i32 = 9;
  for (var i: i32 = 0; i < 5; i++) {
    grain += 2.6 / f32(k) * swell_(p + 0.13 * f32(i), k, 1603 + i);
    k *= 2;
  }
  let there: f32 = smoothstep(-0.2, 0.2, swells_(uv, 3, 1611, 2));
  let pits: f32 = max(pits_(p, 17, 1613, 0.05), 0.6 * pits_(p, 41, 1617, -0.1));
  let chips: f32 = flakes_(p, 13, 1621, -0.14) + 0.6 * flakes_(p + 0.3, 29, 1625, -0.14);
  let specks: f32 = swell_(uv, 120, 1629);
  let h: f32 = 0.42 + 1.15 * grain - 0.16 * there * pits + 0.07 * (1.0 - there) * (chips - 1.2);
  return vec2f(0.5 + 1.1 * grain - 0.2 * there * pits + 0.16 * specks + 0.06 * (1.0 - there) * (1.4 - chips), h);
}
