//! uses: forms, gullies, kit, lattice, relief, sheet, sums, world

// Meadow and steppe (rust-plan/20-the-ground, part 30): nothing hides the land's shape there, so its shape is all there is to see. Dry valleys some 250 m apart that wind and join down the
// slope, their floors flat, one side steeper than the other; down their sides lesser ones, like ribs, 50 to 80 m apart; round tops between, and on the
// flattest of them a shallow dish here and there. Low, the grass is deep green; high, short and pale: its covers say so (made/cover.wgsl `formed_`), its paint, its grass and its flowers follow.

// How much of a meadow a place is: too dry for trees and not yet a desert, or too cool for them; up to some 20 degrees steep; none where nothing grows.
fn meadowLand_(summer: f32, wets: f32, steep: f32) -> f32 {
  return (1.0 - isBare()) * smoothstep(0.50, 0.72, wets) * smoothstep(8.5, 11.0, summer) * (1.0 - smoothstep(0.12, 0.36, steep));
}
// How low and how high it lies on the mean; how deep, m. (Summed over five of world 3000's, 4 km² each, 2026-12-30.)
const MEADOW_MEAN_: vec2f = vec2f(0.26, 0.22);
const MEADOW_BOTH_: f32 = 0.08;
const MEADOW_LIES_: f32 = -4.7;

