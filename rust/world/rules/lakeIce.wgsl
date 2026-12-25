//! uses: lattice, made/blocks, made/look, made/turf

// A frozen lake's ice as a whole (rust-plan/20, part 15, I8): clear, its water dark under it, thin snow in drifts on it. One mean for the near land's lakes, whose
// plates are seen near (draw/shaders/ground/plates.wgsl), the small ones its pieces leave out, and the far land's.

// How much of it is under snow, by its summer, °C: three tenths of one that thaws, most of one that never does.
fn lakeSnowed_(summer: f32) -> f32 { return mix(0.85, 0.30, smoothstep(-4.0, 2.0, summer)); }
// Its snow as the wind blew it together, 0 to 1, at p, m: long low drifts straight along the wind of three sizes, each lost to its mean as a pixel grows too wide for it.
fn lakeBlown_(p: vec2f, px: f32) -> f32 {
  let q: vec2f = vec2f(dot(p, vec2f(0.110, 0.994)), dot(p, vec2f(-0.994, 0.110)));
  return 0.40 * mix(same(q / vec2f(46.0, 9.0), 4751), 0.5, lost(px, 9.0)) + 0.34 * mix(same(q / vec2f(17.0, 3.2), 4752), 0.5, lost(px, 3.2)) + 0.26 * mix(same(q / vec2f(6.5, 1.15), 4753), 0.5, lost(px, 1.15));
}
// How much of it lies under snow there, `some` its share of the whole lake: drifts with an edge as sharp as a pixel sees it, their mean from far.
fn lakeCovered_(p: vec2f, some: f32, px: f32) -> f32 {
  // (More of it here, swept clean there, over some hundred metres: never the same all over.)
  let from_: f32 = 0.67 - 0.355 * some + 0.36 * (same(p / vec2f(190.0, 120.0), 4754) - 0.5) + 0.16 * (same(p / vec2f(67.0, 41.0), 4755) - 0.5);
  let soft: f32 = 0.02 + 0.09 * smoothstep(0.3, 4.0, px);
  return mix(smoothstep(from_ - soft, from_ + soft, lakeBlown_(p, px)), some, smoothstep(1.2, 6.0, px));
}
// How cracked the frozen lake at a pixel is, as `lakeCracked_` says it (all of it where nothing says).
var<private> lakeNet_: vec2f = vec2f(1.0);
// How cracked it is there, 0 to 1 (the owner, 2026-12-25: "cracks shouldn't cover ALL lakes or ALL parts of a lake"): its long cracks, which run on alone into its smooth parts; its plates.
// Whole lakes smooth, whole lakes in plates, most of them some of each; the mean of all from far.
// (By the planet's own place, q, not by where one came down: a lake keeps its cracks.)
fn lakeCracked_(q: vec3f, px: f32) -> vec2f {
  let far: f32 = lost(px, 150.0);
  if (far >= 1.0) {
    return vec2f(0.6, 0.45);
  }
  let much: f32 = 0.72 * lookAt_(16, LOOK16_, q, 4756) + 0.28 * lookAt_(13, LOOK13_, q, 4757) + 1.5 * (lookAt_(15, LOOK15_, q, 4758) - 0.5);
  return mix(vec2f(smoothstep(0.30, 0.42, much), smoothstep(0.47, 0.60, much)), vec2f(0.6, 0.45), far);
}
// Its light, `lit`, on so much snow (`much`): the drifts' sides, some half a metre high, brighter toward the light (`to`) and darker away from it.
fn lakeLit_(lit: f32, much: f32, p: vec2f, to: vec3f, px: f32) -> f32 {
  let left: f32 = much * (1.0 - smoothstep(0.6, 2.4, px));
  if (left <= 0.004 || lit <= 0.0) {
    return lit;
  }
  let by: vec2f = 0.5 * to.xz / max(length(to.xz), 1e-3);
  return max(lit + 0.55 * left * length(to.xz) * (lakeBlown_(p - by, px) - lakeBlown_(p + by, px)), 0.35 * lit);
}
// `under`: what its water shows there; `snow`: how much of it is under snow.
fn lakeIceOf_(under: vec3f, snow: f32) -> vec3f {
  // (`under` as dark as `underPlates_` has it on the whole.)
  return mix(mix(mix(under * vec3f(0.67, 0.78, 0.81), vec3f(0.42, 0.70, 0.82), 0.08), vec3f(0.80, 0.90, 0.94), 0.09), fr.u_snow * 0.97, snow);
}
