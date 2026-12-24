//! uses: bound, ground/broad_faces, ground/painting, ground/stone, made/blocks

// Scree and gravel as they are painted, by their world's stone (rust-plan/20, parts 9 and 16; the owner, 2026-12-24: "Yes, all of them"), once for a world: two looks
// of each, each of two faces, one 1.7 m wide and a broad one. Their colours are by the scale (ground/scale.wgsl).
// Broken stones of every size fallen on one another, in the shape their rock breaks in, dark where one sees down between them; its second face, broad.
fn screeBlocks_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadLying_(uv, 921, vec3f(0.8, 0.9, 0.9), vec3f(0.55, -0.3, 0.05), 0.3, 0.8, 0.0);
  }
  let s: Stone_ = itsStone_();
  let at: vec2f = bent_(uv, 0.004, 26, 931);
  let o: Things_ = broken_(Things_(0.0, 0.0, 0.0, 1.5, 0.0, 0, 0.0, 0.0, 0.16, 0.0, 0.0, 0.14, vec3f(1.0, 0.0, 1.0), 4, 0.0), s);
  let h: Heap_ = heaped_(at, vec3i(6, 13, 30), 933, vec3f(0.55, 0.85, 1.0), vec3f(0.6, 0.65, 0.8), vec3f(1.15, 1.2, 1.45), o);
  let rough: f32 = swells_(uv + 0.31 * vec2f(h.id, fract(7.3 * h.id)), 30, 937, 4);
  let low: f32 = swells_(uv, 3, 939, 2);
  let own: vec2f = grained_(uv, s) * (1.0 - h.deep);
  return vec2f(0.46 + 0.3 * (h.id - 0.5) + 0.08 * h.round_ + 0.13 * rough + 0.06 * low + own.x - 0.27 * h.deep, clamp(0.05 + 0.92 * h.high + 0.05 * rough + 0.06 * low + own.y, 0.0, 1.0));
}
// Fine scree: shards a few fingers wide, close together, a larger stone here and there, dust washed between them in patches; its second face, broad.
fn screeFine_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadLying_(uv, 951, vec3f(0.05, 0.55, 0.9), vec3f(0.2, -0.12, 0.12), 0.5, 0.5, 0.2);
  }
  let s: Stone_ = itsStone_();
  let at: vec2f = bent_(uv, 0.003, 30, 961);
  let o: Things_ = broken_(Things_(0.0, 0.0, 0.0, 1.7, 0.0, 0, 0.0, 0.0, 0.18, 0.0, 0.0, 0.14, vec3f(1.0, 0.0, 1.0), 4, 0.0), s);
  let h: Heap_ = heaped_(at, vec3i(9, 24, 46), 963, vec3f(0.16, 0.9, 1.0), vec3f(0.5, 0.6, 0.8), vec3f(1.1, 1.25, 1.4), o);
  let rough: f32 = swells_(uv + 0.31 * vec2f(h.id, fract(7.3 * h.id)), 40, 967, 3);
  let low: f32 = swells_(uv, 3, 969, 3);
  // (Dust up to a level of its own.)
  let dust: f32 = 0.2 * smoothstep(-0.1, 0.35, swells_(uv, 5, 971, 3));
  let on: f32 = max(h.high, dust);
  let buried: f32 = smoothstep(-0.02, 0.03, dust - h.high);
  return vec2f(mix(0.46 + 0.28 * (h.id - 0.5) + 0.07 * h.round_ + 0.12 * rough - 0.24 * h.deep, 0.42 + 0.12 * rough, buried) + 0.06 * low, clamp(0.08 + 0.9 * on + 0.04 * rough + 0.09 * low, 0.0, 1.0));
}
// Water's pebbles: smooth and rounded, of many sizes, bedded close, each its own shade, sand between the smallest; its second face, broad.
fn gravelWashed_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadLying_(uv, 981, vec3f(0.1, 0.6, 0.95), vec3f(0.35, -0.15, 0.1), 0.2, 0.9, 0.2);
  }
  let o: Things_ = Things_(0.0, 0.0, 0.0, 1.8, 1.7, 9, 0.95, 0.62, 0.12, 0.15, 2.3, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.0);
  let h: Heap_ = heaped_(bent_(uv, 0.003, 24, 991), vec3i(13, 27, 52), 993, vec3f(0.5, 0.85, 1.0), vec3f(0.55, 0.6, 0.75), vec3f(1.15, 1.2, 1.3), o);
  let fine: f32 = swells_(uv, 80, 997, 2);
  let low: f32 = swells_(uv, 3, 999, 3);
  // (One in six or so banded or of another rock: paler, or dark.)
  let odd: f32 = 0.16 * step(0.88, h.id) - 0.14 * step(h.id, 0.1);
  return vec2f(0.46 + 0.26 * (fract(h.id * 5.7) - 0.5) + odd + 0.12 * h.round_ + 0.06 * fine + 0.05 * low - 0.24 * h.deep, clamp(0.06 + 0.9 * h.high + 0.03 * fine + 0.09 * low, 0.0, 1.0));
}
// Broken gravel in its own grit: sharp small stones in the shape their rock breaks in, thick here and thin there, the ground between them fine and packed; its
// second face, broad.
fn gravelBroken_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadLying_(uv, 1011, vec3f(0.12, 0.6, 0.9), vec3f(0.2, -0.12, 0.12), 1.0, 0.0, 0.2);
  }
  let s: Stone_ = lain_(itsStone_());
  let at: vec2f = bent_(uv, 0.003, 26, 1021);
  let crowd: vec3f = vec3f(0.3, -0.3, 0.3);
  let a: Laid_ = things_(at, 15, 1023, broken_(Things_(0.5, 0.35, 0.95, 2.2, 0.0, 0, 0.0, 0.0, 0.26, 0.0, 0.0, 0.1, crowd, 4, 0.0), s));
  let b: Laid_ = things_(at, 31, 1025, broken_(Things_(0.8, 0.4, 1.1, 1.9, 0.0, 0, 0.0, 0.0, 0.24, 0.0, 0.0, 0.12, crowd, 4, 0.0), s));
  let c: Laid_ = things_(at, 62, 1027, broken_(Things_(0.9, 0.5, 1.2, 1.6, 0.0, 0, 0.0, 0.0, 0.22, 0.0, 0.0, 0.16, vec3f(0.45, -0.35, 0.25), 4, 0.0), s));
  let hs: vec3f = vec3f(rests_(a, 15, 0.55), rests_(b, 31, 0.42), rests_(c, 62, 0.28));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let is: f32 = smoothstep(0.0, 0.04, on);
  var l: Laid_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let foot: f32 = max(a.foot, max(0.8 * b.foot, 0.5 * c.foot)) * (1.0 - is);
  let low: f32 = swells_(uv, 3, 1031, 3);
  let grain: f32 = swells_(uv, 60, 1033, 3) + 0.4 * grain_(uv, 1035);
  return vec2f(0.38 + 0.08 * low + 0.12 * grain * (1.0 - 0.5 * is) - 0.14 * foot + is * (0.13 + 0.09 * rounded_(l) + 0.26 * (l.id - 0.5)), clamp(0.2 + 0.2 * low + 0.05 * grain + on, 0.0, 1.0));
}
fn brokenFace_(look: i32, uv: vec2f) -> vec2f {
  switch (look) {
    case 20: { return screeFine_(uv); }
    case 8: { return gravelWashed_(uv); }
    case 21: { return gravelBroken_(uv); }
    default: { return screeBlocks_(uv); }
  }
}
