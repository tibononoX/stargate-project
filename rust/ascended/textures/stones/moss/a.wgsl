//! uses: bound, made/blocks, textures/painting, textures/moss
// Moss, whatever rock it is on, 0.55 m a square: its height says where it comes first and where last, so that little or much is laid from one picture, a shoot
// or a tuft at a time (ascended/shaders/faced.wgsl `facedMoss_`). First a mat: feathery shoots of 1 to 3 cm creeping over one another in soft lumps; then
// ("worn") tufts of 2 to 6 cm, their shoots shorter, finer, spreading down their sides, darker between two.
fn painted(uv: vec2f) -> vec2f {
  let tuft: bool = fr.u_paint_variant == 1;
  let low: f32 = select(swells_(bent_(uv, 0.015, 9, 1401), 7, 1403, 3), 0.85 * tufts_(uv), tuft);
  var on: vec2f = vec2f(0.14 + 0.2 * swells_(uv, 60, 1405, 3), 0.3 + 0.7 * low);
  var n: array<i32, 8> = array<i32, 8>(35, 39, 36, 41, 37, 40, 38, 36);
  for (var k: i32 = 0; k < 8; k++) {
    let up: f32 = f32(k) / 7.0;
    let s: Sprig_ = sprigs_(uv, n[k] + select(0, 14, tuft), 1420 + 10 * k + select(0, 100, tuft), tuft, 1.9, select(0.0066, 0.0052, tuft), select(0.0068, 0.006, tuft));
    let tone: f32 = 0.3 + 0.2 * up + 0.22 * (s.id - 0.5) + 0.2 * (s.along - 0.4) + 0.2 * (s.leaf - 0.5) + 0.07 * (1.0 - smoothstep(0.1, 0.4, abs(s.out_))) - 0.08 * abs(s.out_);
    on = vec2f(mix(on.x * (1.0 - 0.34 * s.foot), tone + select(0.3, 0.42, tuft) * low, s.cov), mix(on.y, 0.44 + 0.7 * low + 0.14 * up + 0.12 * s.h - 0.08 * abs(s.out_), s.cov));
  }
  return clamp(on, vec2f(0.0), vec2f(1.0));
}
