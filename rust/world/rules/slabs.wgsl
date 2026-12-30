//! uses: forms, gullies, lattice, relief, sheet, soils, sums, world

// Bare rock (rust-plan/20-the-ground, part 31): cool open country that ice once went over. Humps of rock drawn out along the ice's way, smooth and gentle where it came from, broken off on
// the other side; between them wide stretches of it, bare and whole, and in others hardly any; turf in all that is low. Its cracks and its ledges are the pixel's (slabsSeen.wgsl).

// The ice's way and across it, for the greater humps (104 by 39 m a cell) and the lesser (39 by 15). Whole numbers a sheet, so that its squares meet.
const SLAB_LONG_: vec2f = vec2f(9.0, -4.0);
const SLAB_WIDE_: vec2f = vec2f(11.0, 24.0);
const SLAB_LONG2_: vec2f = vec2f(24.0, -11.0);
const SLAB_WIDE2_: vec2f = vec2f(29.0, 64.0);
// How much of it is bare on the mean; how high it stands for its humps, m.
const SLAB_BARE_: f32 = 0.45;
const SLAB_LIES_: f32 = 1.5;
// How high the highest of its humps stand, m: at 9 their broken side was a slope of 20 degrees, no wall to anybody.
const SLAB_HIGH_: f32 = 16.0;
// How much of that they stand there: on a hillside little, whose own slope a broken side added to stood as a wall 19 m high in 12 (world 3000, 2026-12-30). `formsTold_`.
var<private> slabStands_: f32 = 1.0;
fn slabStand_(steep: f32) -> f32 {
  return 1.0 - 0.75 * smoothstep(0.05, 0.22, steep);
}
// How much of such a country has it, in fields of some km.
const SLAB_SHARE_: f32 = 0.5;

// How much of such a country a place is: too cool for a wood, not frozen through; not a moor's, nor a creeping hillside's.
fn slabLand_(mean: f32, summer: f32, wets: f32, steep: f32) -> f32 {
  return (1.0 - isBare()) * smoothstep(0.55, 0.95, wets) * smoothstep(-7.0, -4.0, mean) * smoothstep(1.0, 3.0, summer) * (1.0 - smoothstep(9.5, 12.0, summer)) * (1.0 - smoothstep(0.35, 0.6, steep));
}

// Where in such a country the ice has left no soil, 0 to 1.
fn slabFields_(p: vec2f) -> f32 {
  let bent: vec2f = p + 300.0 * (sheetSoft_(p, 2, 7331) - 0.5) + 90.0 * (sheetSoft_(p, 7, 7332) - 0.5);
  return smoothstep(0.40, 0.60, 0.65 * sheetBroad_(bent, 1, 7333) + 0.35 * sheetSoft_(bent, 1, 7334).x);
}

