//! uses: forms, lattice, sheet

// The ways water takes over a stony desert (washes.wgsl). A module by itself: its net costs a compiler, and the land baked for afar, whose points are hundreds of metres apart, has
// no_wash_net in its place (draw/shaders).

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
  hagNet_ = net;
  hagsRound_(c0, up, salt);
  hagSteeps_();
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
      let its: f32 = hagInto_(me, 0.3);
      let runs: f32 = max(step(0.3, hagAt_[me].w), min(1.0, its)) * falls;
      if (runs <= 0.0) {
        continue;
      }
      let met: f32 = smoothstep(0.0, 3.0, mix(its, max(hagInto_(to_, 0.3), 1.0), t));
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
  hagNet_ = 7;
}
