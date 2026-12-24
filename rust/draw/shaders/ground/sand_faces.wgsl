//! uses: bound, ground/painting, ground/stone, made/blocks

// Sand as it is painted: rippled, smooth, pebbly (rust-plan/20, parts 9 and 16; the owner, 2026-12-24: "Yes, all of them"), once for a world: three looks of one kind of
// ground, each of two faces, one 1.7 m wide and a broad one. Their colours are by the scale (ground/scale.wgsl).
// The wind's ripples, some 9 cm apart: they climb with the wind to a sharp crest and fall away behind it, fork, and die out in smooth places; the coarse pale
// grains on the crests, the fine dark ones between. Its second face, broad and sheltered: soft hollows alone.
fn sandRippled_(uv: vec2f) -> vec2f {
  let low: f32 = swells_(uv, 3, 58, 3);
  let grain: f32 = grain_(uv, 61);
  let fine: f32 = swells_(uv, 48, 62, 2);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(uv, 4, 64, 4);
    return vec2f(0.48 + 0.08 * broad + 0.03 * grain + 0.03 * fine, 0.46 + 0.46 * broad + 0.012 * grain + 0.05 * fine);
  }
  let r: vec2f = ripples_(bent_(uv, 0.006, 9, 65), vec3f(2.0, 18.0, 1.0), vec3f(0.0, 20.0, 0.75), vec3f(4.0, 17.0, 0.6), 51);
  let alive: f32 = smoothstep(0.05, 0.36, r.y) * (0.35 + 0.65 * smoothstep(-0.45, 0.0, swell_(uv, 3, 57)));
  let x: f32 = rippled_(r.x);
  let up: f32 = alive * (x - 0.4);
  let crest: f32 = alive * smoothstep(0.62, 1.0, x);
  return vec2f(0.46 + 0.09 * up + 0.08 * crest + 0.05 * low + (0.06 + 0.05 * crest) * grain + 0.03 * fine, 0.42 + 0.68 * up + 0.2 * low + 0.01 * grain + 0.055 * fine);
}
// Nearly smooth: long soft drifts, faint ripples that come and go, coarser grains gathered in the low places; its second face, broad: the drifts, wider.
fn sandSmooth_(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 71 + 40 * v, 3);
  let grain: f32 = grain_(uv, 79);
  let fine: f32 = swells_(uv, 40, 78, 3);
  if (v == 1) {
    return vec2f(0.48 + 0.08 * low + 0.03 * grain + 0.03 * fine, 0.44 + 0.46 * low + 0.012 * grain + 0.05 * fine);
  }
  let r: vec2f = ripples_(bent_(uv, 0.006, 9, 85), vec3f(2.0, 18.0, 1.0), vec3f(-1.0, 21.0, 0.9), vec3f(5.0, 17.0, 0.7), 73);
  let x: f32 = rippled_(r.x);
  let alive: f32 = smoothstep(-0.15, 0.4, swell_(uv, 3, 77)) * smoothstep(0.1, 0.5, r.y);
  let up: f32 = alive * (x - 0.4);
  let coarse: f32 = smoothstep(0.05, 0.4, -low + 0.35 * swell_(uv, 13, 81)) * swells_(uv, 90, 82, 2);
  return vec2f(0.47 + 0.09 * low + 0.06 * up + 0.06 * grain + 0.04 * fine + 0.08 * coarse, 0.42 + 0.42 * low + 0.34 * up + 0.012 * grain + 0.06 * fine + 0.05 * coarse);
}
// Coarse: what the wind could not lift lies on top, pebbles and grit thick here and thin there, the larger with a tail of sand behind them; its second face,
// broad: that same cover in drifts.
fn sandPebbly_(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 91 + 40 * v, 4);
  let grain: f32 = grain_(uv, 99);
  let crowd: vec3f = vec3f(0.05, -0.12, 0.35);
  let n: vec3i = select(vec3i(15, 42, 92), vec3i(48, 86, 140), v == 1);
  let s: Stone_ = lain_(itsStone_());
  let o: Things_ = broken_(Things_(0.36, 0.18, 0.75, 2.4, 0.0, 0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.08, crowd, 5, 0.0), s);
  let a: Laid_ = things_(uv, n.x, 95 + 40 * v, o);
  let b: Laid_ = things_(uv, n.y, 98 + 40 * v, broken_(Things_(0.5, 0.3, 1.0, 2.1, 0.0, 0, 0.0, 0.0, 0.26, 0.0, 0.0, 0.12, crowd, 5, 0.0), s));
  let c: Laid_ = things_(uv, n.z, 101 + 40 * v, broken_(Things_(0.45, 0.45, 1.15, 1.5, 0.0, 0, 0.0, 0.0, 0.22, 0.0, 0.0, 0.14, crowd, 5, 0.0), s));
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
    clamp(0.28 + 0.3 * low + 0.012 * grain * (1.0 - is) + 0.8 * t * (1.0 - is) + on, 0.0, 1.0));
}
// The look `kind` paints: 6, 16 or 17 (ground/looks.wgsl).
fn sandFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 16: { return sandSmooth_(uv); }
    case 17: { return sandPebbly_(uv); }
    default: { return sandRippled_(uv); }
  }
}
