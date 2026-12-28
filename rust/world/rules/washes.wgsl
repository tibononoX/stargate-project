//! uses: gullies, lattice, relief, sheet, washNet, world

// The stony desert (rust-plan/20-the-ground, part 24): a patchwork of ages. The lowest, the washes' beds, pale and fresh, their threads parting and joining round long bars; over
// them young rough ground; over that the old flats, darkest at their hearts, even and all but bare, their rims eaten by small head washes. A border between two is always a bank or a bed.

// How much of a stony desert a place is: dry, not yet sand, no colder than its frost would part it, never steep.
fn stonyDesert_(mean: f32, wets: f32, steep: f32) -> f32 {
  return (1.0 - smoothstep(0.42, 0.56, wets)) * smoothstep(0.075, 0.115, wets) * smoothstep(-5.0, -2.5, mean) * (1.0 - smoothstep(0.03, 0.09, steep));
}
// How low (pale, washed) and how high (old, dark) such a place lies on the mean.
const DESERT_MEAN_: vec2f = vec2f(0.17, 0.36);

// How much more of the old than the mean, 0 (little) to 1 (much), some 4 km across; how much of it is old where so much is, its flats too small to see.
fn oldThere_(p: vec2f) -> f32 {
  return smoothstep(0.25, 0.75, sheetBroad_(p, 2, 7157));
}
fn oldLies_(old: f32) -> f32 {
  return mix(0.21, 0.53, old);
}

// Such a desert's shape there: .x how high, m; .y how much of a bed; .z how dark its stones' skin is, 1 at an old flat's heart.
fn washes_(q: vec3f, d: vec3f, p: vec2f, px: f32) -> vec3f {
  // (By its map's slope and its broad hills': by all its slope the ways turned within a metre at every crest and gully, and the land jumped there, up to 14 m, 2026-12-27.)
  let rises: vec3f = along_(uphill_ + 0.4 * hillsWay_);
  let steep: f32 = length(rises);
  let swell: vec3f = vec3f(sheetSoft_(p, 2, 7151).x, sheetSoft_(p + vec2f(16.0, 0.0), 2, 7151).x, sheetSoft_(p + vec2f(0.0, 16.0), 2, 7151).x);
  let up: vec2f = (sheetAt_(q + 8.0 * rises / max(steep, 1e-4), d) - p) * (steep / 8.0) + (9.0 / 16.0) * (swell.yz - swell.x);
  let some: vec2f = sheetSoft_(p, 13, 7152);
  let ragged: vec2f = 1.5 * (1.0 - lost(px, 6.8)) * (sheetSoft_(p, 151, 7154) - 0.5);
  let winds: vec2f = 9.0 * (sheetSoft_(p, 33, 7155) - 0.5) + ragged;
  washIn_ = -160.0;
  washKeeps_ = 1.0;
  washThread_ = 0.0;
  washHead_ = 0.0;
  washNet_(p + 46.0 * (sheetSoft_(p, 9, 7156) - 0.5) + winds, up, 5, 7160, false, mix(0.55, 1.6, some.x), px);
  let headed: f32 = 1.0 - lost(px, 9.0);
  if (headed > 0.0) {
    washNet_(p + winds + 2.0 * ragged, up, 19, 7170, true, mix(0.7, 1.4, some.y), px);
    washHead_ *= headed;
  }
  let side: f32 = max(mix(0.5, 2.4, some.y), 0.9 * px);
  let bed: f32 = washKeeps_ * smoothstep(-side, side, washIn_);
  // (More of the old in some countries, more of the young in others, 4 km across; none of it close by a great bed but here and there, where the bed cuts into it.)
  let old_: f32 = mix(-0.34, 0.16, oldThere_(p));
  let far: f32 = min(-washIn_, 90.0) - 13.0 + 150.0 * (sheetField_(p, 5, 7153) - 0.5 + old_) + 14.0 * (some.x - 0.5) + 3.0 * ragged.x;
  let bank: f32 = max(mix(1.3, 4.5, some.x), 1.1 * px);
  let head: f32 = washHead_ * (1.0 - bed);
  let old: f32 = smoothstep(-bank, bank, far) * (1.0 - bed);
  let bars: f32 = (1.0 - lost(px, 7.0)) * (sheetSoft_(p, 146, 7158).x - 0.5);
  let h: f32 = -mix(0.7, 1.4, some.x) * bed - 0.4 * washThread_ * bed + (0.4 * bars * (1.0 - old) + 0.25 * bed * (1.0 - washThread_)) + old * mix(0.9, 2.6, some.y) - head * (0.4 + 0.7 * old);
  // (Its stones' skin darkens little by little from a flat's rim to its heart, and is begun on the young ground that comes to one: dark and pale alone, parted by a noise cut at one
  // value, were a camouflage print from 1 km to 30, 2026-12-27. The bank itself keeps a fifth of it.)
  let skin: f32 = mix(0.34 * smoothstep(-110.0, 0.0, far), 0.52 + 0.48 * smoothstep(0.0, 62.0, far), old) * (1.0 + 0.013 * (winds.x + winds.y));
  return vec3f(h, max(bed * mix(0.45, 1.0, washThread_), head), min(1.0, skin) * (1.0 - bed) * (1.0 - head));
}
