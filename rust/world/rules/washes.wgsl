//! uses: forms, gullies, lattice, relief, sheet, sums, world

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

// How far within its nearest bed's edge a place is, m, under 0 out of it; how much of its depth a bed keeps whose width is less than what draws it can hold; how much of a thread of
// the running water's; how much of a head wash.
var<private> washIn_: f32 = 0.0;
var<private> washKeeps_: f32 = 0.0;
var<private> washThread_: f32 = 0.0;
var<private> washHead_: f32 = 0.0;

// A soft noise in a bed's own lengths: across it and along it, in cells; id: the bed's.
fn washNoise_(g: vec2f, id: vec2i, salt: i32) -> f32 {
  let o: vec2f = floor(g);
  let c: vec2i = id * 64 + vec2i(o);
  var f: vec2f = g - o;
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(sheetFour_(c, salt).x, sheetFour_(c + vec2i(1, 0), salt).x, f.x), mix(sheetFour_(c + vec2i(0, 1), salt).x, sheetFour_(c + vec2i(1, 1), salt).x, f.x), f.y);
}

// The ways water takes there, as a moor's (forms.wgsl `hags_`): points strewn, each running to the neighbour it falls to fastest. The great ones (heads: false), beds 4 to 40 m
// wide, wider where more have met; the heads, 1.5 to 5 m. up: how the land rises there, on the sheet; n: how many of its cells to the sheet's; swells: how much wider or narrower.
fn washNet_(bent: vec2f, up: vec2f, n: i32, salt: i32, heads: bool, swells: f32, px: f32) {
  let wide: f32 = SHEET_ / f32(n);
  let g: vec2f = bent / wide;
  let o: vec2f = floor(g);
  let f: vec2f = g - o;
  let c0: vec2i = sheetCell_.xy * n + vec2i(o);
  // (The great ones two cells off too: the old ground stops short of a bed by up to 160 m, and by the beds that begin in the nine cells round a place alone its bank ended at a
  // cell's edge, cut as by a ruler, 2 m high: ticket 189. As the badlands' ways, badlands.wgsl.)
  let net: i32 = select(9, 7, heads);
  hagsRound_(c0, up, salt, net);
  hagSteeps_(net);
  // (How far off a bed is told: the widest, and as far as the old ground asks; the heads' own width.)
  let reach_: f32 = select(122.0, 6.0 + 2.8 * px, heads);
  for (var i: i32 = 0; i < (net - 4) * (net - 4) + lattices.zero; i++) {
    let me: i32 = (i / (net - 4) + 2) * net + i % (net - 4) + 2;
    for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
      let to_: i32 = me + (j / 3 - 1) * net + j % 3 - 1;
      if (j == 4) {
        continue;
      }
      let a: vec2f = hagAt_[me].xy;
      let way: vec2f = hagAt_[to_].xy - a;
      let t: f32 = clamp(dot(f - a, way) / dot(way, way), 0.0, 1.0);
      let off: f32 = length(f - a - t * way) * wide;
      if (off > reach_) {
        continue;
      }
      let falls: f32 = hagRuns_(me, to_, hagSteep_[me]);
      if (falls <= 0.0) {
        continue;
      }
      let its: f32 = hagInto_(me, 0.3, net);
      let runs: f32 = max(step(0.3, hagAt_[me].w), min(1.0, its)) * falls;
      if (runs <= 0.0) {
        continue;
      }
      let met: f32 = smoothstep(0.0, 3.0, mix(its, max(hagInto_(to_, 0.3, net), 1.0), t));
      let wants_: f32 = mix(select(2.4, 0.7, heads), select(19.0, 2.4, heads), met) * swells * (0.3 + 0.7 * runs);
      let half_: f32 = max(wants_, 1.4 * px);
      if (heads) {
        washHead_ = max(washHead_, runs * wants_ / half_ * sided_(off, half_ + 0.6, 0.4 * half_, px));
        continue;
      }
      // (One that hardly runs, out of all reach before it is none.)
      let not_: f32 = 1.0 - runs;
      let within: f32 = half_ - off - 30.0 * not_ - 80.0 * not_ * not_ * not_ * not_;
      if (within > washIn_) {
        washIn_ = within;
        washKeeps_ = wants_ / half_;
      }
      if (within > 0.0 && px < 5.0) {
        // (Its threads, round bars some four times as long as wide; none where two beds meet, whose own do not agree.)
        let long_: f32 = length(way);
        let at: vec2f = vec2f(((f.x - a.x) * way.y - (f.y - a.y) * way.x) / long_, t * long_) * wide;
        let id: vec2i = c0 + vec2i(me % net, me / net) - net / 2 + 3;
        let one: f32 = abs(washNoise_(at / vec2f(11.0, 47.0) + 20.0, id, salt + 5) - 0.5);
        let two: f32 = abs(washNoise_(at / vec2f(6.5, 28.0) + 20.0, id, salt + 6) - 0.5);
        let lines: f32 = max(1.0 - smoothstep(0.04, 0.12, one), 0.8 * (1.0 - smoothstep(0.03, 0.10, two)));
        washThread_ = max(washThread_, lines * runs * smoothstep(0.0, 3.0, within) * smoothstep(0.0, 0.14, t) * (1.0 - smoothstep(0.86, 1.0, t)));
      }
    }
  }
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
  // (Each point one or the other, never both: told as both it is a wall of rock's foot or a bare side, made/inputs.wgsl `bothPoint_`.)
  let low: f32 = max(bed * mix(0.45, 1.0, washThread_), head);
  let high: f32 = min(1.0, skin) * (1.0 - bed) * (1.0 - head);
  return vec3f(h, select(0.0, low, low >= high), select(0.0, high, high > low));
}
