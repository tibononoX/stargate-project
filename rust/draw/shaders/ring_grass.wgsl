// The wide rings, 12.5 cm a point and more (draw/src/rings.rs), keep the ground's two paints, the one at one's feet and the one it has from afar (`pastFeet`), in the place of
// their relief, which none sees so wide. The one from afar is kept as the grass standing there makes it, from past where any is drawn (`grassGone_`), as it is; and how to have the
// bare one back of it, nearly: how much of it, and how much straw more or less (`grassed`, its straw the one hue for all). The bare one lies under drawn grass alone: kept
// the other way round, the bare one as it is, a savanna's green patches were grey from 600 m up. Seen the one way up for all, as one flies.
const GRASS_SEEN_: f32 = 0.5;
const RING_STRAW_ = vec3f(0.72, 0.62, 0.42);
fn ringWidth_(point: f32) -> bool { return point > 0.1; }
// The two that make `own` of `grass` as nearly as they can, over the three colours: the root of half of how much of it, and its straw, a quarter more or less, about a half.
fn ringGrassKept_(grass: vec3f, own: vec3f) -> vec2f {
  let gg: f32 = dot(grass, grass) + 1e-5;
  let ss: f32 = dot(RING_STRAW_, RING_STRAW_);
  let gs: f32 = dot(grass, RING_STRAW_);
  let og: f32 = dot(own, grass);
  let straw: f32 = clamp((gg * dot(RING_STRAW_, own) - gs * og) / max(gg * ss - gs * gs, 1e-3 * gg * ss), -0.25, 0.25);
  return vec2f(sqrt(clamp(0.5 * (og - straw * gs) / gg, 0.0, 1.0)), 0.5 + 2.0 * straw);
}
fn ringGrassed_(grass: vec3f, kept: vec2f, gone: f32) -> vec3f {
  return mix(max(grass * 2.0 * kept.x * kept.x + 0.5 * (kept.y - 0.5) * RING_STRAW_, vec3f(0.0)), grass, gone);
}
