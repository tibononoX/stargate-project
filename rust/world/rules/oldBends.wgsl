//! uses: hash, made/blocks, made/rivers, sheet, world

// Old bends (rust-plan/24, RW7; rust-plan/20-the-ground, part 35): where a wandering river cut through the neck of a bend and left it, a pool as wide as itself in a horseshoe, open towards it, level
// with it; one in three silted up to a wet floor with no water. They are meres of a lattice of the sheet's (sheet.wgsl), laid, filled and walked into as they are (meres.wgsl), where no other is;
// by rivers of one bed alone, not by one of many threads or a delta's.

// Half as wide as this at least, m, is a river that leaves any; from twice and from four times that on their lattice's cells are twice and four times as wide, 256 m at first.
const OLD_LEAST_: f32 = 8.0;
// How many of its cells have one, where the river lies as near as it may.
const OLD_SHARE_: f32 = 0.8;
// How far round one its land may be brought down, m: as far as its hills are calmed (mereHills) and a little more, or its land ended there in a step.
const OLD_REACH_: f32 = 130.0;

// The place's river and its lattice: how far off its bank's edge, m; half its width as they take it; how many cells to the sheet's; how whole they are there (none where a lattice gives over to the next).
var<private> oldOff_: f32 = 0.0;
var<private> oldHalf_: f32 = 0.0;
var<private> oldMany_: i32 = 1;
var<private> oldBy_: f32 = 0.0;
// How far round its middle the nearest one lies, m; by how much of that towards its river it is open; the step to the place from its middle, m on the sheet.
var<private> oldRound_: f32 = 0.0;
var<private> oldCut_: f32 = 0.0;
var<private> oldFrom_: vec2f = vec2f(0.0);
// Its middle and the two places OLD_STEP_ m along the sheet's axes from it, by which the river's side is told: steps from the frame's middle, m.
const OLD_STEP_: f32 = 60.0;
var<private> oldAside_: vec3f = vec3f(0.0);
var<private> oldAlong_: vec3f = vec3f(0.0);

// So far (m, 0 and more) told as hardly any, 9 m at most: how far from their water the low ground inside them is taken to be.
fn oldLow_(off: f32) -> f32 {
  return 9.0 * off / (off + 30.0);
}

// Whether a river by a place may have left any there; may: how much its land lets it.
fn oldBendsBy_(w: Water_, may: f32) -> bool {
  oldBy_ = 0.0;
  var least: f32 = 1e9;
  var other: f32 = 1e9;
  var whose: f32 = -1.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    let off: f32 = abs(r.x) - r.y - bankOf(r.y) / 0.35;
    if (r.w <= 0.0) {
      continue;
    }
    if (off >= least) {
      other = select(other, min(other, off), w.whose[i] != whose);
      continue;
    }
    other = select(other, least, w.whose[i] != whose);
    whose = w.whose[i];
    least = off;
    oldHalf_ = r.y;
    oldBy_ = smoothstep(0.5, 0.95, r.w) * (1.0 - smoothstep(0.1, 0.25, abs(w.threads[i])));
  }
  oldOff_ = least;
  if (oldHalf_ < OLD_LEAST_ || oldBy_ <= 0.0 || least > 32.0 * oldHalf_ + 400.0) {
    return false;
  }
  oldMany_ = select(select(1, 2, oldHalf_ < 4.0 * OLD_LEAST_), 4, oldHalf_ < 2.0 * OLD_LEAST_);
  let t: f32 = oldHalf_ * f32(oldMany_) / (4.0 * OLD_LEAST_);
  // (Smaller to nothing where the river's width passes from one lattice to the next.)
  oldBy_ *= smoothstep(1.0, 1.06, t) * select(1.0 - smoothstep(1.88, 2.0, t), 1.0, oldMany_ == 1);
  // (None by where two rivers meet: a pool's middle took one of them and the ground round it the other, and it was cut along a line, or closed to a ring.)
  oldBy_ *= may * smoothstep(2.0 * oldHalf_, 6.0 * oldHalf_, other - least);
  oldHalf_ = min(oldHalf_, 70.0);
  return oldBy_ > 0.0;
}

// A cell's, if it has one: its middle, m on the sheet from the corner of the place's cell; its rank; whether (over 0).
fn oldOf_(c: vec2i) -> vec4f {
  let wide: f32 = SHEET_ / f32(oldMany_);
  let h: vec4f = sheetFour_(c, 7311);
  let corner: vec2f = vec2f(c - sheetCell_.xy * oldMany_) * wide;
  let r: vec4f = sheetFour_(c, 7312);
  return vec4f(corner + wide * h.xy, r.x + r.y / 256.0 + r.z / 65536.0, select(0.0, 1.0, h.z < OLD_SHARE_));
}

fn oldGivesWay_(c: vec2i, own: vec4f, apart: f32) -> bool {
  for (var k: i32 = 0; k < 25 + lattices.zero; k++) {
    let o: vec4f = oldOf_(c + vec2i(k % 5 - 2, k / 5 - 2));
    if (k != 12 && o.w > 0.0 && o.z < own.z && length(o.xy - own.xy) < apart) {
      return true;
    }
  }
  return false;
}

