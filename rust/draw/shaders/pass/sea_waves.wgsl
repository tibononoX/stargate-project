//! uses: bound

// The sea's waves, made each frame (docs/rust-plan/28-water, WA1; draw/src/waves.rs): four pictures of 256 by 256 waves, each as strong as the wind raises it, turned by
// the clock, summed by the transform that does so many at once (Tessendorf 2001). Each point holds how the surface leans there along x and z, that squared, how high it
// stands: as much as makes the leanings' spread 1, for its reader has each picture's own (sea.wgsl). Then smaller copies, the mean of each four, for what lies far:
// what the mean of the leanings lost, that of their squares still has.
struct SeaAsk_ { pictures: array<vec4f, 4>, wind: vec4f, swell: vec4f, push: vec3f, seed: u32, marks: vec4f, foam: vec4f, folds: vec4f }
@group(3) @binding(160) var<uniform> seaAsk_: SeaAsk_;
// Each wave as it is at the clock's nought; after the lines are summed along x.
@group(3) @binding(161) var<storage, read_write> seaBegun_: array<vec2f>;
@group(3) @binding(162) var<storage, read_write> seaRows_: array<vec4f>;
// The pictures' points, two halves a number: each picture whole, then its smaller copies one after the other, copied into `u_seaWaves` after.
@group(3) @binding(163) var<storage, read_write> seaMade_: array<vec2u>;

// Each picture's white as it was the frame before, and the soft field that tears it, a spread of 1, the same for good.
@group(3) @binding(166) var<storage, read_write> seaFoam_: array<vec2f>;

// (Of the 256 each way, none past the 64th is any: the shortest wave of a picture is four points long.)
const SEA_MOST_: i32 = 64;
const SEA_ROUND_: f32 = 6.2831853;

// How much of the waves runs off a way by an angle of this cosine, so narrowly: 1 all round together (world/src/moment/waves.rs `runs`).
fn seaRuns_(cos_: f32, narrow: f32) -> f32 {
  return 0.2821 * sqrt(narrow + 0.318) * pow(max(0.5 + 0.5 * cos_, 0.0), narrow);
}
// A wave's share of the leanings' spread, its number k (world/src/moment/waves.rs `spread_of`).
fn seaSpread_(c: i32, k: vec2f) -> f32 {
  let picture: vec4f = seaAsk_.pictures[c];
  let much: f32 = length(k);
  if (much < SEA_ROUND_ / picture.z || much >= SEA_ROUND_ / picture.w) {
    return 0.0;
  }
  let over: f32 = much * seaAsk_.wind.z / SEA_ROUND_;
  let t: f32 = smoothstep(0.0, 1.0, log(over) / log(4.0) - 1.0);
  let steep: f32 = mix(seaAsk_.wind.w, seaAsk_.push.x, t) * exp(-1.25 / (over * over));
  let narrow: f32 = max(8.0 * pow(max(over, 1.0), -0.6), 1.2);
  let off: f32 = log(much * seaAsk_.swell.z / SEA_ROUND_) / 0.12;
  let swell: f32 = seaAsk_.swell.w * exp(-0.5 * off * off) / (0.12 * 2.5066283) * seaRuns_(dot(k, seaAsk_.swell.xy) / much, 40.0);
  let apart: f32 = SEA_ROUND_ / picture.x / much;
  return (steep * seaRuns_(dot(k, seaAsk_.wind.xy) / much, narrow) + swell) * apart * apart * picture.y;
}
// How far on it is at the first, a share of a turn (world/src/moment/waves.rs `begins`).
fn seaBegins_(n: vec2i, c: i32) -> f32 {
  var h: u32 = (bitcast<u32>(n.x) * 0x9E3779B1u) ^ (bitcast<u32>(n.y) * 0x85EBCA77u) ^ ((u32(c) + seaAsk_.seed * 4u) * 0xC2B2AE3Du);
  h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
  h = (h ^ (h >> 12u)) * 0x297A2D39u;
  h ^= h >> 15u;
  return f32(h >> 8u) / 16777216.0;
}
fn seaKept_(c: i32, n: vec2i) -> i32 {
  let at: vec2i = n + SEA_MOST_;
  return (c * 128 + at.y) * 128 + at.x;
}

