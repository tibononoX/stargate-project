//! uses: bound, made/blocks, ground/painting, stones/crystals, stones/courses
// Its floor: clay that settled, trodden and dried, broken stone of every size lying in it, more of it here and there. Told: how pale it is, how high it stands.
fn painted(uv: vec2f) -> vec2f {
  let p: vec2f = bent_(uv, 0.008, 11, 1501);
  let large: Laid_ = things_(p, 6, 1503, Things_(0.5, 0.25, 1.0, 2.2, 1.6, 6, 0.1, 0.5, 0.2, 0.5, 5.0, 0.16, vec3f(0.25, -0.1, 0.2), 3, 1.0));
  let small: Laid_ = things_(p, 19, 1511, Things_(0.75, 0.3, 1.05, 2.0, 1.7, 6, 0.1, 0.6, 0.15, 0.5, 5.0, 0.16, vec3f(0.2, -0.2, 0.2), 4, 1.0));
  let bits: Laid_ = things_(p, 50, 1519, Things_(0.6, 0.35, 1.0, 1.5, 1.6, 5, 0.2, 0.6, 0.1, 0.4, 4.0, 0.2, vec3f(0.15, -0.15, 0.25), 5, 1.0));
  let clay: f32 = 0.2 * swells_(uv, 4, 1523, 3) + 0.05 * swells_(uv, 27, 1527, 2) + 0.02 * swells_(uv, 80, 1531, 2);
  let l: f32 = 3.2 * large.h / 1.0;
  let s: f32 = 3.2 * small.h * 6.0 / 19.0 * 1.0;
  let b: f32 = 3.2 * bits.h * 6.0 / 50.0;
  let stone: f32 = max(l, max(s, b));
  let which: f32 = select(select(bits.id, small.id, s > b), large.id, l > max(s, b));
  let on: f32 = smoothstep(0.0, 0.03, stone);
  let foot: f32 = max(large.foot, max(0.6 * small.foot, 0.3 * bits.foot));
  let grit: f32 = swells_(uv, 58, 1535, 2);
  return vec2f(mix(0.42 + 0.2 * clay - 0.05 * foot, 0.58 + 0.2 * (which - 0.5), on) + 0.1 * grit, 0.25 + 0.8 * clay + stone - 0.02 * foot + 0.01 * grit);
}