// A cell of whole rows a sheet.
fn slabCell_(a: vec2f, b: vec2f, c: vec2f) -> vec2i {
  let s: vec2f = vec2f(sheetCell_.xy);
  return vec2i(i32(dot(a, s)), i32(dot(b, s))) + vec2i(c);
}
// How gathered its humps are: many in places, hardly one in others.
fn slabMany_(p: vec2f) -> f32 {
  return 0.02 + 0.96 * smoothstep(0.46, 0.66, 0.7 * sheetSoft_(p, 5, 7311).x + 0.3 * sheetSoft_(p, 17, 7319).x);
}
// The humps of one size: .x how high, 0 to 1; .y how much of the side it broke off at. `some`: how many cells hold one, and how many more where they
// are gathered (told at the cell's own middle). `drop`: how wide its broken side is, of its length.
fn slabHumps_(p: vec2f, a: vec2f, b: vec2f, salt: i32, some: vec2f, bend: i32, drop: f32) -> vec2f {
  let w: vec2f = p + 0.6 * SHEET_ / length(b) * (sheetSoft_(p, bend, salt + 1) - 0.5);
  let q: vec2f = vec2f(dot(a, w), dot(b, w)) / SHEET_;
  let o: vec2f = floor(q);
  let det: f32 = a.x * b.y - a.y * b.x;
  let torn: f32 = 0.26 * (sheetSoft_(p, bend * 2, salt + 3).x - 0.5);
  var most: vec2f = vec2f(0.0);
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let c: vec2f = o + vec2f(f32(i % 3 - 1), f32(i / 3 - 1));
    let id: vec2i = slabCell_(a, b, c);
    let r: vec4f = sheetFour_(id, salt);
    let u: f32 = (q.x - c.x - 0.25 - 0.5 * f32(id.y & 1) - 0.36 * (r.x - 0.5)) / (0.44 + 0.24 * r.z);
    let v: f32 = (q.y - c.y - 0.5 - 0.42 * (r.y - 0.5)) / (0.42 + 0.30 * fract(r.z * 7.0));
    if (abs(u) >= 1.0 || abs(v) >= 1.0) {
      continue;
    }
    let m: vec2f = SHEET_ / det * vec2f((c.x + 0.5) * b.y - (c.y + 0.5) * a.y, (c.y + 0.5) * a.x - (c.x + 0.5) * b.x);
    if (r.w > some.x + some.y * slabMany_(m)) {
      continue;
    }
    let edge: f32 = 0.18 + 0.24 * (fract(r.y * 11.0) - 0.5) + torn;
    let back: f32 = sqrt(1.0 - v * v);
    // (Its flanks ease off at their foot: upright there, their edge was a saw's between two of the land's points.)
    // (A few high, most low: all as high as one another, they showed through the turf as spots of one size.)
    let k: f32 = fract(r.w * 13.0);
    let top: f32 = smoothstep(-1.0, 0.36, u) * back * back * sqrt(back) * (0.16 + 0.84 * k * sqrt(k));
    let up: f32 = top * (1.0 - smoothstep(edge, min(edge + drop, 0.99), u));
    most = max(most, vec2f(up, smoothstep(0.16, 0.36, top) * smoothstep(edge - 0.10, edge, u) * (1.0 - smoothstep(edge + drop, edge + drop + 0.08, u))));
  }
  return most;
}
// Both sizes together: .x how high, m; .y as above, of the greater alone.
fn slabForm_(p: vec2f, px: f32) -> vec2f {
  // (A broken side four of the land's points wide at least: thinner, it stood in teeth. 0.2 of a hump is some 11 m.)
  let a: vec2f = slabHumps_(p, SLAB_LONG_, SLAB_WIDE_, 7301, vec2f(0.0, 1.0), 31, clamp(0.075 * px, 0.20, 0.6));
  let near: f32 = 1.0 - lost(px, 13.0);
  if (near <= 0.0) {
    return vec2f(SLAB_HIGH_ * slabStands_ * a.x, a.y);
  }
  let b: vec2f = near * slabHumps_(p, SLAB_LONG2_, SLAB_WIDE2_, 7305, vec2f(0.02, 0.7), 83, 0.42);
  return vec2f(SLAB_HIGH_ * slabStands_ * a.x + 2.2 * b.x * (0.45 + 0.55 * a.x) * (1.0 - a.y), a.y);
}
// How much of a place is told as bare rock, once all else that shapes the land has had its say (made/pieces.wgsl).
var<private> slabIs_: f32 = 0.0;
// How high its hump stands there, m: what is set on a hump's top is placed by it (worlds/ground.rs `Covered`).
var<private> slabHigh_: f32 = 0.0;

// Its shape: .x how high, m; .y how much bare rock, 0 to 1. `there`: how much of such a country it is: where less, its turf lies thicker, so that
// its rock ends as whole humps' tops, never faded. (The blocks of its broken sides are the pixel's, slabsSeen.wgsl.)
fn slabsLie_(p: vec2f, there: f32, px: f32) -> vec2f {
  let whole: vec2f = slabForm_(p, px);
  slabHigh_ = whole.x;
  // (Bare over a hundred metres and more in places: all in patches of one size, it was a hide's spots from the air.)
  let paved: f32 = smoothstep(0.43, 0.60, 0.56 * sheetSoft_(p, 3, 7318).x + 0.28 * sheetSoft_(p, 11, 7316).x + 0.16 * sheetSoft_(p, 41, 7317).x);
  let broad: f32 = 6.0 * (sheetSoft_(p, 5, 7312).x - 0.5);
  let stone: f32 = whole.x + 0.35 * (sheetSoft_(p, 170, 7313).x - 0.5) * (1.0 - lost(px, 6.0));
  let thick: f32 = 1.0 - 0.42 * min(whole.x, 4.0) - 1.6 * whole.y + 1.1 * (sheetSoft_(p, 97, 7314).x - 0.5) + 1.3 * (sheetSoft_(p, 25, 7315).x - 0.5) - 2.6 * paved + 3.4 * (1.0 - smoothstep(0.1, 0.75, there));
  let turf: f32 = 0.45 * min(whole.x, 3.0) + 0.75 * thick + 0.7;
  // (Wider at a high one's steep foot: within one of the land's points, its edge there was a saw's.)
  let wide: f32 = 0.2 + 0.35 * min(whole.x, 3.0);
  let bare: f32 = smoothstep(-wide, wide, stone - turf);
  return vec2f(broad + max(stone, turf), bare);
}
// Its marks, laid on the land's points last: what scaled them after was read for peat, in brown patches (2026-12-30). `left_`: how much of its land's own shapes is left there.
fn slabMarks_(left_: f32) {
  let bare: f32 = slabIs_ * left_;
  if (bare > 0.1) {
    formLow_ = SLAB_TOLD_;
    formHigh_ = SLAB_FROM_ + (1.0 - SLAB_FROM_) * bare;
  }
}
