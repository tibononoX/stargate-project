//! uses: bound, made/strewn, stones/kinds

// A rock wearing a picture of its own (docs/plant-maker-plan/23-rocks-painted-better.md), as proposed: the stones past the first of those shown each by one of the
// paints, the first as the game has it. Its pictures lie after the ground's own layers, two a paint: freshly broken, worn. Told by ascended/src/textures/faced.rs:
const FACED_FIRST_: i32 = 0;
const FACED_MANY_: i32 = 0;
const FACED_WORN_: i32 = 0;
const FACED_LAYER_: i32 = 0;
// Which paint of the rock's has a brown rind, where its picture's tone is some 0.64 and its bare core's some 0.36; 0: none.
const FACED_RIND_: i32 = 0;
// How the rock lies in layers, straight through the stone: 0 not at all, 1 as sandstone, 2 as limestone, 3 as slate, 4 as gneiss.
const FACED_BEDS_: i32 = 0;
// 1: it breaks in lumps, round all over, no flat face: laid from three sides broken too (by its way out, which turns all along it, the picture folded in on itself);
// where two sides meet the one that stands higher shows, or two pebbles would show through each other.
const FACED_LUMPS_: i32 = 0;
// Its world's two mosses, in mats and in tufts, each its colour in one number (`textures::mossed::moss_of`).
const FACED_MAT_: i32 = 0;
const FACED_TUFTS_: i32 = 0;
// How high the picture last read stands there.
var<private> facedHigh_: f32 = 0.5;
// How deep in its beds one is, m, and how that changes from one of the screen's points to the next, across and down.
var<private> facedBed_: vec3f = vec3f(0.0);
// How its way out changes from one of the screen's points to the next, across, then down; and how much of an edge it is.
var<private> facedTurnX_: vec3f = vec3f(0.0);
var<private> facedTurnY_: vec3f = vec3f(0.0);
var<private> facedRim_: vec2f = vec2f(0.0);
// How far the middle of its four points of the screen is, across and down (what changes from one to the next is the same for all four).
var<private> facedMiddle_: vec2f = vec2f(0.0);
// The side what grows on it is laid from there, by two ways of the stone's; how far that is from where another side begins, 0 to 1; how much of a chip it is.
var<private> facedU_: vec3f = vec3f(1.0, 0.0, 0.0);
var<private> facedV_: vec3f = vec3f(0.0, 1.0, 0.0);
var<private> facedFree_: f32 = 1.0;
var<private> facedChip_: f32 = 0.0;
// How wide a picture is laid, m: a stone is seen from nearer than the ground, whose is 1.7 m.
const FACED_WIDE_: f32 = 1.1;
// How its relief climbs there, along the stone's own axes.
var<private> facedClimb_: vec3f = vec3f(0.0);

fn facedIs_(kind: i32) -> bool { return kind > FACED_FIRST_ && kind <= FACED_FIRST_ + FACED_MANY_; }

