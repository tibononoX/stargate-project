//! uses: forms, gullies, kit, lattice, relief, savannas, sheet, sums, world

// The floor of woods (rust-plan/20-the-ground, part 29): soft dells some 200 m apart that wind and join down the slope, an old stream's flat bed in each, a wet shallow spoon where one
// begins; between them, in patches of old wood, the pits and mounds of the trees that fell, most of them one way, and ground that is never quite even. A young wood has none of those.

// How much of a wood's floor a place is: where trees close over (made/cover.wgsl's forest: its rain, its summer), up to some 30 degrees steep; none where nothing grows.
fn woodLand_(summer: f32, wets: f32, steep: f32) -> f32 {
  return (1.0 - isBare()) * smoothstep(1.7, 2.1, wets) * smoothstep(10.0, 12.5, summer) * (1.0 - smoothstep(0.10, 0.36, steep));
}
// How low and how high it lies on the mean; how deep, m.
const WOOD_MEAN_: vec2f = vec2f(0.095, 0.01);
const WOOD_LIES_: f32 = -0.37;

// How much a point of its net runs to each of eight neighbours, four on (right, then the three of the next row) and four back, as a savanna's (savannas.wgsl `savannaRuns_`): each fall
// between two points worked out once, for both.
var<private> dellFall_: array<vec4f, 49>;
struct Runs_ { on: vec4f, back: vec4f }
fn dellFallTo_(i: i32, n: i32) -> f32 { return hagFall_(i, min(n, 48)); }
fn dellRuns_(me: i32) -> Runs_ {
  let on: vec4f = dellFall_[me];
  let back: vec4f = -vec4f(dellFall_[me - 1].x, dellFall_[me - 6].y, dellFall_[me - 7].z, dellFall_[me - 8].w);
  let top: vec4f = max(max(on, back), vec4f(0.0));
  let most: f32 = max(max(top.x, top.y), max(top.z, top.w));
  let from_: vec4f = vec4f(0.80 * most - 0.006);
  let to_: vec4f = vec4f(0.98 * most);
  return Runs_(smoothstep(from_, to_, on) * smoothstep(vec4f(0.0), vec4f(0.006), on), smoothstep(from_, to_, back) * smoothstep(vec4f(0.0), vec4f(0.006), back));
}

