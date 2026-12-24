//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Turf seen from above: short blades bent over one another, tuft by tuft each its own way, paler to their tips, dark where one sees down between them; its
// second face, broad: drier and greener in patches.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 801, 0.9, 0.7, 0.5);
  }
  let low: f32 = swells_(uv, 4, 811, 3);
  // (Its tufts, a hand wide, grown into one another; blades some 6 mm wide over them, three deep: thicker ones read as string.)
  let tuft: Laid_ = things_(bent_(uv, 0.014, 11, 813), 12, 821, Things_(1.0, 0.8, 1.6, 1.4, 1.4, 9, 0.95, 0.42, 0.1, 0.1, 2.0, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.0));
  let mound: f32 = min(1.0, 2.0 * rests_(tuft, 12, 0.45));
  let at: vec2f = bent_(uv, 0.004, 14, 814);
  let a: Strand_ = strands_(at, 46, 815, Strands_(1.0, 2.6, 0.085, 0.3, 0.75, 1.0));
  let b: Strand_ = strands_(at, 41, 817, Strands_(1.0, 2.6, 0.08, 0.35, 0.65, 1.0));
  let c: Strand_ = strands_(at, 37, 819, Strands_(1.0, 2.5, 0.09, 0.3, 0.8, 1.0));
  let hs: vec3f = vec3f(select(0.0, 0.3 + 0.6 * a.h, a.h > 0.0), select(0.0, 0.18 + 0.6 * b.h, b.h > 0.0), select(0.0, 0.05 + 0.6 * c.h, c.h > 0.0));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  var l: Strand_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let is: f32 = step(1e-4, on);
  let deep: f32 = 1.0 - smoothstep(0.15, 0.6, on * (0.55 + 0.45 * mound));
  let fine: f32 = swells_(uv, 60, 823, 3);
  return vec2f(0.38 + 0.08 * low + 0.05 * fine + is * (0.09 + 0.13 * (l.id - 0.5) + 0.12 * (l.along - 0.4)) + 0.09 * (mound - 0.5) - 0.13 * deep,
    clamp(0.1 + 0.12 * low + 0.03 * fine + 0.36 * mound + 0.32 * on, 0.0, 1.0));
}
