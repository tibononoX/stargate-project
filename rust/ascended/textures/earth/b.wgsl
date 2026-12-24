//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Packed and smooth, trodden or washed: shallow swells, fine grit, stones worn level with it; its second face, broad: worn paler in patches, cracked into plates
// where it dried (its first is laid 31 m wide too: a crack in it would be a ditch there).
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 21 + 40 * v, 3);
  let mid: f32 = swells_(uv, 11, 25 + 40 * v, 3);
  let grain: f32 = swells_(uv, 60, 23 + 40 * v, 3);
  let n: vec2i = select(vec2i(9, 38), vec2i(26, 70), v == 1);
  let crowd: vec3f = vec3f(0.08, -0.05, 0.4);
  let at: vec2f = bent_(uv, 0.004, 26, 27);
  let s: Laid_ = things_(at, n.x, 4 + 40 * v, Things_(0.6, 0.14, 0.62, 2.4, 1.6, 7, 0.7, 0.55, 0.45, 0.25, 2.6, 0.05, crowd, 4, 0.35));
  let g: Laid_ = things_(at, n.y, 5 + 40 * v, Things_(0.5, 0.25, 0.85, 2.2, 1.4, 6, 0.6, 0.7, 0.3, 0.3, 2.2, 0.1, crowd, 4, 0.5));
  let hs: vec2f = vec2f(rests_(s, n.x, 0.3), rests_(g, n.y, 0.26));
  let on: f32 = max(hs.x, hs.y);
  let is: f32 = smoothstep(0.0, 0.04, on);
  var l: Laid_ = g;
  if (hs.x >= on) { l = s; }
  let foot: f32 = max(s.foot, 0.6 * g.foot) * (1.0 - is);
  let dry: f32 = smoothstep(-0.05, 0.3, swell_(uv, 4, 28)) * f32(v) * (1.0 - is);
  let c: vec3f = joints_(bent_(bent_(bent_(uv, 0.007, 12, 29), 0.0026, 50, 26), 0.0012, 120, 32), 24, 30, 0.85, 0.036);
  let pit: f32 = pits_(uv, 63, 31 + 40 * v, 0.2) * (1.0 - is);
  let worn: f32 = smoothstep(-0.1, 0.35, low + 0.4 * mid);
  return vec2f(0.44 + 0.09 * low + 0.08 * mid + 0.1 * grain + 0.05 * worn - 0.13 * foot - 0.24 * dry * c.x - 0.03 * dry * c.y - 0.1 * pit + is * (0.12 + 0.06 * rounded_(l) + 0.16 * (l.id - 0.5) + 0.05 * grain),
    clamp(0.38 + 0.28 * low + 0.14 * mid + 0.07 * grain * (1.0 - is) + on - dry * (0.075 * c.x + 0.02 * c.y) - 0.08 * pit, 0.0, 1.0));
}