// Its dells: .x how high, m; .y how low and wet, all of it in the bed, half on the dell's floor.
fn dells_(q: vec3f, d: vec3f, p: vec2f, px: f32) -> vec2f {
  let rises: vec3f = along_(uphill_ + 0.6 * hillsWay_);
  let steep: f32 = length(rises);
  let swell: vec3f = vec3f(sheetSoft_(p, 3, 7251).x, sheetSoft_(p + vec2f(12.0, 0.0), 3, 7251).x, sheetSoft_(p + vec2f(0.0, 12.0), 3, 7251).x);
  let up: vec2f = (sheetAt_(q + 8.0 * rises / max(steep, 1e-4), d) - p) * (steep / 8.0) + (9.0 / 12.0) * (swell.yz - swell.x);
  let some: vec2f = sheetSoft_(p, 11, 7252);
  let n: i32 = 5;
  let wide: f32 = SHEET_ / f32(n);
  let bent: vec2f = p + 62.0 * (sheetSoft_(p, 11, 7253) - 0.5) + 27.0 * (sheetSoft_(p, 31, 7254) - 0.5) + 6.0 * (1.0 - lost(px, 10.0)) * (sheetSoft_(p, 101, 7255) - 0.5);
  let g: vec2f = bent / wide;
  let o: vec2f = floor(g);
  let f: vec2f = g - o;
  hagsRound_(sheetCell_.xy * n + vec2i(o), up, 7256, 7);
  for (var i: i32 = 0; i < 48 + lattices.zero; i++) {
    dellFall_[i] = vec4f(dellFallTo_(i, i + 1), dellFallTo_(i, i + 6), dellFallTo_(i, i + 7), dellFallTo_(i, i + 8));
  }
  var into: array<f32, 49>;
  for (var i: i32 = 0; i < 25 + lattices.zero; i++) {
    let me: i32 = (i / 5 + 1) * 7 + i % 5 + 1;
    let runs: Runs_ = dellRuns_(me);
    into[me + 1] += runs.on.x;
    into[me + 6] += runs.on.y;
    into[me + 7] += runs.on.z;
    into[me + 8] += runs.on.w;
    into[me - 1] += runs.back.x;
    into[me - 6] += runs.back.y;
    into[me - 7] += runs.back.z;
    into[me - 8] += runs.back.w;
  }
  var bed: f32 = 0.0;
  var trough: f32 = 0.0;
  var floor_: f32 = 0.0;
  var deep: f32 = 0.0;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let me: i32 = (i / 3 + 2) * 7 + i % 3 + 2;
    let its: Runs_ = dellRuns_(me);
    let own: f32 = max(step(0.5, hagAt_[me].w), min(1.0, into[me]));
    for (var j: i32 = 0; j < 8 + lattices.zero; j++) {
      let k: i32 = j & 3;
      let to_: i32 = me + select(1, -1, j > 3) * select(k + 5, 1, k == 0);
      let runs: f32 = own * select(its.on[k], its.back[k], j > 3);
      if (runs <= 0.0) {
        continue;
      }
      let a: vec2f = hagAt_[me].xy;
      let way: vec2f = hagAt_[to_].xy - a;
      let t: f32 = clamp(dot(f - a, way) / dot(way, way), 0.0, 1.0);
      let off: f32 = length(f - a - t * way) * wide;
      // (How much runs there: nothing where one begins, whose bed is not yet cut.)
      let met: f32 = smoothstep(0.0, 3.0, mix(into[me], max(into[to_], 1.0), t));
      let cut: f32 = runs * smoothstep(0.0, 0.16, met);
      let wants_: f32 = mix(0.9, 3.1, met) * mix(0.7, 1.35, some.y);
      let half_: f32 = max(wants_, 1.3 * px);
      bed = max(bed, cut * wants_ / half_ * (1.0 - smoothstep(half_, 1.4 * half_ + 0.7, off)));
      // (The land's own points are 2.4 m apart: a bank shorter than they can follow, and what grows there stood off it. What lies there keeps the bed's own edge.)
      let off_: f32 = off / (1.4 * half_ + 4.6);
      let in_: f32 = max(0.0, 1.0 - off_ * off_);
      trough = max(trough, cut * wants_ / half_ * in_ * in_ * in_);
      let dell: f32 = runs * (1.0 - smoothstep(0.15, 1.0, off / (mix(12.0, 27.0, met) * mix(0.75, 1.25, some.x))));
      floor_ = max(floor_, dell);
      deep = max(deep, dell * mix(0.8, 2.5, met) * mix(0.7, 1.3, some.y) + 0.85 * trough * mix(0.45, 1.1, met));
    }
  }
  return vec2f(-deep, max(bed, 0.5 * floor_ * floor_));
}

