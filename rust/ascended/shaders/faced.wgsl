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
// How high the picture last read stands there.
var<private> facedHigh_: f32 = 0.5;
// How deep in its beds one is, m, and how that changes from one of the screen's points to the next, across and down.
var<private> facedBed_: vec3f = vec3f(0.0);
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
fn sideOf_(at: vec3f, dx: vec3f, dy: vec3f, u: vec3f, v: vec3f, by: vec2f, layer: i32) -> Side_ {
  let p: vec2f = vec2f(dot(at, u), dot(at, v)) / FACED_WIDE_ + by;
  let t: vec4f = lookBy_u_ground(vec3f(p, f32(layer)), vec2f(dot(dx, u), dot(dx, v)) / FACED_WIDE_, vec2f(dot(dy, u), dot(dy, v)) / FACED_WIDE_);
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
// Its own colour there, before what lies on it: `n` its way out, `own` its own number, `edge_` how much of an edge it is, `fresh` how pale its breaks are.
fn facedStone_(kind: i32, at: vec3f, n: vec3f, stone: vec3f, own: f32, edge_: f32, fresh: f32, broad: f32, dx: vec3f, dy: vec3f) -> vec3f {
  let layer: i32 = FACED_LAYER_ + 2 * (kind - FACED_FIRST_ - 1) + FACED_WORN_;
  let by: vec2f = vec2f(fract(own * 7.31), fract(own * 23.17));
  var s: Side_ = Side_(0.0, vec3f(0.0));
  var f: vec3f = normalize(cross(dx, dy));
  f = select(f, -f, dot(f, n) < 0.0);
  let all_: bool = FACED_WORN_ == 1 || FACED_LUMPS_ == 1;
  if (!all_) {
    // Broken: each flat face its own piece of it, turned its own way; it breaks off where the next begins. (Turned by the way out there, a face's own all over it
    // and passing softly to the next's along its rim: by each triangle's, a hard line ran where the rim begins.)
    let u0: vec3f = normalize(cross(select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(n.y) > 0.8), n));
    let turn: f32 = 2.7 * n.x + 1.9 * n.z + 6.2832 * own;
    let u: vec3f = cos(turn) * u0 + sin(turn) * cross(n, u0);
    s = sideOf_(at, dx, dy, u, cross(n, u), by, layer);
  }
  // Worn round, or the soft rim along a broken one's edges: from three sides, each where it faces.
  // (A layered rock's sides are hardly aslant to one another: they pass softly from one to the next, their rims less uneven.)
  let round_: f32 = select(smoothstep(0.0, select(0.15, 0.4, FACED_BEDS_ > 0), edge_), 1.0, all_);
  let calm_: f32 = select(1.0, 0.55, FACED_BEDS_ > 0 && FACED_WORN_ == 0);
  if (round_ > 0.0) {
    var w: vec3f = pow(abs(n), vec3f(6.0));
    var high: vec3f;
    let a: Side_ = sideOf_(at, dx, dy, vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), by, layer);
    high.x = facedHigh_;
    let b: Side_ = sideOf_(at, dx, dy, vec3f(0.8, 0.0, 0.6), vec3f(-0.6, 0.0, 0.8), by.yx, layer);
    high.y = facedHigh_;
    let c: Side_ = sideOf_(at, dx, dy, vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), by + 0.37, layer);
    high.z = facedHigh_;
    // (Only from sides that face it well: the others' are drawn out long.)
    if (FACED_LUMPS_ == 1) { w = max(w / max(w.x, max(w.y, w.z)) - 0.2, vec3f(0.0)) * exp(12.0 * (high - 0.5)); }
    w /= w.x + w.y + w.z;
    s.tone = mix(s.tone, w.x * a.tone + w.y * b.tone + w.z * c.tone, round_);
    s.climb = mix(s.climb, calm_ * (w.x * a.climb + w.y * b.climb + w.z * c.climb), round_);
  }
  var laid: Side_ = Side_(0.0, vec3f(0.0));
  if (FACED_BEDS_ > 0) { laid = layers_(at, dx, dy, f, own, kind - FACED_FIRST_); }
  facedClimb_ = s.climb + (1.0 - 0.45 * f32(FACED_WORN_)) * laid.climb;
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
  // Its edges nicked here and there, paler.
  return mix(c, c * 1.14 + 0.02, fresh * edge_ * smoothstep(-0.05, 0.06, d + 0.2 * (broad - 0.5)));
}