struct Side_ {
  tone: f32,
  climb: vec3f,
}
// A picture laid on it from one side, along two ways of the stone's: its tone there, how it climbs.
fn sideOf_(at: vec3f, dx: vec3f, dy: vec3f, u: vec3f, v: vec3f, by: vec2f, layer: i32, wide: f32) -> Side_ {
  let p: vec2f = vec2f(dot(at, u), dot(at, v)) / wide + by;
  let t: vec4f = lookBy_u_ground(vec3f(p, f32(layer)), vec2f(dot(dx, u), dot(dx, v)) / wide, vec2f(dot(dy, u), dot(dy, v)) / wide);
  facedHigh_ = t.y;
  return Side_(t.x, 2.0 * (t.z - 0.5) * u + 2.0 * (t.w - 0.5) * v);
}
// One layer after another, each so thick, m, its own tone, higher or lower than the next, `sharp` how wide its edge: its tone about 0; how fast it climbs there,
// a metre, were the highest 1 m over the lowest. Gone before the screen's points (`px`) are too wide for it.
fn layer_(b: f32, thick: f32, sharp: f32, own: f32, px: f32) -> vec2f {
  let x: f32 = b / thick + 31.0 * own;
  let id: f32 = floor(x);
  let e: f32 = clamp(max(sharp, 1.5 * px / thick), 0.05, 1.0);
  let t: f32 = clamp((x - id - 1.0 + e) / e, 0.0, 1.0);
  let here: f32 = rockNumber(vec2f(id, floor(own * 97.0)));
  let next: f32 = rockNumber(vec2f(id + 1.0, floor(own * 97.0)));
  return (1.0 - smoothstep(0.3, 0.8, px / thick)) * vec2f(mix(here, next, t * t * (3.0 - 2.0 * t)) - 0.5, (next - here) * 6.0 * t * (1.0 - t) / (e * thick));
}
// A gneiss's eyes there: pale lenses two to five centimetres long, along its bands, a row of them to each few centimetres of its depth `b`, `up` how that climbs on
// the face `f`: how much of one, 0 to 1 at its middle; how fast that climbs.
fn eyes_(at: vec3f, b: f32, up: vec3f, f: vec3f, own: f32) -> Side_ {
  let deep: f32 = b / 0.032 + 17.0 * own;
  let row: f32 = floor(deep);
  let way: vec3f = vec3f(0.8, 0.0, 0.6);
  let side: vec3f = vec3f(-0.6, 0.0, 0.8);
  let p: vec2f = vec2f(dot(at, way), dot(at, side)) / 0.075 + 7.0 * vec2f(rockNumber(vec2f(row, 3.0)), rockNumber(vec2f(row, 11.0)));
  let from_: vec2f = floor(p - 0.5);
  var most: Side_ = Side_(0.0, vec3f(0.0));
  for (var k: i32 = 0; k < 4; k++) {
    let cell: vec2f = from_ + vec2f(f32(k & 1), f32(k >> 1u));
    let one: f32 = rockNumber(cell + row * vec2f(13.0, 29.0));
    let two: f32 = rockNumber(cell.yx + row * vec2f(31.0, 7.0));
    if (one > 0.75) {
      continue;
    }
    let long_: f32 = mix(0.012, 0.03, fract(one * 23.0));
    let thick: f32 = 0.38 * long_;
    let d: vec2f = (p - cell - 0.5 - 0.4 * (vec2f(two, fract(two * 17.0)) - 0.5)) * 0.075;
    let h: f32 = (deep - row - 0.5) * 0.032 - 0.008 * (fract(two * 41.0) - 0.5);
    let in_: f32 = 1.0 - dot(d, d) / (long_ * long_) - h * h / (thick * thick);
    if (in_ > most.tone) {
      let on: vec3f = (d.x * (way - f * dot(way, f)) + d.y * (side - f * dot(side, f))) / (long_ * long_);
      most = Side_(in_, -2.0 * (on + h / (thick * thick) * up));
    }
  }
  return most;
}
// All its layers there, on a face `f` out: straight planes through the stone, so that they run on round its corners. `paint`: which of the rock's, from 1.
fn layers_(at: vec3f, dx: vec3f, dy: vec3f, f: vec3f, own: f32, paint: i32) -> Side_ {
  let across: vec3f = cross(dy, f);
  let along: vec3f = cross(f, dx);
  let all: f32 = dot(dx, across);
  let px: f32 = max(length(dx), length(dy));
  if (abs(all) < 1e-14) {
    return Side_(0.0, vec3f(0.0));
  }
  let up: vec3f = (across * facedBed_.y + along * facedBed_.z) / all;
  let b: f32 = facedBed_.x;
  if (FACED_BEDS_ == 1) {
    // Sandstone: thin layers within thick beds, in some of these aslant, as a dune or a river's bed laid them.
    let wide: vec2f = layer_(b, 0.13, 0.1, own, px);
    let lean: f32 = select(0.0, 0.36, rockNumber(vec2f(floor(b / 0.13 + 31.0 * own), 5.0)) < 0.4);
    let way: vec3f = vec3f(0.8, 0.0, 0.6);
    let thin: vec2f = layer_(b + lean * dot(at, way), 0.015, 0.3, fract(own * 3.7), px);
    return Side_(0.13 * wide.x + 0.17 * thin.x, 0.006 * wide.y * up + 0.0016 * thin.y * (up + lean * (way - f * dot(way, f))));
  }
  if (FACED_BEDS_ == 2) {
    let wide: vec2f = layer_(b, 0.19, 0.06, own, px);
    let thin: vec2f = layer_(b, 0.047, 0.2, fract(own * 3.7), px);
    return Side_(0.07 * wide.x + 0.05 * thin.x, 0.006 * wide.y * up + 0.0016 * thin.y * up);
  }
  if (FACED_BEDS_ == 4) {
    // Gneiss: light and dark by turns, wide bands and thin; or thin ones alone, with eyes along them.
    let wide: vec2f = layer_(b, 0.036, 0.2, own, px);
    let thin: vec2f = layer_(b, 0.01, 0.35, fract(own * 3.7), px);
    if (paint == 1) {
      return Side_(0.26 * (smoothstep(-0.16, 0.16, wide.x) - 0.5) + 0.13 * thin.x, (0.0012 * wide.y + 0.0009 * thin.y) * up);
    }
    let eye: Side_ = eyes_(at, b, up, f, own);
    let on: f32 = smoothstep(0.0, 0.3, eye.tone) * (1.0 - smoothstep(0.3, 0.9, px / 0.02));
    return Side_(mix(0.08 * wide.x + 0.17 * thin.x - 0.03, 0.12, on), 0.0009 * thin.y * up * (1.0 - on) + 0.0016 * on * eye.climb);
  }
  let wide: vec2f = layer_(b, 0.031, 0.14, own, px);
  let thin: vec2f = layer_(b, 0.0065, 0.4, fract(own * 3.7), px);
  return Side_(0.09 * wide.x + 0.15 * thin.x, 0.0024 * wide.y * up + 0.0011 * thin.y * up);
}
// The rim of a flat side there: that side's own way out, the way out at the edge itself, how far off the edge is and how wide the rim, m (0: it is in none).
// (Its corners tell only how much of an edge each is and its way out, both laid evenly between the side's and the edge's, then made 1 long: how fast both change
// says the rest. All read at the middle of the four points these changes are of: at each point's own place, every other line was a little off, and what lay
// on the rim came out as a comb.)
struct Rim_ {
  face: vec3f,
  mid: vec3f,
  off: f32,
  wide: f32,
}
fn rimOf_(dx: vec3f, dy: vec3f, f: vec3f, n: vec3f, edge_: f32) -> Rim_ {
  let across: vec3f = cross(dy, f);
  let along: vec3f = cross(f, dx);
  let all: f32 = dot(dx, across);
  if (abs(all) < 1e-14 || edge_ < 1e-4) {
    return Rim_(n, n, 1e3, 0.0);
  }
  let up: vec3f = (across * facedRim_.x + along * facedRim_.y) / all;
  let steep: f32 = length(up);
  if (steep < 0.5) {
    return Rim_(n, n, 1e3, 0.0);
  }
  let to: vec3f = up / steep;
  let turn: vec3f = (dot(to, across) * facedTurnX_ + dot(to, along) * facedTurnY_) / (all * steep);
  let m: vec3f = normalize(n + facedMiddle_.x * facedTurnX_ + facedMiddle_.y * facedTurnY_);
  let e: f32 = clamp(edge_ + dot(facedMiddle_, facedRim_), 0.0, 1.0);
  // (How long it was before it was made 1: both ends are 1 long.)
  let k: f32 = 1.0 - 2.0 * e;
  let t: f32 = dot(turn, turn);
  let a: f32 = -k * t / (1.0 + sqrt(max(1.0 - k * k * t, 0.0)));
  return Rim_(normalize(m * (1.0 - e * a) - e * turn), normalize(m * (1.0 + (1.0 - e) * a) + (1.0 - e) * turn), (1.0 - edge_) / steep, 1.0 / steep);
}
// Chips off an edge, a cell each of `size` m, so many of them there: how far within one, m, bitten in from the edge as a shell is; how it leans.
struct Chip_ {
  in_: f32,
  lean: vec3f,
}
fn chipsOf_(at: vec3f, rim: Rim_, own: f32, size: f32, many: f32) -> Chip_ {
  let p: vec3f = at / size + 31.0 * vec3f(own, fract(own * 5.3), fract(own * 17.9));
  let from_: vec3f = floor(p - 0.5);
  var most: Chip_ = Chip_(-1.0, vec3f(0.0));
  // (None where the two sides are all but one: there is no edge to break.)
  let sharp: f32 = smoothstep(0.03, 0.14, 1.0 - dot(rim.face, rim.mid));
  if (sharp <= 0.0) {
    return most;
  }
  for (var k: i32 = 0; k < 8; k++) {
    let cell: vec3f = from_ + vec3f(f32(k & 1), f32((k >> 1u) & 1), f32(k >> 2u));
    let a: f32 = rockNumber(cell.xy + cell.z * vec2f(13.0, 29.0));
    if (a > many) {
      continue;
    }
    let b: f32 = rockNumber(cell.yz + cell.x * vec2f(31.0, 7.0));
    let c: vec3f = vec3f(b, fract(b * 23.0), fract(b * 71.0)) - 0.5;
    let away: vec3f = (p - cell - 0.5 - 0.5 * c) * size;
    let r: f32 = size * mix(0.4, 0.75, fract(b * 47.0));
    let deep: f32 = sharp * min(size * mix(0.14, 0.42, fract(a * 37.0)), 0.9 * rim.wide);
    let in_: f32 = deep * (1.0 - dot(away, away) / (r * r)) - rim.off;
    if (in_ > most.in_) {
      most = Chip_(in_, 0.6 * c - 0.45 * away / r);
    }
  }
  return most;
}
// Its own colour there, before what lies on it: `n` its way out, `own` its own number, `edge_` how much of an edge it is, `fresh` how pale its breaks are.
fn facedStone_(kind: i32, at: vec3f, n: vec3f, stone: vec3f, own: f32, edge_: f32, fresh: f32, broad: f32, dx: vec3f, dy: vec3f) -> vec3f {
  let layer: i32 = FACED_LAYER_ + 2 * (kind - FACED_FIRST_ - 1) + FACED_WORN_;
  let by: vec2f = vec2f(fract(own * 7.31), fract(own * 23.17));
  let px: f32 = max(length(dx), length(dy));
  var s: Side_ = Side_(0.0, vec3f(0.0));
  var f: vec3f = normalize(cross(dx, dy));
  f = select(f, -f, dot(f, n) < 0.0);
  // The way out it is lit by; how much of its edge is rubbed.
  var lit: vec3f = n;
  var rubbed: f32 = 0.0;
  let all_: bool = FACED_WORN_ == 1 || FACED_LUMPS_ == 1;
  if (!all_) {
    // Broken: each flat face its own piece of it, turned its own way, up to the very edge, where the next one's begins; sharp there, but where chips are off it.
    // (Laid by its side's own way out: by the rim's, which turns, or from three sides there, a strip of another piece ran along every edge.)
    let rim: Rim_ = rimOf_(dx, dy, f, n, edge_);
    let u0: vec3f = normalize(cross(select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(rim.face.y) > 0.8), rim.face));
    let turn: f32 = 2.7 * rim.face.x + 1.9 * rim.face.z + 6.2832 * own;
    facedU_ = cos(turn) * u0 + sin(turn) * cross(rim.face, u0);
    facedV_ = cross(rim.face, facedU_);
    s = sideOf_(at, dx, dy, facedU_, facedV_, by, layer, FACED_WIDE_);
    lit = rim.face;
    if (rim.wide > 0.0) {
      var chip: Chip_ = chipsOf_(at, rim, own, 0.12, 0.5);
      let small: Chip_ = chipsOf_(at, rim, fract(own * 3.1), 0.045, 0.5);
      if (small.in_ > chip.in_) { chip = small; }
      facedChip_ = smoothstep(0.0, max(0.8 * px, 0.0012), chip.in_);
      lit = normalize(mix(lit, normalize(rim.mid + chip.lean), facedChip_));
      s.climb *= 1.0 - 0.4 * facedChip_;
      // (Between them its edge is rubbed, a thin line that comes and goes.)
      rubbed = smoothstep(0.03, 0.14, 1.0 - dot(rim.face, rim.mid)) * (1.0 - smoothstep(0.0012, 0.004 + px, rim.off)) * smoothstep(0.4, 0.6, broad + 0.5 * (s.tone - 0.5));
    }
  } else {
    // Round: from three sides, each where it faces.
    var w: vec3f = pow(abs(n), vec3f(6.0));
    w /= max(w.x, max(w.y, w.z));
    // (What grows on it from the one it faces most: laid over one another, two would show through each other.)
    facedU_ = select(select(vec3f(0.0, 0.0, 1.0), vec3f(0.8, 0.0, 0.6), w.y == 1.0), vec3f(1.0, 0.0, 0.0), w.z == 1.0);
    facedV_ = select(vec3f(0.0, 1.0, 0.0), vec3f(-0.6, 0.0, 0.8), w.y == 1.0);
    facedFree_ = 1.0 - smoothstep(0.45, 0.95, w.x + w.y + w.z - 1.0);
    var high: vec3f;
    let a: Side_ = sideOf_(at, dx, dy, vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), by, layer, FACED_WIDE_);
    high.x = facedHigh_;
    let b: Side_ = sideOf_(at, dx, dy, vec3f(0.8, 0.0, 0.6), vec3f(-0.6, 0.0, 0.8), by.yx, layer, FACED_WIDE_);
    high.y = facedHigh_;
    let c: Side_ = sideOf_(at, dx, dy, vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), by + 0.37, layer, FACED_WIDE_);
    high.z = facedHigh_;
    // (Only from sides that face it well: the others' are drawn out long.)
    if (FACED_LUMPS_ == 1) { w = max(w - 0.2, vec3f(0.0)) * exp(12.0 * (high - 0.5)); }
    w /= w.x + w.y + w.z;
    s = Side_(w.x * a.tone + w.y * b.tone + w.z * c.tone, w.x * a.climb + w.y * b.climb + w.z * c.climb);
    facedHigh_ = dot(w, high);
  }
  var laid: Side_ = Side_(0.0, vec3f(0.0));
  if (FACED_BEDS_ > 0) { laid = layers_(at, dx, dy, f, own, kind - FACED_FIRST_); }
  facedClimb_ = s.climb + (1.0 - 0.45 * f32(FACED_WORN_)) * laid.climb + n - lit / max(dot(n, lit), 0.3);
  // (About its own mean: as light as the rock it is, on the whole.)
  var d: f32 = s.tone - look_u_ground(vec3f(0.5, 0.5, f32(layer)), 9.0).x;
  let rinded: bool = FACED_RIND_ > 0 && kind == FACED_FIRST_ + FACED_RIND_;
  let rind: f32 = smoothstep(0.38, 0.62, s.tone);
  // (Between the two, no paler and no darker line.)
  if (rinded) { d = (s.tone - mix(0.36, 0.64, rind)) * (1.0 - 2.4 * rind * (1.0 - rind)); }
  d += laid.tone;
  var c: vec3f = stone * (1.0 + 1.55 * d + 0.18 * (broad - 0.5));
  // Warmer and cooler in broad patches, as the game's.
  c *= mix(vec3f(1.05, 1.0, 0.93), vec3f(0.95, 1.0, 1.06), smoothstep(0.35, 0.6, broad));
  // Its hollows more of its own hue, its pale grains greyer: a grey world's rock stays grey.
  let grey: vec3f = vec3f(dot(c, vec3f(0.3, 0.55, 0.15)));
  c = max(mix(c, grey, 0.45 * smoothstep(0.04, 0.16, d) - 0.3 * (1.0 - smoothstep(-0.2, -0.04, d))), vec3f(0.0));
  if (rinded) { c *= mix(vec3f(0.86), vec3f(1.04, 0.87, 0.67), rind); }
  // Its edges paler where they are nicked, chipped or rubbed.
  let nicked: f32 = select(max(0.7 * facedChip_, 0.8 * rubbed), edge_ * smoothstep(-0.05, 0.06, d + 0.2 * (broad - 0.5)), all_);
  return mix(c, c * 1.14 + 0.02, fresh * nicked);
}