// Told once for a wind, a room and a swell.
@compute @workgroup_size(8, 8)
fn begun(@builtin(global_invocation_id) id: vec3u) {
  let c: i32 = i32(id.z);
  let n: vec2i = vec2i(id.xy) - SEA_MOST_;
  var o: vec2f = vec2f(0.0);
  if (all(n > vec2i(-SEA_MOST_))) {
    let k: vec2f = vec2f(n) * (SEA_ROUND_ / seaAsk_.pictures[c].x);
    let steep: f32 = seaSpread_(c, k);
    if (steep > 0.0) {
      let turned: f32 = SEA_ROUND_ * seaBegins_(n, c);
      o = sqrt(2.0 * steep) / length(k) * vec2f(cos(turned), sin(turned));
    }
  }
  seaBegun_[seaKept_(c, n)] = o;
}

var<workgroup> line_: array<vec4f, 256>;

fn seaTurned_(a: vec4f, by: f32) -> vec4f {
  let w: vec2f = vec2f(cos(by), sin(by));
  return vec4f(a.x * w.x - a.y * w.y, a.x * w.y + a.y * w.x, a.z * w.x - a.w * w.y, a.z * w.y + a.w * w.x);
}
// A line of 256 summed, two numbers at once: each of the 64 at work takes four of its points and gives back four, four times over (Stockham's, by fours).
fn seaSummed_(i: u32) {
  var wide: u32 = 1u;
  for (var n: u32 = 0u; n < 4u; n++) {
    let within: u32 = i % wide;
    let by: f32 = SEA_ROUND_ * f32(within) / f32(4u * wide);
    let a: vec4f = line_[i];
    let b: vec4f = seaTurned_(line_[i + 64u], by);
    let c: vec4f = seaTurned_(line_[i + 128u], 2.0 * by);
    let d: vec4f = seaTurned_(line_[i + 192u], 3.0 * by);
    workgroupBarrier();
    let to: u32 = (i - within) * 4u + within;
    let e: vec4f = a + c;
    let f: vec4f = a - c;
    let g: vec4f = b + d;
    let h: vec4f = vec4f(d.y - b.y, b.x - d.x, d.w - b.w, b.z - d.z);
    line_[to] = e + g;
    line_[to + wide] = f + h;
    line_[to + 2u * wide] = e - g;
    line_[to + 3u * wide] = f - h;
    workgroupBarrier();
    wide *= 4u;
  }
}
// Where a line or a column stands among the waves: from the 64th below nought to the 63rd over it, the others none.
fn seaNumber_(at: i32) -> i32 {
  return select(at, at - 256, at >= 128);
}

