//! uses: noised, ship_scratches, soft, worn

// What the gate and its DHD keep for good (the owner, 2026-12-30: "The same kind of wear needs to be applied to the stargate (altho notworn paint as its material is supposed to be very durable) / And
// same for DHD ofc"): the ships' scuffs and stains (ship_aged.wgsl), nothing chipped, no other metal under it; its edges rubbed smooth. How much of each its world gave it: world::moment::gate_worn `kept`.
const SCUFFED_: LineSet_ = LineSet_(3.14159265, 0.0036, 0.10, 0.0008, 0.012, 0.05, 0.3, 6000);
const DRAGGED_: LineSet_ = LineSet_(3.14159265, 0.0090, 0.26, 0.0014, 0.012, 0.05, 0.3, 6100);
const CATCHES_: LineSet_ = LineSet_(13.0, 0.0050, 0.08, 0.0003, 0.0045, 0.05, 0.3, 6200);
const STRUCK_: LineSet_ = LineSet_(3.14159265, 0.13, 0.24, 0.0024, 0.03, 0.03, 0.3, 6400);

// Its colour; how much smoother it is; what its scratches send of the light.
struct Kept_ {
  colour: vec3f,
  polish_: f32,
  lit: f32,
}
// Where a pixel of it is: its place, m, in a frame that turns with what turns; on its face, the way most is dragged over it first; along that face, the way to the eye and to the light, added; whether it is
// dragged one way (0) or every way (1); how shut in it is; how far from an edge, m; how much it is touched; how much water runs down it, across that and down it, m.
struct KeptAt_ {
  at_: vec3f,
  q: vec2f,
  h: vec2f,
  ways: f32,
  hollow: f32,
  edge: f32,
  touched: f32,
  wet: f32,
  run: vec2f,
}
fn keptOn_(c: vec3f, k: KeptAt_, takes: f32, px: f32) -> Kept_ {
  let s: vec3f = wrn.kept.xyz * takes;
  if (s.x + s.y + s.z <= 0.0) {
    return Kept_(c, 0.0, 0.0);
  }
  let p: vec3f = noiseTurned_(k.at_ + wrn.kept.w);
  let big: vec4f = roundNoise_(p * 1.3);
  let mid: vec4f = softNoise_(noiseTurned_(p) * 6.1 + 0.6 * big.xyz, 6.1 * px);
  var small: f32 = 0.5;
  if (px < 0.012) {
    small = mix(softNoise_(noiseTurned_(p) * 47.0 + 0.5 * mid.xyz, 47.0 * px).w, 0.5, smoothstep(0.004, 0.012, px));
  }
  var d: vec3f = c;
  // Stained: grime in what is shut in, thin runs straight down what stands still.
  var runs: f32 = 0.0;
  if (k.wet > 0.0) {
    var thin: f32 = 0.35;
    if (px < 0.02) {
      let wide: f32 = softNoise_(vec3f(31.0 * k.run.x, 0.5 * k.run.y, 2.3 + 9.7 * k.run.x), 31.0 * px).w;
      let thinner_: f32 = softNoise_(vec3f(97.0 * k.run.x, 1.2 * k.run.y, 8.1 + 29.0 * k.run.x), 97.0 * px).w;
      thin = mix(0.6 * smoothstep(0.42, 0.7, wide) + 0.5 * smoothstep(0.48, 0.74, thinner_), thin, smoothstep(0.008, 0.02, px));
    }
    runs = k.wet * thin * smoothstep(0.42, 0.68, 0.65 * big.w + 0.35 * mid.w);
  }
  d *= mix(vec3f(1.0), vec3f(0.56, 0.52, 0.46), s.y * clamp(runs + 0.7 * k.hollow * (0.5 + small), 0.0, 1.0));
  // Rubbed smooth: along its edges, softly, and where it is touched.
  let edge: f32 = smoothstep(0.02 + 0.03 * mid.w, 0.0, k.edge + 0.004 * (small - 0.5));
  let rubAll_: f32 = s.x * max(edge * (0.45 + 0.8 * mid.w), 0.7 * k.touched * smoothstep(0.25, 0.7, 0.5 * mid.w + 0.5 * small)) * (1.0 - k.hollow);
  d = mix(d, 1.45 * d + 0.012, 0.6 * min(rubAll_, 1.0));
  // Scuffed, in patches (from afar a patch is only a little paler), and struck here and there.
  let patch_: f32 = smoothstep(0.38, 0.68, 0.55 * big.w + 0.45 * mid.w);
  let much: f32 = s.z * (1.0 - k.hollow);
  d = mix(d, 1.25 * d + 0.008, 0.35 * much * patch_);
  var pale: f32 = 0.0;
  var lit: f32 = 0.0;
  // (Never quite straight.)
  let q: vec2f = k.q + 0.03 * (big.xy - 0.5) + wrn.kept.w;
  if (px < 0.005 && patch_ > 0.0) {
    let turns: vec3f = select(vec3f(-0.03, 0.07, -0.11), vec3f(-0.52, 0.94, 2.05), k.ways > 0.5);
    let a: OneLine_ = strand_(SCUFFED_, q, k.h, turns.x, 0.36 * much * patch_, px);
    let b: OneLine_ = strand_(DRAGGED_, q, k.h, turns.y, 0.3 * much * patch_, px);
    let e: OneLine_ = strand_(SCUFFED_, q + 0.37, k.h, turns.z, 0.26 * much * patch_, px);
    pale = max(max(0.6 * a.much, 0.85 * b.much), 0.5 * e.much);
    lit = a.lit + b.lit + e.lit;
  }
  if (px < 0.0025 && much > 0.0) {
    let shines: f32 = fract(atan2(k.h.x, -k.h.y) / 3.14159265 + 1.0) * CATCHES_.ways;
    let i: f32 = floor(shines);
    let share: f32 = 0.4 * much * (0.2 + 0.8 * patch_);
    let one: OneLine_ = strand_(CATCHES_, q, k.h, i, share, px);
    let next: OneLine_ = strand_(CATCHES_, q, k.h, select(i + 1.0, 0.0, i + 1.0 >= CATCHES_.ways), share, px);
    lit += 0.8 * mix(one.lit, next.lit, shines - i);
  }
  if (px < 0.012 && much > 0.0) {
    let hit: OneLine_ = strand_(STRUCK_, q, k.h, 0.71, 0.22 * much, px);
    pale = max(pale, hit.much);
    lit += hit.lit;
  }
  d = mix(d, 1.55 * d + 0.02, 0.6 * pale);
  return Kept_(d, min(rubAll_ + 0.25 * much * patch_, 1.0), min(lit, 1.5));
}
