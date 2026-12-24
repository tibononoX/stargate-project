//! uses: bound, made/blocks, textures/painting, textures/leaf
// Its colours by the scale.

// Fallen leaves lying thick: three deep, of the kinds its world's woods shed, ribbed and curled, each its own brown, dark between them where older ones rot;
// its second face, broad: heaped here, thin there.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 861, 0.8, 0.8, 0.5);
  }
  let low: f32 = swells_(uv, 3, 871, 3);
  let l: Pile_ = piled_(uv, 15, 873, 3, 0.8, 0.6);
  let is: f32 = step(1e-4, l.h);
  let fine: f32 = swells_(uv, 56, 879, 3);
  let spot: f32 = smoothstep(0.12, 0.3, swells_(uv + 0.31 * vec2f(l.id, fract(7.0 * l.id)), 30, 881, 2));
  return vec2f(0.28 + 0.06 * low + 0.1 * fine + is * (0.18 + 0.34 * (l.id - 0.45) + 0.1 * l.vein + 0.12 * (l.curl - 0.5) - 0.12 * spot) - 0.16 * l.under,
    clamp(0.06 + 0.12 * low + 0.05 * fine + 0.78 * l.h, 0.0, 1.0));
}
