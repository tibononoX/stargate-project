//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Turf seen from above: short blades bent over one another, tuft by tuft each its own way, paler to their tips, dark where one sees down between them; its
// second face, broad: drier and greener in patches.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 801, 0.9, 0.7, 0.5);
  }
  let low: f32 = swells_(uv, 4, 811, 3);
  let at: vec2f = bent_(uv, 0.004, 14, 813);
  let under: Strand_ = strands_(at, 26, 815, Strands_(1.0, 2.3, 0.15, 0.35, 0.7, 1.0));
  let over: Strand_ = strands_(at, 21, 817, Strands_(0.85, 2.5, 0.13, 0.45, 0.75, 1.0));
  let top: f32 = select(0.0, 0.26 + 0.7 * over.h, over.h > 0.0);
  let below: f32 = select(0.0, 0.06 + 0.6 * under.h, under.h > 0.0);
  let on: f32 = max(top, below);
  var l: Strand_ = under;
  if (top >= below) { l = over; }
  let is: f32 = step(1e-4, on);
  let deep: f32 = 1.0 - smoothstep(0.08, 0.42, on);
  let fine: f32 = swells_(uv, 60, 819, 3);
  return vec2f(0.36 + 0.08 * low + 0.05 * fine + is * (0.12 + 0.16 * (l.id - 0.5) + 0.12 * (l.along - 0.4) + 0.05 * (1.0 - abs(l.out_))) - 0.12 * deep,
    clamp(0.08 + 0.12 * low + 0.04 * fine + 0.75 * on, 0.0, 1.0));
}