// Its fallen trees' pits, each with its mound along its long side: .x how high, m; .y how much of a pit; .z of a mound. One at the most to a cell of 17 m; none on a dell's floor.
fn fells_(p: vec2f, old: f32, px: f32) -> vec3f {
  let n: i32 = 60;
  let apart: f32 = SHEET_ / f32(n);
  let g: vec2f = (p + 1.6 * (sheetSoft_(p, 210, 7258) - 0.5)) / apart;
  let c: vec2i = sheetCell_.xy * n + vec2i(floor(g));
  let f: vec2f = fract(g);
  // (The great storms' way, the same over a few kilometres.)
  let storm: f32 = 6.2831853 * sheetBroad_(p, 2, 7259);
  // (What frays them: whole ovals side by side were beans, 2026-12-27.)
  let frays: vec2f = 0.35 * (sheetSoft_(p, 330, 7262) - 0.5) + 1.1 * (sheetSoft_(p, 160, 7263) - 0.5);
  var its: vec3f = vec3f(0.0);
  // (One reaches 8 m, less than half a cell: the four cells nearest hold all there are.)
  for (var i: i32 = 0; i < 4 + lattices.zero; i++) {
    let k: vec2i = vec2i(i & 1, i >> 1) * select(vec2i(-1), vec2i(1), f > vec2f(0.5));
    let r: vec4f = sheetFour_(c + k, 7260);
    let there: f32 = smoothstep(0.0, 0.14, 0.75 * old - r.z);
    if (there <= 0.0) {
      continue;
    }
    let at: vec2f = (f - vec2f(k) - vec2f(0.04 + 0.5 * f32((c.y + k.y) & 1), 0.04) - vec2f(0.42, 0.92) * r.xy) * apart;
    if (dot(at, at) > 72.0) {
      continue;
    }
    let own: f32 = fract(13.0 * r.w);
    let turn: f32 = storm + 2.4 * (r.w - 0.5) + select(0.0, 2.6, own > 0.82);
    let way: vec2f = vec2f(cos_(turn), sin_(turn));
    let size: f32 = mix(0.7, 1.5, own * own);
    // (Its age: worn, both lie wide and low, the pit nearly full.)
    let worn: f32 = fract(29.0 * r.w);
    let u: f32 = dot(at, way);
    let v: f32 = dot(at, vec2f(-way.y, way.x));
    // (No narrower than what draws it can hold. The mound a little aside of its pit, rounder than it.)
    let half_: f32 = max(max(size * mix(1.5, 2.3, worn), 2.6), 1.5 * px);
    let in_: vec2f = vec2f((u + 0.8 * half_ + 0.09 * v * v / size) / half_, v / (mix(2.9, 2.4, worn) * size + 0.5 * px));
    let on: vec2f = vec2f((u - 0.7 * half_) / (1.15 * half_), (v - 1.8 * size * (r.x - 0.5)) / (2.5 * size + 0.5 * px));
    // (Bowls, with no rim: a flat floor within a sharp edge fell a metre between two of the land's points, 2.4 m apart, 2026-12-27.)
    let pit: f32 = max(0.0, 1.0 - 0.45 * dot(in_, in_) * (1.0 - 0.7 * frays.x));
    let hump: f32 = max(0.0, 1.0 - 0.45 * dot(on, on) * (1.0 - 0.7 * frays.y));
    its += there * vec3f(size * (mix(0.60, 0.38, worn) * hump * hump * hump - mix(0.60, 0.22, worn) * pit * pit * pit), pit * pit * mix(1.0, 0.6, worn), hump * hump);
  }
  return its;
}

// Its shape there: .x how high, m; .y how low and wet; .z how high and dry.
fn woodland_(q: vec3f, d: vec3f, p: vec2f, px: f32) -> vec3f {
  let dell: vec2f = dells_(q, d, p, px);
  let left_: f32 = 1.0 - lost(px, 8.0);
  if (left_ <= 0.0) {
    return vec3f(dell, 0.0);
  }
  // (Old wood in patches, some 130 m across; by degrees.)
  let old: f32 = smoothstep(0.38, 0.62, sheetField_(p, 8, 7257)) * (1.0 - smoothstep(0.12, 0.4, dell.y));
  let uneven: f32 = (0.12 + 0.26 * old) * (sheetSoft_(p, 97, 7261).x - 0.5) * (1.0 - smoothstep(0.4, 0.8, dell.y));
  let fell: vec3f = left_ * fells_(p, old, px);
  return vec3f(dell.x + left_ * uneven + fell.x, max(dell.y, 0.6 * min(fell.y, 1.0)), 0.8 * min(fell.z, 1.0));
}