// Its shape there: .x how high, m; .y how low and green; .z how high and dry.
fn meadows_(q: vec3f, d: vec3f, p: vec2f, px: f32) -> vec3f {
  // (By its map's slope and its broad hills' alone, as a savanna: savannas.wgsl.)
  let rises: vec3f = along_(uphill_ + 0.5 * hillsWay_);
  let steep: f32 = length(rises);
  let swell: vec3f = vec3f(sheetSoft_(p, 2, 7271).x, sheetSoft_(p + vec2f(16.0, 0.0), 2, 7271).x, sheetSoft_(p + vec2f(0.0, 16.0), 2, 7271).x);
  let up: vec2f = (sheetAt_(q + 8.0 * rises / max(steep, 1e-4), d) - p) * (steep / 8.0) + (11.0 / 16.0) * (swell.yz - swell.x);
  let some: vec2f = sheetSoft_(p, 5, 7272);
  let n: i32 = 4;
  let wide: f32 = SHEET_ / f32(n);
  // (Wound by no more than a third of each bend's own length: by three quarters, the ground was squeezed to a third in places, and a valley's side fell 6 m in 5 to a crest like a knife's, 2026-12-30.)
  let bent: vec2f = p + 70.0 * (sheetSoft_(p, 5, 7273) - 0.5) + 18.0 * (sheetSoft_(p, 13, 7274) - 0.5) + 2.5 * (1.0 - lost(px, 19.0)) * (sheetSoft_(p, 53, 7275) - 0.5);
  let g: vec2f = bent / wide;
  let o: vec2f = floor(g);
  let f: vec2f = g - o;
  // (Its ways two cells off too, as a badland's: badlands.wgsl.)
  hagsRound_(sheetCell_.xy * n + vec2i(o), up, 7276, 9);
  hagSteeps_(9);
  // (Broad flat country has shallow ones.)
  let country: f32 = mix(0.55, 1.0, smoothstep(0.008, 0.05, steep)) * mix(0.75, 1.3, some.y);
  let lobes: f32 = mix(0.9, 1.25, some.x) * (0.85 + 0.35 * sheetSoft_(p, 9, 7281).x);
  // (All of them together, each taking its share of what the others leave: where two meet, neither ends at a line.)
  var left_: f32 = 1.0;
  var sum: vec2f = vec2f(0.0);
  for (var i: i32 = 0; i < 25 + lattices.zero; i++) {
    let me: i32 = (i / 5 + 2) * 9 + i % 5 + 2;
    for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
      if (j == 4) {
        continue;
      }
      let to_: i32 = me + (j / 3 - 1) * 9 + j % 3 - 1;
      let a: vec2f = hagAt_[me].xy;
      let way: vec2f = hagAt_[to_].xy - a;
      let t: f32 = clamp(dot(f - a, way) / dot(way, way), 0.0, 1.0);
      let out_: vec2f = f - a - t * way;
      let far: f32 = length(out_) * wide;
      // (Past the reach of the widest of them.)
      if (far > 300.0) {
        continue;
      }
      var runs: f32 = hagRuns_(me, to_, hagSteep_[me]);
      if (runs <= 0.0) {
        continue;
      }
      // (Three in ten begin none of their own, but go on with what comes to them.)
      let into: f32 = hagInto_(me, 0.3, 9);
      runs *= max(step(0.3, hagAt_[me].w), min(1.0, into));
      let met: f32 = smoothstep(0.0, 3.2, mix(into, max(hagInto_(to_, 0.3, 9), 1.0), t));
      let half_: f32 = mix(74.0, 122.0, met);
      // (One side steeper: the one that faces the same way all over a country.)
      let off: f32 = far / (1.0 + 0.2 * (out_.x + 0.6 * out_.y) * wide / (half_ + far));
      // (Its ribs, 50 to 80 m apart, each side's its own, leaning up the valley; none round its ends, where two stretches meet.)
      let one: f32 = min(1.0, far / 45.0);
      let side: f32 = select(-17.0, 17.0, way.x * out_.y - way.y * out_.x > 0.0) * one * one;
      let s: f32 = t * length(way) * wide + 0.45 * off + 60.0 * hagAt_[me].w + side;
      let clear: f32 = smoothstep(0.0, 0.22, t) * (1.0 - smoothstep(0.78, 1.0, t)) * (1.0 - lost(px, 60.0));
      let rib: f32 = clear * (0.62 * cos_(s * 0.0757) + 0.38 * cos_(s * 0.1186 + 7.0 * hagAt_[me].w));
      let foot: f32 = 0.04 + 0.05 * met;
      let its: f32 = runs * (1.0 - smoothstep(foot, 1.0, off / (half_ * lobes * (1.0 + 0.22 * rib))));
      left_ *= 1.0 - its;
      sum += its * vec2f(mix(5.0, 17.0, met), 1.0);
    }
  }
  let in_: f32 = 1.0 - left_;
  let deep: f32 = in_ * country * sum.x / max(sum.y, 1e-5);
  // (Its flattest tops: a dish some 40 m across and a metre deep, one place in three, its edge never round.)
  var dish: f32 = 0.0;
  let flat_: f32 = (1.0 - smoothstep(0.02, 0.05, steep)) * (1.0 - smoothstep(0.02, 0.14, in_)) * (1.0 - lost(px, 20.0));
  if (flat_ > 0.0) {
    let h: vec2f = (p + 11.0 * (sheetSoft_(p, 53, 7277) - 0.5)) * (6.0 / SHEET_);
    let c: vec2f = floor(h);
    let r: vec4f = sheetFour_(sheetCell_.xy * 6 + vec2i(c), 7278);
    let size: f32 = mix(0.075, 0.15, r.w);
    let x: vec2f = (h - c - 0.2 - 0.6 * r.xy) * vec2f(1.0, mix(0.8, 1.25, r.x));
    dish = flat_ * step(r.z, 0.36) * (1.0 - smoothstep(0.25, 1.0, length(x) / size));
  }
  let uneven: f32 = 0.34 * (sheetSoft_(p, 97, 7279).x - 0.5) * (1.0 - lost(px, 8.0));
  // (Pale in broad patches on the tops, not all over them; none of its shape is told by an edge.)
  let dry: f32 = (1.0 - smoothstep(0.05, 0.45, in_)) * smoothstep(0.24, 0.72, sheetField_(p, 9, 7280) + 0.25 * (some.x - 0.5));
  // (Greener all the way down a side, and the more valleys have met there, the more water it has. Come in over the last 15 m to the floor and the same all over it, the green was a dark net
  // with a clean edge on every hill from above, a camouflage print from 18 km: ticket 313.)
  let gathers: f32 = clamp((sum.x / max(sum.y, 1e-5) - 5.0) / 12.0, 0.0, 1.0);
  let low: f32 = max(in_ * in_ * (0.8 + 0.2 * in_) * mix(0.55, 1.0, gathers), 0.9 * dish);
  // (Told as half low at the most: a dry country's lowest places are a badland's floor of washed clay, made/cover.wgsl. And a little of both all over it: so its steep sides are
  // known for a meadow's (made/ground.wgsl `loose_`), whose turf holds where another slope's soil is gone: where a few slopes add up past 34 degrees, one place in a thousand, a grey panel of bare rock lay a hundred metres long, 2026-12-30.)
  return vec3f(uneven - deep - 1.1 * dish, MEADOW_BOTH_ + 0.45 * low, MEADOW_BOTH_ + 0.85 * dry * (1.0 - low) * (1.0 - dish));
}
