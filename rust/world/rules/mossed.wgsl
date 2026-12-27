//! uses: lattice, made/blocks, made/turf, soils

// How much of its ground moss covers, 0 to 1: a damp climate's (own rain, m a year), on its humus and its litter under trees most, a little on its stony
// ground; in cushions some 0.7 m wide in patches of 3, soft-edged, their mean kept once too small to see.
fn mossed(p: vec2f, rain: f32, humus: f32, litter: f32, stones: f32, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return 0.0;
  }
  // (In a wood's low places and on its mounds whatever its rain.)
  let kept: f32 = max(smoothstep(0.7, 1.8, rain), 0.85 * max(dampOfWoods_() * (1.0 - 0.5 * bedOfWoods_()), backOfWoods_()));
  let on: f32 = kept * clamp(0.9 * humus + 0.6 * litter + 0.4 * stones + 0.6 * max(dampOfWoods_(), backOfWoods_()), 0.0, 1.0);
  if (on <= 0.0) {
    return 0.0;
  }
  let n: f32 = 0.6 * mix(same(p / 3.1, 96), 0.5, lost(px, 3.1)) + 0.4 * mix(same(p / 0.7, 97), 0.5, lost(px, 0.7));
  return 0.8 * on * smoothstep(0.62 - 0.30 * on, 0.74 - 0.30 * on, n + 0.24 * dampOfWoods_() + 0.32 * backOfWoods_());
}