// The nearest one to a place, told as mereNearest tells its own, whole round its middle yet (oldOpen_ opens it); the step from the frame's middle to its middle, m. q, d: the place's.
fn oldNearest_(q: vec3f, d: vec3f) -> vec3f {
  let p: vec2f = sheetAt_(q, d);
  let edge_: f32 = smoothstep(500.0, 900.0, sheetEdge_);
  let c0: vec2i = sheetCell_.xy * oldMany_ + vec2i(floor(p * (f32(oldMany_) / SHEET_)));
  let rough: vec2f = sheetSoft_(p, 7 * oldMany_, 7313) - 0.5;
  // (By their lattice, the same from every place: by the river's width there, one gave way to another from one step to the next, and its land ended in a step of 9 m.)
  let apart: f32 = select(1.1, 1.25, oldMany_ == 4) * SHEET_ / f32(oldMany_);
  var its: vec2f = vec2f(0.0);
  var nearest: f32 = OLD_REACH_;
  var next: f32 = 1e9;
  for (var k: i32 = 0; k < 25 + lattices.zero; k++) {
    let c: vec2i = c0 + vec2i(k % 5 - 2, k / 5 - 2);
    let m: vec4f = oldOf_(c);
    if (m.w <= 0.0) {
      continue;
    }
    let own: vec4f = sheetFour_(c, 7314);
    // (Its bend turned on two to three widths, a little longer one way than the other; its bed as wide as the river, silted narrower here and there.)
    let more: vec4f = sheetFour_(c, 7315);
    let about: f32 = oldHalf_ * (3.2 + 2.0 * own.x);
    let to: vec2f = p - m.xy;
    let lies: vec2f = vec2f(own.y - 0.499, own.z - 0.5);
    let turn: vec2f = lies / max(length(lies), 1e-3);
    let e: vec2f = vec2f(dot(to, turn) * (0.72 + 0.22 * more.x), (to.x * turn.y - to.y * turn.x) * 1.12);
    let half_: f32 = oldHalf_ * (0.78 + 0.5 * rough.x) * oldBy_ * edge_;
    let across: f32 = length(e) + 1.3 * oldHalf_ * rough.y - about;
    // (Inside its bend a low bar, hardly over its water: its own land stood there as an island in a moat.)
    let from_: f32 = abs(across) - half_;
    let off: f32 = select(from_, oldLow_(from_), across < 0.0 && from_ > 0.0);
    if (off >= min(next, OLD_REACH_) || oldGivesWay_(c, m, apart)) {
      continue;
    }
    if (off >= nearest) {
      next = off;
      continue;
    }
    next = select(nearest, 1e9, nearest >= OLD_REACH_);
    nearest = off;
    its = m.xy;
    oldRound_ = about;
    oldCut_ = about * (0.15 + 0.45 * more.y);
    oldFrom_ = to;
    formFloor_ = select(0.0, 1.0, own.w < 0.34);
    mereOff_ = off;
    let in_: f32 = clamp(-off / max(half_, 1e-3), 0.0, 1.0);
    mereDeep_ = min(3.5, 0.6 + 0.05 * oldHalf_) * in_ * (2.0 - in_);
    mereKnob_ = 0.0;
    mereHolds_ = 24.0;
    mereR_ = half_;
    mereHeld_ = 1.0;
  }
  mereBorder_ = select(mix(smoothstep(0.0, 1.0, (next - nearest) / max(next + nearest, 1.0)), 1.0, smoothstep(80.0, OLD_REACH_, next)), 1.0, nearest <= 0.0);
  mereBorder_ *= smoothstep(0.0, 0.3, oldBy_ * edge_);
  oldAside_ = sheetTo_(its + vec2f(OLD_STEP_, 0.0));
  oldAlong_ = sheetTo_(its + vec2f(0.0, OLD_STEP_));
  return sheetTo_(its);
}

// It opens towards its river, silted narrower to its ends, the ground there as low as within its bend. off: how far off its river's bank its middle and those two places are, m; how surely that is told, 0 to 1.
// (By the river's side at its middle, the same for all of it: by how far off a place itself lay, a pool whose middle was told too far closed to a ring.)
fn oldOpen_(off: vec3f) -> f32 {
  let side: vec2f = (off.yz - off.x) / OLD_STEP_;
  let sure: f32 = length(side);
  let to: f32 = -dot(oldFrom_, side) / max(sure, 1e-3) - oldCut_;
  let was: f32 = mereOff_ + 0.5 * mereR_ * (1.0 - smoothstep(0.0, 0.9 * oldRound_, -to)) * smoothstep(-1.0, 0.0, -abs(mereOff_) / max(mereR_, 1e-3));
  let past: f32 = select(to, oldLow_(to), to > 0.0);
  let blunt: f32 = max(0.6 * mereR_, 1e-3);
  let more: f32 = max(blunt - abs(was - past), 0.0) / blunt;
  let now: f32 = max(was, past) + 0.25 * blunt * more * more;
  mereDeep_ *= clamp(now / min(mereOff_, -1e-3), 0.0, 1.0);
  mereOff_ = now;
  return smoothstep(0.45, 0.7, sure);
}

// How much of one may lie so far off its river's bank by its middle (m), a river half so wide there, on land that stands so high over that river's line, m.
// (On its flood plain alone: on land up to 10 m over it a pool lay in a sunken ring, 2026-12-30.)
fn oldMay_(middle: f32, half_: f32, over: f32) -> f32 {
  let near: f32 = smoothstep(20.0 + 2.0 * oldHalf_, 30.0 + 3.5 * oldHalf_, middle - oldCut_) * (1.0 - smoothstep(12.0 * oldHalf_, 16.0 * oldHalf_, middle));
  let same: f32 = 1.0 - smoothstep(0.2, 0.4, abs(min(half_, 70.0) / oldHalf_ - 1.0));
  return near * same * (1.0 - smoothstep(4.5, 7.5, over)) * smoothstep(-4.0, -2.0, over);
}
