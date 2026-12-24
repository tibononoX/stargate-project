//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Broken: blocks of every size locked against one another, flat faces that meet at sharp edges and lean every way, dark and deep between them; its second face,
// broad (a point of it is 14 mm: no line holds): large faces that lean a little, under lichen in round patches that touch.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let rough: f32 = swells_(uv, 28, 108 + 40 * v, 5);
  let low: f32 = swells_(uv, 3 + v, 109 + 40 * v, 3);
  if (v == 1) {
    let f: Plate_ = plates_(bent_(uv, 0.02, 7, 141), 9, 145);
    let l: Laid_ = things_(bent_(uv, 0.008, 30, 115), 26, 117, Things_(0.85, 0.3, 1.5, 1.8, 1.3, 7, 0.9, 1.0, 0.0, 0.0, 4.0, 0.1, vec3f(0.03, 0.0, 0.4), 4, 0.0));
    let is: f32 = smoothstep(0.0, 0.2, l.h);
    return vec2f(0.48 + 0.08 * (f.id - 0.5) + 0.12 * rough + 0.08 * low + is * (0.06 + 0.14 * (l.id - 0.4) + 0.12 * swell_(uv, 90, 118)),
      clamp(0.5 + 0.22 * leaning_(f) * smoothstep(0.0, 0.2, f.edge) + 0.12 * rough + 0.14 * low, 0.0, 1.0));
  }
  let at: vec2f = bent_(bent_(uv, 0.009, 9, 101), 0.0025, 40, 103);
  // (Blocks of three sizes locked against one another, all angles: the large lean up out of the small, which fill what is between.)
  let every: vec3f = vec3f(1.0, 0.0, 1.0);
  let a: Laid_ = things_(at, 5, 105, Things_(0.6, 0.7, 1.4, 1.2, 1.5, 6, 0.15, 0.5, 0.3, 0.5, 2.6, 0.08, every, 4, 1.0));
  let b: Laid_ = things_(at, 10, 106, Things_(0.95, 0.75, 1.5, 1.4, 1.6, 6, 0.15, 0.6, 0.25, 0.5, 2.4, 0.1, every, 4, 1.0));
  let c: Laid_ = things_(at, 25, 107, Things_(1.0, 0.8, 1.6, 1.4, 1.6, 5, 0.2, 0.7, 0.2, 0.5, 2.2, 0.12, every, 4, 1.0));
  let hs: vec3f = vec3f(0.2 + rests_(a, 5, 0.6) * step(1e-4, a.h), 0.1 + rests_(b, 10, 0.5), rests_(c, 25, 0.3));
  let on: f32 = max(select(0.0, hs.x, a.h > 0.0), max(select(0.0, hs.y, b.h > 0.0), hs.z));
  var l: Laid_ = c;
  if (b.h > 0.0 && hs.y >= on) { l = b; }
  if (a.h > 0.0 && hs.x >= on) { l = a; }
  // (Dark where it is deep between them; each block its own tone, a bed of paler ones here and there.)
  let deep: f32 = 1.0 - smoothstep(0.02, 0.26, on);
  return vec2f(0.5 + 0.22 * (l.id - 0.5) + 0.05 * rounded_(l) + 0.13 * rough + 0.09 * low - 0.2 * deep, clamp(0.06 + on + 0.05 * rough + 0.05 * low, 0.0, 1.0));
}
