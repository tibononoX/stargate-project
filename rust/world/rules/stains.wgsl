//! uses: made/turf

// The near ground's soft patches of light and of warmth, wherever they are laid, and how they go as the eye goes off.
// How much is left of patches `wide` m across: whole while seven or so of them stand across a picture, none at fifty, by as much at each doubling of the pixel, as a ring of the near ground kept is
// to the next. From 60 m a desert was hundreds of them, all alike, camouflage (the owner, 2026-12-24: "those textures looks bad from this point of view").
fn stainLeft_(wide: f32, px: f32) -> f32 { return 1.0 - clamp(log2(max(px, 1e-5) * 192.0 / wide) / 3.0, 0.0, 1.0); }
// Those with little of their own to hide them: snow, sand, a crust.
fn smoothGround_(kind: i32) -> f32 { return select(0.0, 1.0, kind == 5 || kind == 6 || kind == 9); }
// A ground's tone and warmth over a few sizes, damper and drier, warmer and cooler, their mean as it was; the smooth ones' warmth half the others': from above it was orange beside green on plain sand.
fn broadly_(c: vec3f, p: vec2f, a: i32, b: i32, share: f32, px: f32) -> vec3f {
  let tone_: f32 = 0.4 * (same(p / 2.6, 81) - 0.5) * stainLeft_(2.6, px) + 0.6 * (same(p / 11.0, 82) - 0.5) * stainLeft_(11.0, px);
  let warm: f32 = mix(0.05, 0.027, mix(smoothGround_(b), smoothGround_(a), share)) * (same(p / 29.0, 83) - 0.5) * stainLeft_(29.0, px);
  return c * (1.0 + 0.16 * tone_) * vec3f(1.0 + warm, 1.0, 1.0 - warm);
}
