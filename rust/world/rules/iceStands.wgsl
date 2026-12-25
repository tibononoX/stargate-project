//! uses: made/blocks, made/look, world

// Where ice stands, and where what broke off it lies (rust-plan/20-the-ground, part 15, I5): towers in crowds where a glacier falls steeply and at its snout,
// here and there on its sheet; where there is no air, the sun's blades, in fields. One rule for the solid ones and for their smallest bits, which their ground
// is painted with: read at a place by its way on the globe (`q`, as `lookAt_` takes it).

// How near a crowd's middle a place is, 0 to 1: they are some 30 to 60 m wide, ragged. Nothing of the land is read: it may be asked before the land is.
fn iceCrowd_(q: vec3f) -> f32 {
  return 0.78 * lookAt_(14, LOOK14_, q, 6061) + 0.22 * lookAt_(28, LOOK28_, q, 6062);
}
// How many stand there, of as many as their law has in a crowd; how many of their blocks lie: round them too, fewer among them.
fn iceStood_(crowd: f32) -> f32 { return smoothstep(0.60, 0.74, crowd); }
fn iceShed_(crowd: f32) -> f32 { return smoothstep(0.50, 0.68, crowd) * (1.0 - 0.35 * iceStood_(crowd)); }
// How much of what broke off a wall of ice lies at its foot, 0 to 1: all along it, in heaps, few at its rim, the most under the wall (`nears`: 1 there).
fn iceHeaps_(crowd: f32, nears: f32) -> f32 { return mix(0.08, 0.5 + 0.5 * smoothstep(0.36, 0.56, crowd), smoothstep(0.0, 0.85, nears)); }
// The most of either.
fn iceMost_(crowd: f32) -> f32 { return smoothstep(0.50, 0.68, crowd); }
// How far the land there breaks its ice, 0 to 1: `steep` its big forms' slope, `bare` how bare its ice is (ice.wgsl `bareIce_`: 1 at a tongue's snout).
fn iceBreaks_(q: vec3f, steep: f32, bare: f32) -> f32 {
  let wide: f32 = lookAt_(24, LOOK24_, q, 6063);
  if (world_.stoneIce_.z > 0.5) {
    return smoothstep(0.5, 0.64, wide);
  }
  return max(max(smoothstep(0.15, 0.3, steep), smoothstep(0.78, 0.94, bare)), smoothstep(0.74, 0.84, wide));
}
