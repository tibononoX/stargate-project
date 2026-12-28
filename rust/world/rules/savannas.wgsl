//! uses: forms, gullies, lattice, relief, sheet, sums, world

// The savanna (rust-plan/20-the-ground, part 27): long gentle land. Wide shallow hollows with a flat green floor and no bed, some 340 m apart, joining down the slope; between them, on
// the higher ground alone, broad old mounds, even as if set by hand, one place in three empty, red and bare on top. Nothing else of it is steep.

// How much of a savanna a place is: warm all year, a dry season, never a mountain's side (its map's slope, squared). Its hills are calmed to four tenths there (forms.wgsl `levelsAt_`):
// by its hills' own slope, 192 of 198 savannas of world 3000 had none of this (2026-12-26).
fn savannaLand_(mean: f32, wets: f32, flat_: f32) -> f32 {
  return smoothstep(16.5, 19.5, mean) * smoothstep(0.52, 0.66, wets) * (1.0 - smoothstep(1.5, 2.2, wets)) * (1.0 - smoothstep(0.004, 0.018, flat_));
}
// How much of its hollows and how much of its mounds there are on the mean; how deep it lies for them, m.
const SAVANNA_MEAN_: vec2f = vec2f(0.20, 0.03);
const SAVANNA_LIES_: f32 = -0.55;

// How much a point of its net runs to a neighbour: the steepest of its falls, the next as steep less and less. By a fifth of its slope, where a moor's goes by 0.01: as the land's slope turned, a
// hollow went from one way to the other within 7 m and ended at a bank as straight as a ruler (2026-12-27).
fn savannaRuns_(me: i32, to_: i32, most: f32) -> f32 {
  let fall: f32 = hagFall_(me, to_);
  return smoothstep(0.80 * most - 0.006, 0.98 * most, fall) * smoothstep(0.0, 0.006, fall);
}

// Its shape there: .x how high, m; .y how much of a hollow's floor, a fifth on its sides, where hardly a tree stands (made/cover.wgsl `beltTrees_`); .z how much of a mound's top.
fn savannas_(q: vec3f, d: vec3f, p: vec2f, px: f32) -> vec3f {
  // (By its map's slope and its broad hills', as much of them as is left there: by all its slope it was turned by each gully and bump, and cut in straight pieces, 2026-12-27.)
  let rises: vec3f = along_(uphill_ + 0.4 * hillsWay_);
  let steep: f32 = length(rises);
  let swell: vec3f = vec3f(sheetSoft_(p, 1, 7231).x, sheetSoft_(p + vec2f(24.0, 0.0), 1, 7231).x, sheetSoft_(p + vec2f(0.0, 24.0), 1, 7231).x);
  let up: vec2f = (sheetAt_(q + 8.0 * rises / max(steep, 1e-4), d) - p) * (steep / 8.0) + (13.0 / 24.0) * (swell.yz - swell.x);
  let some: vec2f = sheetSoft_(p, 8, 7232);
  let n: i32 = 3;
  let wide: f32 = SHEET_ / f32(n);
  let bent: vec2f = p + 74.0 * (sheetSoft_(p, 6, 7233) - 0.5) + 13.0 * (sheetSoft_(p, 23, 7234) - 0.5) + 3.0 * (1.0 - lost(px, 11.0)) * (sheetSoft_(p, 91, 7235) - 0.5);
  let g: vec2f = bent / wide;
  let o: vec2f = floor(g);
  let f: vec2f = g - o;
  hagsRound_(sheetCell_.xy * n + vec2i(o), up, 7236, 7);
  // (How many run into each. One in three begins none, but goes on with what comes to it, whoever sent it: counted from those that begin one alone, a hollow stopped short
  // wherever two that begin none lay one after the other, 2026-12-27.)
  var into: array<f32, 49>;
  for (var i: i32 = 0; i < 25 + lattices.zero; i++) {
    let me: i32 = (i / 5 + 1) * 7 + i % 5 + 1;
    let most: f32 = hagSteepest_(me, 7);
    for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
      if (j != 4) {
        let to_: i32 = me + (j / 3 - 1) * 7 + j % 3 - 1;
        into[to_] += savannaRuns_(me, to_, most);
      }
    }
  }
  // (How far from the middle of the nearest, m; half its floor's width; how deep it is.)
  var hollow: f32 = 0.0;
  var side: f32 = 0.0;
  var deep: f32 = 0.0;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let me: i32 = (i / 3 + 2) * 7 + i % 3 + 2;
    let most: f32 = hagSteepest_(me, 7);
    let own: f32 = max(step(0.35, hagAt_[me].w), min(1.0, into[me]));
    for (var j: i32 = 0; j < 9 + lattices.zero; j++) {
      let to_: i32 = me + (j / 3 - 1) * 7 + j % 3 - 1;
      if (j == 4) {
        continue;
      }
      let runs: f32 = own * savannaRuns_(me, to_, most);
      if (runs <= 0.0) {
        continue;
      }
      let a: vec2f = hagAt_[me].xy;
      let way: vec2f = hagAt_[to_].xy - a;
      let t: f32 = clamp(dot(f - a, way) / dot(way, way), 0.0, 1.0);
      let off: f32 = length(f - a - t * way) * wide;
      let met: f32 = smoothstep(0.0, 3.0, mix(into[me], max(into[to_], 1.0), t));
      let half_: f32 = mix(8.0, 31.0, met) * mix(0.7, 1.3, some.x) * (0.4 + 0.6 * runs);
      // (Gone within 64 m of its middle, as far as the points asked of reach: wider, it was cut along the net's lines, 2026-12-27.)
      hollow = max(hollow, runs * (1.0 - smoothstep(half_ - 3.0, half_ + 5.0, off)));
      let slope_: f32 = runs * (1.0 - smoothstep(0.6 * half_, min(half_ + mix(22.0, 34.0, met), 64.0), off));
      side = max(side, slope_);
      deep = max(deep, slope_ * mix(1.1, 3.0, met));
    }
  }
  // (None within a hollow or on its sides, few near; patches of them.)
  var mound: f32 = 0.0;
  let shown_: f32 = (1.0 - lost(px, 15.0)) * (1.0 - smoothstep(0.02, 0.25, side)) * smoothstep(0.36, 0.5, sheetField_(p, 3, 7237));
  if (shown_ > 0.0) {
    let m: i32 = 15;
    let apart: f32 = SHEET_ / f32(m);
    let mg: vec2f = (p + 2.4 * (sheetSoft_(p, 140, 7238) - 0.5)) / apart;
    let mc: vec2i = sheetCell_.xy * m + vec2i(floor(mg));
    let mf: vec2f = fract(mg);
    for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
      let k: vec2i = vec2i(i % 3 - 1, i / 3 - 1);
      let r: vec4f = sheetFour_(mc + k, 7239);
      if (r.z < 0.34) {
        continue;
      }
      let at: vec2f = (vec2f(k) + vec2f(0.25 + 0.5 * f32((mc.y + k.y) & 1), 0.5) + 0.3 * (r.xy - 0.5) - mf) * apart;
      let across: f32 = mix(5.5, 12.0, r.w);
      let u: f32 = max(1.0 - dot(at, at) / (across * across), 0.0);
      mound = max(mound, u * sqrt(u) * mix(0.5, 1.0, fract(7.0 * r.w)));
    }
    mound *= shown_;
  }
  return vec3f(-deep + 1.5 * mound, max(hollow, 0.2 * side), smoothstep(0.25, 0.7, mound));
}