// Each wave turned by the clock, with the one that runs the other way, so that their sum is a number and not two; their lines summed.
@compute @workgroup_size(64)
fn rows(@builtin(workgroup_id) of_: vec3u, @builtin(local_invocation_index) i: u32) {
  let c: i32 = i32(of_.y);
  let row: i32 = select(i32(of_.x) + 128, i32(of_.x), of_.x < 64u);
  let m: i32 = seaNumber_(row);
  let apart: f32 = SEA_ROUND_ / seaAsk_.pictures[c].x;
  for (var j: u32 = 0u; j < 4u; j++) {
    let at: u32 = i + 64u * j;
    let n: vec2i = vec2i(seaNumber_(i32(at)), m);
    var o: vec4f = vec4f(0.0);
    if (all(abs(n) < vec2i(SEA_MOST_))) {
      let k: vec2f = vec2f(n) * apart;
      // (A whole number of turns in the time they all come round in.)
      let turns: f32 = round(sqrt(seaAsk_.push.y * length(k)) * 600.0 / SEA_ROUND_);
      let by: f32 = SEA_ROUND_ * fract(turns * seaAsk_.push.z);
      let w: vec2f = vec2f(cos(by), sin(by));
      let a: vec2f = seaBegun_[seaKept_(c, n)];
      let b: vec2f = seaBegun_[seaKept_(c, -n)];
      // (The one goes on, less; the other, its mirror, more.)
      let h: vec2f = 0.5 * (vec2f(a.x * w.x + a.y * w.y, a.y * w.x - a.x * w.y) + vec2f(b.x * w.x + b.y * w.y, b.x * w.y - b.y * w.x));
      // (With its height, as the other half of the number, how far it folds along the wind: nearest at its crests, where the water runs together.)
      let with_: f32 = dot(k, seaAsk_.wind.xy) / max(length(k), 1e-9);
      let fold: f32 = length(k) * with_ * with_ * with_ * with_ * seaAsk_.folds[c];
      o = vec4f(-k.x * h.y - k.y * h.x, k.x * h.x - k.y * h.y, h.x - fold * h.y, h.y + fold * h.x);
    }
    line_[at] = o;
  }
  workgroupBarrier();
  seaSummed_(i);
  for (var j: u32 = 0u; j < 4u; j++) {
    let at: u32 = i + 64u * j;
    seaRows_[(u32(c) * 256u + u32(row)) * 256u + at] = line_[at];
  }
}

// How long a picture is with its smaller copies, and where each begins and how long its rows are (256 bytes at the least: draw/src/waves.rs `COPIES`).
const SEA_LONG_: u32 = 87808u;
const SEA_COPIES_: array<vec2u, 6> = array<vec2u, 6>(vec2u(0u, 256u), vec2u(65536u, 128u), vec2u(81920u, 64u), vec2u(86016u, 32u), vec2u(87040u, 32u), vec2u(87552u, 32u));

// Then their columns: each point as it is.
@compute @workgroup_size(64)
fn columns(@builtin(workgroup_id) of_: vec3u, @builtin(local_invocation_index) i: u32) {
  let from_: u32 = of_.y * 65536u + of_.x;
  for (var j: u32 = 0u; j < 4u; j++) {
    let at: u32 = i + 64u * j;
    line_[at] = seaRows_[from_ + at * 256u];
  }
  workgroupBarrier();
  seaSummed_(i);
  for (var j: u32 = 0u; j < 4u; j++) {
    let at: u32 = i + 64u * j;
    let o: vec4f = line_[at];
    seaMade_[of_.y * SEA_LONG_ + at * 256u + of_.x] = vec2u(pack2x16float(o.xy), pack2x16float(vec2f(dot(o.xy, o.xy), o.z)));
    // (Where it folds past its mark it breaks white, and the white stays on the water as the crest goes on, less and less of it.)
    let p: u32 = of_.y * 65536u + at * 256u + of_.x;
    var foam: vec2f = seaFoam_[p];
    let mark: f32 = seaAsk_.marks[of_.y];
    foam.x = max(smoothstep(mark, mark + 0.9, o.w), foam.x * seaAsk_.foam.x);
    seaFoam_[p] = foam;
    seaMade_[(of_.y + 4u) * SEA_LONG_ + at * 256u + of_.x] = vec2u(pack2x16float(foam), 0u);
  }
}