// How wide the picture of its lichens is laid, m; of its moss: its shoots are seen.
const FACED_LIFE_WIDE_: f32 = 0.8;
const FACED_MOSS_WIDE_: f32 = 0.55;
fn unpacked_(c: i32) -> vec3f { return vec3f(f32(c & 255), f32((c >> 8u) & 255), f32((c >> 16u) & 255)) / 255.0; }

// A moss's picture there: its tone, how high it stands, how it climbs. Laid from above, from its sides where it is steep (`w`), the higher over the lower: it
// runs on over the stone's edges.
struct Turf_ {
  tone: f32,
  high: f32,
  climb: vec3f,
}
fn turfOf_(at: vec3f, dx: vec3f, dy: vec3f, w_in: vec3f, by: vec2f, layer: i32) -> Turf_ {
  var w: vec3f = w_in;
  var all: f32 = 0.0;
  var t: Turf_ = Turf_(0.0, 0.0, vec3f(0.0));
  for (var k: i32 = 0; k < 3; k++) {
    if (w[k] <= 0.0) {
      continue;
    }
    let u: vec3f = select(select(vec3f(1.0, 0.0, 0.0), vec3f(0.8, 0.0, 0.6), k == 1), vec3f(0.0, 0.0, 1.0), k == 0);
    let v: vec3f = select(vec3f(0.0, 1.0, 0.0), vec3f(-0.6, 0.0, 0.8), k == 1);
    let s: Side_ = sideOf_(at, dx, dy, u, v, by + 0.37 * f32(k), layer, FACED_MOSS_WIDE_);
    let g: f32 = w[k] * exp(9.0 * (facedHigh_ - 0.5));
    all += g;
    t.tone += g * s.tone;
    t.high += g * facedHigh_;
    t.climb += g * s.climb;
  }
  return Turf_(t.tone / all, t.high / all, t.climb / all);
}
// Moss on it: on its tops, on its shaded side, and first in what is hollow there; its world's two, a few hands wide each, some stones with more of the one, some
// of the other. A picture's height says which shoot or which tuft comes first, so that at its rim they stand alone on the stone.
fn facedMoss_(c_in: vec3f, at: vec3f, n: ptr<function, vec3f>, n0: vec3f, much: f32, q: vec3f, told: vec4f, faces: vec3f, own: f32, dx: vec3f, dy: vec3f) -> vec3f {
  let near: vec4f = rockRelief(q, 15.0);
  let ready: f32 = 0.82 * faces.y + 0.26 * faces.z + 0.6 * (1.0 - faces.x) + 0.33 * (told.y - 0.5) + 0.22 * (near.x - 0.5) + 0.75 * (told.x - 0.5);
  // (How much of it is under moss there: 0 none, 1 all.)
  let share: f32 = min((ready - 0.97 + 0.95 * much + 0.2 * clamp(0.5 - facedHigh_, -0.12, 0.12)) / 0.34, 1.2);
  if (share <= 0.0) {
    return c_in;
  }
  let layer: i32 = FACED_LAYER_ + 2 * FACED_MANY_ + 2;
  let by: vec2f = vec2f(fract(own * 19.1), fract(own * 3.3));
  var w: vec3f = pow(abs(n0), vec3f(4.0));
  w = max(w / max(w.x, max(w.y, w.z)) - 0.12, vec3f(0.0));
  // Which of the two: 0 its mat, 1 its tufts; between them the higher.
  var round_: f32 = clamp(0.5 + 5.0 * (rockRelief(q + 7.0, 4.0).x - 0.5) + 0.9 * (fract(own * 11.3) - 0.5), 0.0, 1.0);
  var t: Turf_ = Turf_(0.0, 0.0, vec3f(0.0));
  if (round_ < 1.0) { t = turfOf_(at, dx, dy, w, by, layer); }
  if (round_ > 0.0) {
    let o: Turf_ = turfOf_(at, dx, dy, w, by.yx, layer + 1);
    round_ = clamp((round_ - 0.5 + 1.4 * (o.high - t.high) + 0.5 * (near.x - 0.5)) * 6.0 + 0.5, 0.0, 1.0);
    t = Turf_(mix(t.tone, o.tone, round_), mix(t.high, o.high, round_), mix(t.climb, o.climb, round_));
  }
  let in_: f32 = t.high - 1.0 + 1.12 * share;
  let soft: f32 = clamp(8.0 * max(length(dx), length(dy)), 0.02, 0.35);
  let on: f32 = smoothstep(-soft, soft, in_);
  // (It stands out of the stone: its shade lies round it.)
  let c: vec3f = c_in * (1.0 - 0.24 * smoothstep(-0.2, 0.0, in_) * (1.0 - on));
  if (on <= 0.0) {
    return c;
  }
  // Dark and of its own hue between its shoots, paler at their tips; lighter and darker in broad lumps, thinner at its rim; more golden the more sun it has.
  let moss: vec3f = mix(unpacked_(FACED_MAT_), unpacked_(FACED_TUFTS_), round_) * (0.9 + 0.2 * fract(own * 29.7));
  let x: f32 = t.tone + 0.12 * (smoothstep(0.0, 0.5, in_) - 0.6) + 0.3 * (near.x - 0.5);
  let light: f32 = dot(moss, vec3f(0.3, 0.55, 0.15));
  let sunny: f32 = clamp(faces.x * (0.55 + 0.45 * faces.y) - 0.8 * faces.z, 0.0, 1.0);
  let deep: vec3f = 0.42 * mix(moss, moss * moss / max(light, 1e-3), 0.7);
  let pale: vec3f = 1.32 * mix(moss, light * vec3f(1.14, 1.02, 0.6), 0.06 + 0.22 * sunny);
  let own_: vec3f = mix(mix(deep, 0.95 * moss, smoothstep(0.08, 0.42, x)), pale, smoothstep(0.4, 0.84, x));
  let aslant: mat3x3f = mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64);
  let up: vec3f = 1.4 * t.climb + 0.55 * (near.yzw - 0.5) * aslant;
  *n = normalize(mix((*n), normalize(n0 - up + n0 * dot(n0, up)), on));
  return mix(c, own_, on);
}

