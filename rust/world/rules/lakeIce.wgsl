//! uses: lakeMean, lattice, made/blocks, made/look, made/turf

// A frozen lake's ice as a whole (rust-plan/20, part 15, I8): clear, its water dark under it, thin snow in drifts on it. One mean for the near land's lakes, whose
// plates are seen near (draw/shaders/ground/plates.wgsl), the small ones its pieces leave out, and the far land's.

// Along the wind and across it there, m: the wind bends a little over some hundred metres, so that no two trails are quite one way.
fn lakeWind_(p: vec2f) -> vec2f {
  return vec2f(dot(p, vec2f(0.110, 0.994)), dot(p, vec2f(-0.994, 0.110)) + 34.0 * (same(p / 260.0, 4760) - 0.5) + 7.0 * (same(p / 61.0, 4761) - 0.5));
}
// One size of its snow's forms, `size` across, m: gone to its mean as a pixel grows too wide for it. Each lies a few degrees off the others (by its number), its cells
// aslant: all on the same rows, they made a weave of the snow from the air.
fn lakeForm_(w: vec2f, size: vec2f, n: i32, px: f32) -> f32 {
  let far: f32 = lost(px, size.y);
  if (far >= 1.0) {
    return 0.5;
  }
  let turn: f32 = 0.05 * f32(n * 7 % 5 - 2);
  return mix(same(vec2f(w.x + (0.9 + 6.0 * turn) * w.y, w.y - turn * w.x) / size, n), 0.5, far);
}
// How high its snow lies, 0 to 1, at a place by the wind (`lakeWind_`): fields some 30 m wide, tongues, ragged down to a hand.
fn lakeBlown_(w: vec2f, px: f32) -> f32 {
  return 0.42 * lakeForm_(w, vec2f(88.0, 33.0), 4751, px) + 0.27 * lakeForm_(w, vec2f(27.0, 8.2), 4752, px) + 0.17 * lakeForm_(w, vec2f(7.4, 2.3), 4753, px)
    + 0.09 * lakeForm_(w, vec2f(2.3, 0.8), 4756, px) + 0.05 * lakeForm_(w, vec2f(0.7, 0.3), 4757, px);
}
// One of its sizes, `by` its share of the height, laid on `sum`: the height (x), and how it rises along the wind and across it, a hand's forms as softly as half a metre of light over
// them would have them (yz).
fn lakeRise_(sum: vec3f, w: vec2f, size: vec2f, by: f32, n: i32, px: f32) -> vec3f {
  let far: f32 = lost(px, size.y);
  if (far >= 1.0) {
    return sum + vec3f(0.5 * by, 0.0, 0.0);
  }
  let turn: f32 = 0.05 * f32(n * 7 % 5 - 2);
  let long: f32 = 0.9 + 6.0 * turn;
  let its: vec3f = sameD_(vec2f(w.x + long * w.y, w.y - turn * w.x) / size, n);
  let up: vec2f = its.yz / size;
  let soft: f32 = by * (1.0 - far) * size.y / (size.y + 0.6);
  return sum + vec3f(by * mix(its.x, 0.5, far), soft * (up.x - turn * up.y), soft * (long * up.x + up.y));
}
// How its snow rises at the pixel, along the wind and across it, kept for its light.
var<private> lakeLean_: vec2f = vec2f(0.0);
// How much of it lies under snow there, `some` its share of the whole lake (the owner, 2026-12-25: "What are the white "trails"/"lines" and can you improve them?"): fields of it, thin and
// ragged at their edges, the ice seen through; and on the lee of each what the wind draws off it, in threads, each its own length. Its mean from far.
fn lakeCovered_(q: vec3f, p: vec2f, some: f32, px: f32) -> f32 {
  let w: vec2f = lakeWind_(p);
  // (More of it here, swept clean there, one lake more than another: by the planet's own place, so that a lake keeps its fields.)
  let from_: f32 = 0.648 - 0.33 * some - 0.28 * (lookAt_(16, LOOK16_, q, 4754) - 0.5) - 0.16 * (lookAt_(15, LOOK15_, q, 4755) - 0.5);
  // (`lakeBlown_`'s five, with their slopes.)
  var rise: vec3f = lakeRise_(vec3f(0.42 * lakeForm_(w, vec2f(88.0, 33.0), 4751, px), 0.0, 0.0), w, vec2f(27.0, 8.2), 0.27, 4752, px);
  rise = lakeRise_(rise, w, vec2f(7.4, 2.3), 0.17, 4753, px);
  rise = lakeRise_(rise, w, vec2f(2.3, 0.8), 0.09, 4756, px);
  rise = lakeRise_(rise, w, vec2f(0.7, 0.3), 0.05, 4757, px);
  lakeLean_ = rise.yz;
  let high: f32 = rise.x;
  // (Well inside a field of it: all snow, whatever its threads.)
  if (high > from_ + 0.151) {
    return mix(1.0, some, smoothstep(1.2, 6.0, px));
  }
  let thread: f32 = 0.65 * lakeForm_(w, vec2f(41.0, 1.15), 4759, px) + 0.35 * lakeForm_(w, vec2f(15.0, 0.33), 4762, px);
  let thick: f32 = smoothstep(from_ - 0.01, from_ + 0.10, high + 0.10 * (thread - 0.5));
  var much: f32 = smoothstep(from_ - 0.004, from_ + 0.02 + 0.03 * min(1.0, px), high) * (0.38 + 0.62 * thick);
  if (thread > 0.42 && much < 0.9) {
    let upwind: f32 = lakeBlown_(w - vec2f(70.0 * (thread - 0.38), 0.0), max(px, 0.65));
    much = max(much, smoothstep(from_ - 0.02, from_ + 0.06, upwind) * 0.8 * smoothstep(0.42, 0.70, thread) * (0.6 + 0.4 * thread));
  }
  return mix(much, some, smoothstep(1.2, 6.0, px));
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
fn lakeLit_(lit: f32, much: f32, to: vec3f, px: f32) -> f32 {
  let left: f32 = much * (1.0 - smoothstep(0.6, 2.4, px));
  if (left <= 0.004 || lit <= 0.0) {
    return lit;
  }
  let by: vec2f = 0.6 * to.xz / max(length(to.xz), 1e-3);
  return max(lit - 1.5 * left * length(to.xz) * dot(lakeLean_, vec2f(dot(by, vec2f(0.110, 0.994)), dot(by, vec2f(-0.994, 0.110)))), 0.35 * lit);
}
