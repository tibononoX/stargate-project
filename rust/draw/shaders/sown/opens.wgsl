//! uses: made/blocks, made/flora

// How far a small plant's flower is open (docs/plant-maker-plan/27-many-more-flowers.md): a bud as its season comes to it, whole soon after, and of the kinds that close by night
// (forms/src/flora/herbs/blooms.rs `closes`) shut from dusk to dawn. Where its petals fold to when it is: told by its corners (`folded`); a flat head's draw in to its heart
// (herbs.wgsl `drawnIn_`). Read by what draws them near and, for how much of their colour is left by night, far.

// What a corner's fold is counted in, m (`FOLD`).
const FOLD_: f32 = 0.3;

// Whether it is day to a flower that closes by night: each at its own moment, as the sun goes from nine degrees high to two.
fn wakes_(light: f32) -> f32 {
  let at: f32 = 0.15 - 0.08 * fract((light - 0.82) / 0.34 * 5.77);
  return smoothstep(at - 0.05, at, fr.u_sunway.y);
}
// How far one is open whose own number is `k`, on the half of the planet `h` (1 whole); then how much of a bud it still is. The season opens the least numbers first and shuts them last.
fn opens_(k: f32, h: i32, light: f32) -> vec2f {
  let seeds: f32 = tr.u_fruits[h].w;
  let all: f32 = seeds + tr.u_blooms[h].w;
  let season: f32 = clamp((all - k) / max(0.16 * all, 1e-4), 0.0, 1.0);
  let day: f32 = select(1.0, wakes_(light), tr.u_budsOf[h].y > 0.5);
  return select(vec2f(min(season, day), (1.0 - season) * smoothstep(0.04, 0.0, seeds)), vec2f(1.0, 0.0), k < seeds);
}
// Where a corner of a petal is now (its colour its fold: none where it is white).
fn foldedAt_(at: vec3f, mat: i32, fold: vec3f, open: f32) -> vec3f {
  if (mat != 61 || all(fold > vec3f(0.998))) {
    return at;
  }
  return at + (fold * 255.0 - 127.0) / 127.0 * FOLD_ * (1.0 - open);
}
