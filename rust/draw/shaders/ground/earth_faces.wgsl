//! uses: bound, ground/broad_faces, ground/painting, ground/stone, made/blocks

// Earth as it is painted: crumbly, packed, stony (rust-plan/20, parts 9 and 16; the owner, 2026-12-24: "Yes, all of them"), once for a world: three looks of one kind of
// ground, each of two faces, one 1.7 m wide and a broad one. Their colours are by the scale (ground/scale.wgsl).
// Crumbly: clods of every size, broken and leaning, heaped here and worn down to fine crumbs there, on soft swells, dented where no clod lies, fine cracks where
// it dried; its second face, broad.
fn earthCrumbly_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadLying_(uv, 501, vec3f(0.12, 0.45, 0.6), vec3f(0.1, -0.1, 0.25), 0.6, 0.6, 0.4);
  }
  let at: vec2f = bent_(bent_(uv, 0.007, 14, 71), 0.0022, 52, 77);
  let low: f32 = swells_(uv, 3, 11, 3);
  let n: vec3i = vec3i(9, 22, 50);
  let crowd: vec3f = vec3f(0.1, -0.2, 0.3);
  let big: Laid_ = things_(at, n.x, 1, Things_(0.6, 0.3, 1.05, 2.4, 1.4, 7, 0.45, 0.8, 0.22, 0.45, 2.2, 0.16, crowd, 4, 0.75));
  let mid: Laid_ = things_(at, n.y, 2, Things_(0.8, 0.3, 1.2, 1.9, 1.4, 6, 0.45, 0.9, 0.2, 0.5, 2.0, 0.18, crowd + vec3f(0.12, -0.1, 0.0), 4, 0.7));
  let small: Laid_ = things_(at, n.z, 3, Things_(0.85, 0.4, 1.25, 1.5, 1.3, 5, 0.5, 1.0, 0.15, 0.4, 2.0, 0.2, vec3f(0.35, -0.4, 0.2), 4, 0.4));
  let hs: vec3f = vec3f(rests_(big, n.x, 0.6), rests_(mid, n.y, 0.44), rests_(small, n.z, 0.26));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let is: f32 = smoothstep(0.0, 0.05, on);
  var l: Laid_ = small;
  if (hs.y >= on) { l = mid; }
  if (hs.x >= on) { l = big; }
  // (Its own crumbs on each: another place of the same noise.)
  let crumb: f32 = swells_(uv + is * 0.37 * vec2f(l.id, fract(l.id * 7.3)), 40, 13, 4);
  let foot: f32 = max(big.foot, max(0.75 * mid.foot, 0.45 * small.foot)) * (1.0 - is);
  let p: vec3f = joints_(bent_(uv, 0.0016, 40, 73), 26, 5, 0.75, 0.05);
  let pit: f32 = pits_(uv, 58, 15, 0.2) * (1.0 - is);
  let dry: f32 = smoothstep(0.05, 0.32, swell_(uv, 4, 74)) * (1.0 - is);
  return vec2f(0.42 + 0.11 * low + 0.13 * crumb - 0.1 * pit - 0.2 * foot - 0.16 * dry * p.x + is * (0.05 + 0.11 * rounded_(l) + 0.12 * (l.id - 0.5)),
    clamp(0.2 + 0.24 * low + 0.12 * crumb + on - 0.1 * pit - 0.16 * dry * p.x, 0.0, 1.0));
}
// Packed and smooth, trodden or washed: shallow swells, fine grit, stones worn level with it, cracked into plates a hand wide where it dried; its second face,
// broad: its plates, some of the cracks between them open.
fn earthPacked_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadPlates_(uv, 531, 7, 0.45, 0.03, 0.0);
  }
  let low: f32 = swells_(uv, 3, 21, 3);
  let mid: f32 = swells_(uv, 11, 25, 3);
  let grain: f32 = swells_(uv, 60, 23, 3);
  let n: vec2i = vec2i(9, 38);
  let crowd: vec3f = vec3f(0.08, -0.05, 0.4);
  let at: vec2f = bent_(uv, 0.004, 26, 27);
  let s: Laid_ = things_(at, n.x, 4, Things_(0.6, 0.14, 0.62, 2.4, 1.6, 7, 0.7, 0.55, 0.45, 0.25, 2.6, 0.05, crowd, 4, 0.35));
  let g: Laid_ = things_(at, n.y, 5, Things_(0.5, 0.25, 0.85, 2.2, 1.4, 6, 0.6, 0.7, 0.3, 0.3, 2.2, 0.1, crowd, 4, 0.5));
  let hs: vec2f = vec2f(rests_(s, n.x, 0.3), rests_(g, n.y, 0.26));
  let on: f32 = max(hs.x, hs.y);
  let is: f32 = smoothstep(0.0, 0.04, on);
  var l: Laid_ = g;
  if (hs.x >= on) { l = s; }
  let foot: f32 = max(s.foot, 0.6 * g.foot) * (1.0 - is);
  let dry: f32 = smoothstep(-0.05, 0.3, swell_(uv, 4, 28)) * (1.0 - is);
  let c: vec3f = joints_(bent_(bent_(bent_(uv, 0.007, 12, 29), 0.0026, 50, 26), 0.0012, 120, 32), 11, 30, 0.85, 0.03);
  let pit: f32 = pits_(uv, 63, 31, 0.2) * (1.0 - is);
  let worn: f32 = smoothstep(-0.1, 0.35, low + 0.4 * mid);
  return vec2f(0.44 + 0.09 * low + 0.08 * mid + 0.1 * grain + 0.05 * worn - 0.13 * foot - 0.24 * dry * c.x - 0.03 * dry * c.y - 0.1 * pit + is * (0.12 + 0.06 * rounded_(l) + 0.16 * (l.id - 0.5) + 0.05 * grain),
    clamp(0.38 + 0.28 * low + 0.14 * mid + 0.07 * grain * (1.0 - is) + on - dry * (0.075 * c.x + 0.02 * c.y) - 0.08 * pit, 0.0, 1.0));
}
// Stony: stones broken as their world's stone breaks, their corners a little worn, and pebbles of many sizes, some lying on others, the soil between them; its second face, broad: stonier in patches.
fn earthStony_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadLying_(uv, 561, vec3f(0.35, 0.6, 0.65), vec3f(0.06, -0.02, 0.2), 0.45, 0.5, 0.0);
  }
  let low: f32 = swells_(uv, 3, 31, 3);
  let crowd: vec3f = vec3f(0.12, -0.25, 0.35);
  let n: vec3i = vec3i(8, 20, 48);
  let at: vec2f = bent_(uv, 0.004, 22, 37);
  let s: Stone_ = lain_(itsStone_());
  let a: Laid_ = things_(at, n.x, 41, broken_(Things_(0.36, 0.25, 0.95, 2.4, 0.0, 0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.08, crowd, 4, 0.0), s));
  let b: Laid_ = things_(at, n.y, 44, broken_(Things_(0.6, 0.3, 1.1, 2.2, 0.0, 0, 0.0, 0.0, 0.28, 0.0, 0.0, 0.1, crowd, 4, 0.0), s));
  let c: Laid_ = things_(at, n.z, 47, broken_(Things_(0.75, 0.35, 1.2, 1.8, 0.0, 0, 0.0, 0.0, 0.24, 0.0, 0.0, 0.14, vec3f(0.22, -0.35, 0.3), 4, 0.0), s));
  let hs: vec3f = vec3f(rests_(a, n.x, 0.62), rests_(b, n.y, 0.46), rests_(c, n.z, 0.28));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let is: f32 = smoothstep(0.0, 0.04, on);
  var l: Laid_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let grain: f32 = swells_(uv + is * 0.37 * vec2f(l.id, fract(l.id * 7.3)), select(44, 24, is > 0.5), 33, 4);
  let foot: f32 = max(a.foot, max(0.8 * b.foot, 0.4 * c.foot)) * (1.0 - is);
  return vec2f(0.36 + 0.1 * low + 0.1 * grain - 0.17 * foot + is * (0.17 + 0.1 * rounded_(l) + 0.2 * (l.id - 0.5) + 0.08 * step(0.9, l.id) + 0.05 * grain),
    clamp(0.18 + 0.22 * low + (0.13 - 0.07 * is) * grain + on, 0.0, 1.0));
}
// The look `kind` paints: 1, 14 or 15 (ground/looks.wgsl).
fn earthFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 14: { return earthPacked_(uv); }
    case 15: { return earthStony_(uv); }
    default: { return earthCrumbly_(uv); }
  }
}
