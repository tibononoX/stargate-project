//! uses: made/inputs, sheet, sums

// A sand's shore as a pixel sees it (rust-plan/20-the-ground, part 32): where its bare sand ends, among tufts; how far up the sea has wetted it, until the water tells that itself
// (rust-plan/28-water, WA7); the scraps of weed the last high water left; shells; the sand's own paler and darker stretches.

// How far up its sand is wet, m over its sea; how high the weed lies.
const SHORE_WET_: f32 = 0.75;
const SHORE_WEED_: f32 = 1.3;

// How much of a pixel is its bare sand, by what the land's points tell (`pieceShore_`), its edge torn as tufts tear it. q: its step from its frame's middle; d: its way out; px: a pixel there, m.
fn shoreEdge_(q: vec3f, d: vec3f, px: f32) -> f32 {
  let told: f32 = pieceShore_;
  if (told <= 0.0) {
    return 0.0;
  }
  let p: vec2f = sheetAt_(q, d);
  let near_: f32 = 1.0 - lost(px, 4.0);
  let rag: f32 = 0.7 * near_ * (sheetSoft_(p, 223, 7421).x - 0.5) + 0.5 * (1.0 - lost(px, 0.8)) * (sheetSoft_(p, 1201, 7422).x - 0.5);
  let sharp: f32 = mix(0.5, 0.16, near_);
  return smoothstep(0.5 - sharp, 0.5 + sharp, told + rag);
}

// What lies on its sand: .xyz its tone; .w how much of it is weed. high: over its sea, m; soft: how much of that a pixel spans.
fn shoreLies_(q: vec3f, d: vec3f, high: f32, soft: f32, px: f32) -> vec4f {
  let p: vec2f = sheetAt_(q, d);
  let broad: f32 = 0.16 * (sheetSoft_(p, 61, 7431).x - 0.5) + 0.12 * (sheetSoft_(p, 149, 7432).x - 0.5) * (1.0 - lost(px, 7.0));
  let fine: f32 = 0.22 * (sheetSoft_(p, 3001, 7433).x - 0.5) * (1.0 - lost(px, 0.34));
  var tone: vec3f = vec3f(1.0 + broad + fine) * vec3f(1.0, 1.0 - 0.10 * broad, 1.0 - 0.35 * broad);
  var weed: f32 = 0.0;
  let near_: f32 = 1.0 - lost(px, 0.6);
  if (near_ > 0.0 && high > 0.7 && high < 2.4) {
    // (Scraps, a few metres long, most of its length without any: as two lines they wandered along a flat beach like a map's contours and ringed its hollows.)
    let at: f32 = high + 0.24 * (sheetSoft_(p, 61, 7434).x - 0.5) + 0.12 * (sheetSoft_(p, 443, 7435).x - 0.5);
    let off: f32 = (at - SHORE_WEED_) / (0.22 + soft);
    let some: f32 = exp_(-off * off) * smoothstep(0.56, 0.74, sheetSoft_(p, 173, 7443).x);
    let clumps: f32 = 0.35 * sheetSoft_(p, 1301, 7436).x + 0.65 * sheetSoft_(p, 4001, 7437).x + 0.4 * (sheetSoft_(p, 101, 7438).x - 0.5);
    weed = 0.65 * near_ * some * mix(smoothstep(0.60, 0.70, clumps), 0.15, lost(px, 0.25));
    // (Shells and small stones by it: pale bits a few cm wide, seen at one's feet alone.)
    let bits: f32 = smoothstep(0.80, 0.90, sheetSoft_(p, 20011, 7439).x) * smoothstep(0.40, 0.65, sheetSoft_(p, 443, 7440).x) * smoothstep(0.9, 1.2, at) * (1.0 - smoothstep(1.8, 2.2, at));
    tone *= 1.0 + 0.45 * bits * (1.0 - lost(px, 0.05));
  }
  return vec4f(tone, weed);
}

// How wet the sea keeps it so high over it, 0 to 1.
fn shoreWet_(q: vec3f, d: vec3f, high: f32, soft: f32) -> f32 {
  let p: vec2f = sheetAt_(q, d);
  let at: f32 = high + 0.26 * (sheetSoft_(p, 53, 7441).x - 0.5) + 0.10 * (sheetSoft_(p, 401, 7442).x - 0.5);
  return 1.0 - smoothstep(SHORE_WET_ - 0.16 - soft, SHORE_WET_ + 0.10 + soft, at);
}