// A soft field that comes round with its picture, so many of its cells across.
fn seaCell_(p: vec2i, many: i32, n: i32) -> f32 {
  let q: vec2i = p & vec2i(many - 1);
  var h: u32 = (u32(q.x + q.y * 16411 + n * 7919)) * 2654435769u;
  h = (h ^ (h >> 15u)) * 2246822519u;
  h = (h ^ (h >> 13u)) * 0x297A2D39u;
  return f32(h >> 8u) * (2.0 / 16777216.0) - 1.0;
}
fn seaSoft_(at: vec2f, many: i32, n: i32) -> f32 {
  let p: vec2f = at * (f32(many) / 256.0);
  let low: vec2f = floor(p);
  let f: vec2f = p - low;
  let u: vec2f = f * f * (3.0 - 2.0 * f);
  let i: vec2i = vec2i(low);
  return mix(mix(seaCell_(i, many, n), seaCell_(i + vec2i(1, 0), many, n), u.x), mix(seaCell_(i + vec2i(0, 1), many, n), seaCell_(i + vec2i(1, 1), many, n), u.x), u.y);
}
// What tears the white, once for good: three sizes of patches, each bent by the one before, or their cells showed as squares.
@compute @workgroup_size(8, 8)
fn laced(@builtin(global_invocation_id) id: vec3u) {
  let n: i32 = i32(id.z) * 5;
  let at: vec2f = vec2f(id.xy);
  let a: f32 = seaSoft_(at, 16, n);
  let b: f32 = seaSoft_(at + 7.0 * vec2f(a, seaSoft_(at, 16, n + 1)), 32, n + 2);
  let c: f32 = seaSoft_(at + 4.0 * vec2f(b, seaSoft_(at, 32, n + 3)), 64, n + 4);
  seaFoam_[(id.z * 256u + id.y) * 256u + id.x] = vec2f(0.0, 1.65 * (0.7 * a + b + 0.8 * c));
}

var<workgroup> halves_: array<vec4f, 64>;
fn seaMadeAt_(c: u32, p: vec2u) -> vec4f {
  let o: vec2u = seaMade_[c * SEA_LONG_ + p.y * 256u + p.x];
  return vec4f(unpack2x16float(o.x), unpack2x16float(o.y));
}
fn seaPut_(c: u32, copy: u32, p: vec2u, o: vec4f) {
  let lies: vec2u = SEA_COPIES_[copy];
  seaMade_[c * SEA_LONG_ + lies.x + p.y * lies.y + p.x] = vec2u(pack2x16float(o.xy), pack2x16float(o.zw));
}
// All the smaller copies of 32 points by 32 at once.
@compute @workgroup_size(8, 8)
fn halved(@builtin(workgroup_id) of_: vec3u, @builtin(local_invocation_id) id: vec3u) {
  let c: u32 = of_.z;
  var all_: vec4f = vec4f(0.0);
  for (var k: u32 = 0u; k < 4u; k++) {
    let p: vec2u = 2u * (8u * of_.xy + id.xy) + vec2u(k & 1u, k >> 1u);
    let o: vec4f = 0.25 * (seaMadeAt_(c, 2u * p) + seaMadeAt_(c, 2u * p + vec2u(1u, 0u)) + seaMadeAt_(c, 2u * p + vec2u(0u, 1u)) + seaMadeAt_(c, 2u * p + 1u));
    seaPut_(c, 1u, p, o);
    all_ += 0.25 * o;
  }
  seaPut_(c, 2u, 8u * of_.xy + id.xy, all_);
  halves_[8u * id.y + id.x] = all_;
  workgroupBarrier();
  var side: u32 = 4u;
  for (var copy: u32 = 3u; copy < 6u; copy++) {
    var o: vec4f = vec4f(0.0);
    let mine: bool = all(id.xy < vec2u(side));
    if (mine) {
      let p: u32 = 16u * id.y + 2u * id.x;
      o = 0.25 * (halves_[p] + halves_[p + 1u] + halves_[p + 8u] + halves_[p + 9u]);
    }
    workgroupBarrier();
    if (mine) {
      halves_[8u * id.y + id.x] = o;
      seaPut_(c, copy, side * of_.xy + id.xy, o);
    }
    workgroupBarrier();
    side /= 2u;
  }
}
