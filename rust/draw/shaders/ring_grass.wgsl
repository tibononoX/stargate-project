// The wide rings, 12.5 cm a point and more (draw/src/rings.rs), keep the ground's two paints, the one at one's feet and the one it has from afar (`pastFeet`), in the place of
// their relief, which none sees so wide; and what the grass standing there makes of that colour from past where any is drawn (`grassGone_`): how much of it is still seen
// between its blades, and how much straw over it (`grassed`, its straw the one hue for all). Seen the one way up for all, as one flies.
const GRASS_SEEN_: f32 = 0.35;
const RING_STRAW_ = vec3f(0.72, 0.62, 0.42);
fn ringWidth_(point: f32) -> bool { return point > 0.1; }
// The two that make `grass` of `own` as nearly as they can, over the three colours.
fn ringGrassKept_(own: vec3f, grass: vec3f) -> vec2f {
  let oo: f32 = dot(own, own) + 1e-5;
  let ss: f32 = dot(RING_STRAW_, RING_STRAW_);
  let os: f32 = dot(own, RING_STRAW_);
  let og: f32 = dot(own, grass);
  let straw: f32 = clamp((oo * dot(RING_STRAW_, grass) - os * og) / max(oo * ss - os * os, 1e-3 * oo * ss), 0.0, 1.0);
  return sqrt(clamp(vec2f(0.5 * (og - straw * os) / oo, straw), vec2f(0.0), vec2f(1.0)));
}
fn ringGrassed_(own: vec3f, kept: vec2f, gone: f32) -> vec3f { return mix(own, own * 2.0 * kept.x * kept.x + kept.y * kept.y * RING_STRAW_, gone); }
