//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Coarse: what the wind could not lift lies on top, pebbles and grit thick here and thin there, the larger with a tail of sand behind them; its second face,
// broad: that same cover in drifts.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 91 + 40 * v, 4);
  let grain: f32 = grain_(uv, 99);
  let crowd: vec3f = vec3f(0.08, -0.2, 0.35);
  let n: vec3i = select(vec3i(15, 42, 92), vec3i(48, 86, 140), v == 1);
  let o: Things_ = Things_(0.42, 0.18, 0.75, 2.4, 1.5, 7, 0.75, 0.8, 0.25, 0.25, 2.3, 0.08, crowd, 5, 0.6);
  let a: Laid_ = things_(uv, n.x, 95 + 40 * v, o);
  let b: Laid_ = things_(uv, n.y, 98 + 40 * v, Things_(0.6, 0.3, 1.0, 1.9, 1.5, 6, 0.75, 0.9, 0.2, 0.3, 2.1, 0.12, crowd, 5, 0.5));
  let c: Laid_ = things_(uv, n.z, 101 + 40 * v, Things_(0.6, 0.5, 1.15, 1.2, 1.3, 5, 0.75, 0.9, 0.2, 0.3, 2.0, 0.14, crowd, 5, 0.0));
  var t: f32 = 0.0;
  if (v == 0) { t = tails_(uv, n.x, 95, o, 3.2); }
  let hs: vec3f = vec3f(rests_(a, n.x, 0.5), rests_(b, n.y, 0.36), rests_(c, n.z, 0.2));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let is: f32 = smoothstep(0.0, 0.05, on);
  var l: Laid_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let foot: f32 = max(a.foot, 0.6 * b.foot) * (1.0 - is);
  return vec2f(0.46 + 0.08 * low + 0.05 * grain + 0.2 * t - 0.09 * foot + is * (0.03 + 0.09 * rounded_(l) + 0.24 * (l.id - 0.5) - 0.1 * step(l.id, 0.12)),
    clamp(0.28 + 0.24 * low + 0.045 * grain * (1.0 - is) + 0.8 * t * (1.0 - is) + on, 0.0, 1.0));
}
