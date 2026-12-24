//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// Broken: blocks of every size locked against one another, flat faces that meet at edges and lean every way, dark and deep between them, each stone's in the
// shape it breaks in: a granite's heavy and rounded, a basalt's even and square, a sandstone's and a slate's in slabs, a quartz's in splinters. Its second face,
// broad: stained, lichen in patches where things grow.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 591, 0.9, 0.8, mix(0.2, 0.8, fr.u_paint_life));
  }
  let s: Stone_ = itsStone_();
  let own: vec2f = grained_(uv, s);
  let rough: f32 = swells_(uv, 28, 108, 5);
  let low: f32 = swells_(uv, 3, 109, 3);
  let at: vec2f = bent_(bent_(uv, 0.009, 9, 101), 0.0025, 40, 103);
  // (Blocks of three sizes locked against one another, all angles: the large lean up out of the small, which fill what is between. A basalt's are of one size.)
  let every: vec3f = vec3f(1.0, 0.0, 1.0);
  let even: f32 = select(0.0, 1.0, fr.u_paint_rock == 1);
  let few: vec3f = vec3f(0.6, 0.95, 1.0) * mix(vec3f(1.0), vec3f(0.25, 1.0, 1.0), even);
  let least: vec3f = mix(vec3f(0.7, 0.75, 0.8), vec3f(0.9, 1.05, 1.0), even);
  let most: vec3f = mix(vec3f(1.4, 1.5, 1.6), vec3f(1.1, 1.35, 1.4), even);
  let a: Laid_ = things_(at, 5, 105, broken_(Things_(few.x, least.x, most.x, 1.2, 0.0, 0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.08, every, 4, 0.0), s));
  let b: Laid_ = things_(at, 10, 106, broken_(Things_(few.y, least.y, most.y, 1.4, 0.0, 0, 0.0, 0.0, 0.25, 0.0, 0.0, 0.1, every, 4, 0.0), s));
  let c: Laid_ = things_(at, 25, 107, broken_(Things_(few.z, least.z, most.z, 1.4, 0.0, 0, 0.0, 0.0, 0.2, 0.0, 0.0, 0.12, every, 4, 0.0), s));
  let hs: vec3f = vec3f(0.2 + rests_(a, 5, 0.6) * step(1e-4, a.h), 0.1 + rests_(b, 10, 0.5), rests_(c, 25, 0.3));
  let on: f32 = max(select(0.0, hs.x, a.h > 0.0), max(select(0.0, hs.y, b.h > 0.0), hs.z));
  var l: Laid_ = c;
  if (b.h > 0.0 && hs.y >= on) { l = b; }
  if (a.h > 0.0 && hs.x >= on) { l = a; }
  // (Dark where it is deep between them; each block its own tone, a bed of paler ones here and there.)
  let deep: f32 = 1.0 - smoothstep(0.02, 0.26, on);
  return vec2f(0.5 + 0.22 * (l.id - 0.5) + 0.05 * rounded_(l) + 0.15 * rough + 0.1 * low - 0.24 * deep + own.x * (1.0 - deep), clamp(0.06 + on + 0.07 * rough + 0.08 * low + own.y, 0.0, 1.0));
}
