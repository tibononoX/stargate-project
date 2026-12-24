//! uses: bound, made/strewn, stones/kinds

// A rock wearing a picture of its own (docs/plant-maker-plan/23-rocks-painted-better.md), as proposed: the stones past the first of those shown each by one of the
// paints, the first as the game has it. Its pictures lie after the ground's own layers, two a paint: freshly broken, worn. Told by ascended/src/textures/faced.rs:
const FACED_FIRST_: i32 = 0;
const FACED_MANY_: i32 = 0;
const FACED_WORN_: i32 = 0;
const FACED_LAYER_: i32 = 0;
// Which paint of the rock's has a brown rind, where its picture's tone is some 0.64 and its bare core's some 0.36; 0: none.
const FACED_RIND_: i32 = 0;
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
  return Side_(t.x, 2.0 * (t.z - 0.5) * u + 2.0 * (t.w - 0.5) * v);
}
// Its own colour there, before what lies on it: `n` its way out, `own` its own number, `edge_` how much of an edge it is, `fresh` how pale its breaks are.
fn facedStone_(kind: i32, at: vec3f, n: vec3f, stone: vec3f, own: f32, edge_: f32, fresh: f32, broad: f32, dx: vec3f, dy: vec3f) -> vec3f {
  let layer: i32 = FACED_LAYER_ + 2 * (kind - FACED_FIRST_ - 1) + FACED_WORN_;
  let by: vec2f = vec2f(fract(own * 7.31), fract(own * 23.17));
  var s: Side_ = Side_(0.0, vec3f(0.0));
  if (FACED_WORN_ == 0) {
    // Broken: each flat face its own piece of it, turned its own way; it breaks off where the next begins.
    var f: vec3f = normalize(cross(dx, dy));
    f = select(f, -f, dot(f, n) < 0.0);
    let u0: vec3f = normalize(cross(select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(f.y) > 0.8), f));
    let turn: f32 = 2.7 * f.x + 1.9 * f.z + 6.2832 * own;
    let u: vec3f = cos(turn) * u0 + sin(turn) * cross(f, u0);
    s = sideOf_(at, dx, dy, u, cross(f, u), by, layer);
  }
  // Worn round, or the soft rim along a broken one's edges: from three sides, each where it faces.
  let round_: f32 = select(smoothstep(0.0, 0.15, edge_), 1.0, FACED_WORN_ == 1);
  if (round_ > 0.0) {
    let w0: vec3f = pow(abs(n), vec3f(6.0));
    let w: vec3f = w0 / (w0.x + w0.y + w0.z);
    let a: Side_ = sideOf_(at, dx, dy, vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), by, layer);
    let b: Side_ = sideOf_(at, dx, dy, vec3f(0.8, 0.0, 0.6), vec3f(-0.6, 0.0, 0.8), by.yx, layer);
    let c: Side_ = sideOf_(at, dx, dy, vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), by + 0.37, layer);
    s.tone = mix(s.tone, w.x * a.tone + w.y * b.tone + w.z * c.tone, round_);
    s.climb = mix(s.climb, w.x * a.climb + w.y * b.climb + w.z * c.climb, round_);
  }
  facedClimb_ = s.climb;
  // (About its own mean: as light as the rock it is, on the whole.)
  var d: f32 = s.tone - look_u_ground(vec3f(0.5, 0.5, f32(layer)), 9.0).x;
  let rinded: bool = FACED_RIND_ > 0 && kind == FACED_FIRST_ + FACED_RIND_;
  let rind: f32 = smoothstep(0.42, 0.58, s.tone);
  if (rinded) { d = s.tone - mix(0.36, 0.64, rind); }
  var c: vec3f = stone * (1.0 + 1.55 * d + 0.18 * (broad - 0.5));
  // Warmer and cooler in broad patches, as the game's.
  c *= mix(vec3f(1.05, 1.0, 0.93), vec3f(0.95, 1.0, 1.06), smoothstep(0.35, 0.6, broad));
  // Its hollows more of its own hue, its pale grains greyer: a grey world's rock stays grey.
  let grey: vec3f = vec3f(dot(c, vec3f(0.3, 0.55, 0.15)));
  c = max(mix(c, grey, 0.45 * smoothstep(0.04, 0.16, d) - 0.3 * (1.0 - smoothstep(-0.2, -0.04, d))), vec3f(0.0));
  if (rinded) { c *= mix(vec3f(0.88), vec3f(1.14, 0.92, 0.68), rind); }
  // Its edges nicked here and there, paler.
  return mix(c, c * 1.14 + 0.02, fresh * edge_ * smoothstep(-0.05, 0.06, d + 0.2 * (broad - 0.5)));
}