// What grows on it (`grows`: how much moss, how much of its lichens it bears), on its colour `c` and on its way out `n`, `n0` as it was before its relief. `q` its
// place in the blocks, `told` its broad and middle swells there and two of its marks; `faces` how open to the sky it is, how much it faces up, how much its shade.
fn facedLife_(c_in: vec3f, kind: i32, at: vec3f, n: ptr<function, vec3f>, n0: vec3f, stone: vec3f, grows: vec2f, q: vec3f, told: vec4f, faces: vec3f, own: f32, dx: vec3f, dy: vec3f) -> vec3f {
  var c: vec3f = c_in;
  let px: f32 = max(length(dx), length(dy));
  if (grows.y > 0.01) {
    // Lichens: crusts in companies, the biggest in the middle of each, fewer where it chipped and where another side of the picture begins.
    let layer: f32 = f32(FACED_LAYER_ + 2 * FACED_MANY_);
    let p: vec2f = vec2f(dot(at, facedU_), dot(at, facedV_)) / FACED_LIFE_WIDE_ + vec2f(fract(own * 13.7), fract(own * 5.9));
    let x: vec2f = vec2f(dot(dx, facedU_), dot(dx, facedV_)) / FACED_LIFE_WIDE_;
    let y: vec2f = vec2f(dot(dy, facedU_), dot(dy, facedV_)) / FACED_LIFE_WIDE_;
    let one: vec4f = lookBy_u_ground(vec3f(p, layer), x, y);
    let two: vec4f = lookBy_u_ground(vec3f(p + 0.41, layer + 1.0), x, y);
    let often: f32 = grows.y * smoothstep(0.34, 0.66, told.w) * (0.85 + 0.15 * faces.y) * facedFree_ * (1.0 - 0.7 * facedChip_);
    let soft: f32 = clamp(10.0 * px, 0.015, 0.4);
    let light: f32 = 0.45 + 0.6 * dot(stone, vec3f(0.34));
    // The common one: a dark line round it if it is the map lichen, yellow-green; else its rim paler, and it a little darker than a pale stone.
    let hue: vec3f = stoneTold_(kind, 7).xyz;
    let in1: f32 = one.y - 1.0 + min(2.6 * often, 0.94);
    let on1: f32 = smoothstep(-soft, soft, in1);
    let rim1: f32 = 1.0 - smoothstep(0.03, 0.09 + soft, in1);
    c = mix(c, hue * light * (0.5 + 0.6 * one.x) * mix(1.0, select(1.28, 0.42, hue.z < 0.6 * hue.y), rim1), 0.88 * on1);
    // The rarer: rosettes, most where birds sit.
    let in2: f32 = two.y - 1.0 + min(2.4 * often * smoothstep(0.5, 0.72, told.z + 0.12 * faces.y), 0.94);
    let on2: f32 = smoothstep(-soft, soft, in2);
    c = mix(c, stoneTold_(kind, 8).xyz * light * (0.6 + 0.8 * two.x), 0.9 * on2);
    // (They stand a little out of the stone: their rims catch the light.)
    let k1: f32 = 0.7 * on1 * (1.0 - on2) * rim1;
    let k2: f32 = 1.1 * on2 * (1.0 - smoothstep(0.03, 0.2 + soft, in2));
    let climb: vec3f = (k1 * (one.z - 0.5) + k2 * (two.z - 0.5)) * facedU_ + (k1 * (one.w - 0.5) + k2 * (two.w - 0.5)) * facedV_;
    *n = normalize((*n) - climb + (*n) * dot((*n), climb));
  }
  if (grows.x > 0.01) { c = facedMoss_(c, at, n, n0, grows.x, q, told, faces, own, dx, dy); }
  return c;
}
