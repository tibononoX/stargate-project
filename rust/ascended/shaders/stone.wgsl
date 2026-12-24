//! uses: bound, made/blocks, textures/painting

// The stone a world is made of, as its ground is painted with it (rust-plan/20, part 11). Which of the six (rules' `Rock`, in its order: granite, basalt,
// sandstone, limestone, slate, quartz) is a number of the block every shader reads, `fr.u_paint_rock`, never in a shader's text: 0 to 5.

// Its pieces, as `Things_` has them: how much longer than wide at most, their sides, how round their corners, how tall for their width, how far their tops lean,
// how flat they are, how much their faces are cut; then what it is up close, each 0 to 1: crystals, bubbles, grains of sand, straight bands.
struct Stone_ {
  long_: f32,
  sides: i32,
  round_: f32,
  tall: f32,
  lean: f32,
  flat_: f32,
  cut: f32,
  crystals: f32,
  bubbles: f32,
  sugar: f32,
  bands: f32,
}
fn itsStone_() -> Stone_ {
  switch (fr.u_paint_rock) {
    case 1: { return Stone_(1.4, 5, 0.1, 0.7, 0.45, 2.6, 1.0, 0.0, 1.0, 0.2, 0.0); }
    case 2: { return Stone_(1.5, 6, 0.55, 0.34, 0.35, 4.6, 0.4, 0.0, 0.0, 1.0, 0.55); }
    case 3: { return Stone_(1.35, 6, 0.65, 0.52, 0.3, 3.4, 0.6, 0.1, 0.0, 0.25, 0.0); }
    case 4: { return Stone_(2.0, 5, 0.08, 0.2, 1.0, 7.0, 0.2, 0.0, 0.0, 0.1, 1.0); }
    case 5: { return Stone_(2.0, 4, 0.04, 0.72, 0.8, 2.0, 1.0, 0.2, 0.0, 0.35, 0.0); }
    default: { return Stone_(1.35, 7, 0.55, 0.66, 0.35, 2.6, 0.8, 1.0, 0.0, 0.0, 0.0); }
  }
}
// The same of a piece that lay long on a ground, not in the rock it broke from: its corners worn, and a slab no thinner than shows at a few centimetres.
fn lain_(o: Stone_) -> Stone_ {
  var s: Stone_ = o;
  s.round_ = mix(s.round_, 0.5, 0.5);
  s.tall = max(1.4 * s.tall, 0.5);
  s.lean = min(s.lean, 0.5);
  s.flat_ = 2.0 + 0.4 * (s.flat_ - 2.0);
  return s;
}
// Things laid in the shape its broken pieces have.
fn broken_(o: Things_, s: Stone_) -> Things_ {
  var t: Things_ = o;
  t.long_ = s.long_;
  t.sides = s.sides;
  t.round_ = s.round_;
  t.tall = s.tall;
  t.lean = s.lean;
  t.flat_ = s.flat_;
  t.cut = s.cut;
  return t;
}

// Pieces of three sizes heaped on one another until none of the ground shows, as `o` has them but for their sizes: how high the heap is there, 0 to 1; the number
// of the piece on top; how light it is for its shape (rounded_); how deep between them one is, 1 at the bottom.
struct Heap_ {
  high: f32,
  id: f32,
  round_: f32,
  deep: f32,
}
fn heaped_(at: vec2f, n: vec3i, salt: i32, few: vec3f, least: vec3f, most: vec3f, o: Things_) -> Heap_ {
  var a_: Things_ = o;
  var b_: Things_ = o;
  var c_: Things_ = o;
  a_.share = few.x;
  a_.least = least.x;
  a_.most = most.x;
  b_.share = few.y;
  b_.least = least.y;
  b_.most = most.y;
  c_.share = few.z;
  c_.least = least.z;
  c_.most = most.z;
  let a: Laid_ = things_(at, n.x, salt, a_);
  let b: Laid_ = things_(at, n.y, salt + 1, b_);
  let c: Laid_ = things_(at, n.z, salt + 2, c_);
  let hs: vec3f = vec3f(select(0.0, 0.24 + rests_(a, n.x, 0.62), a.h > 0.0), select(0.0, 0.12 + rests_(b, n.y, 0.5), b.h > 0.0), rests_(c, n.z, 0.3));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  var l: Laid_ = c;
  if (hs.y >= on && b.h > 0.0) { l = b; }
  if (hs.x >= on && a.h > 0.0) { l = a; }
  // (Dark under the rim of a higher one too.)
  let under: f32 = max(select(a.foot, 0.0, a.h > 0.0), 0.6 * select(b.foot, 0.0, b.h > 0.0));
  return Heap_(on, l.id, rounded_(l), max(1.0 - smoothstep(0.02, 0.24, on), 0.7 * under * step(on, 0.6)));
}

// The grains of a place, some `n` of them a square across, locked together with no gap: how much it is a pale one's, a dark one's, and their shade about 0. Each
// goes into the next over some third of its width: they are three points of a sheet wide, and cut sharp they were seen as its points, square ones.
fn grains_(uv: vec2f, n: i32, salt: i32) -> vec3f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var all_: f32 = 1e-6;
  var g: vec3f = vec3f(0.0);
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    let off: vec2f = vec2f(cell) + a.xy - p;
    let w: f32 = exp(-7.0 * dot(off, off));
    all_ += w;
    g += w * vec3f(step(0.7, a.z), 1.0 - step(0.2, a.z), fract(a.z * 7.0) - 0.5);
  }
  return g / all_;
}
// Straight bands, each its own shade about 0, so many of them along `way` (whole steps across and up a square: they meet at its edges).
fn bands_(uv: vec2f, way: vec2i, n: i32, salt: i32) -> f32 {
  let t: f32 = dot(uv, vec2f(way)) * f32(n);
  let i: i32 = i32(floor(t));
  let f: f32 = t - floor(t);
  return mix(dice_(vec2i(i, 0), n, salt).x, dice_(vec2i(i + 1, 0), n, salt).x, f * f * (3.0 - 2.0 * f)) - 0.5;
}
// A place turned by a whole step of a square, some two and a quarter times as wide: what is laid along its two axes lies aslant, and meets itself still.
fn aslant_(uv: vec2f) -> vec2f {
  return vec2f(2.0 * uv.x + uv.y, 2.0 * uv.y - uv.x);
}
// A noise of its own number of cells each way of a place turned so (aslant_): long streaks where one is few and the other many.
fn streaks_(p: vec2f, n: vec2i, salt: i32) -> f32 {
  let q: vec2f = p * vec2f(n);
  let i: vec2i = vec2i(floor(q));
  let f: vec2f = q - floor(q);
  let t: vec2f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  var four: array<f32, 4>;
  for (var k: i32 = 0; k < 4; k++) {
    let at: vec2i = vec2i(k & 1, k >> 1u);
    let a: f32 = TAU_ * dice_(((i + at) % n + n) % n, 4096, salt).x;
    four[k] = dot(vec2f(cos(a), sin(a)), f - vec2f(at));
  }
  return mix(mix(four[0], four[1], t.x), mix(four[2], four[3], t.x), t.y);
}

// What it is up close, over a square's tone and its height: a granite's crystals, pale and dark, the pale ones proud; a basalt's bubbles, in patches; a
// sandstone's grains and its bands, a slate's finer ones.
fn grained_(uv: vec2f, s: Stone_) -> vec2f {
  var g: vec2f = vec2f(0.0);
  if (s.crystals > 0.0) {
    let c: vec3f = grains_(uv, 150, 301);
    g += s.crystals * vec2f(0.12 * c.x - 0.17 * c.y + 0.09 * c.z, 0.03 * c.x - 0.02 * c.y);
  }
  if (s.bubbles > 0.0) {
    g -= s.bubbles * vec2f(0.12, 0.07) * pits_(uv, 104, 303, 0.13);
  }
  if (s.sugar > 0.0) {
    g += s.sugar * vec2f(0.1, 0.02) * grain_(uv, 305);
  }
  if (s.bands > 0.0) {
    g += s.bands * vec2f(0.12, 0.04) * (bands_(bent_(uv, 0.004, 5, 311), vec2i(1, 2), 17, 306) + 0.5 * bands_(uv, vec2i(1, 2), 41, 307));
  }
  return g;
}

// Columns seen from above, most of them six-sided: how far the nearest joint is, in columns' widths, each one's own number, where in it one is. `n`: so many
// across, and so many rows, an even number, some 1.15 times as many.
fn columnAt_(c: vec2i, n: vec2i, salt: i32) -> vec3f {
  let a: vec4f = dice_((c % n + n) % n, 4096, salt);
  return vec3f(vec2f(f32(c.x) + 0.5 * f32(c.y & 1), f32(c.y) * f32(n.x) / f32(n.y)) + 0.42 * (a.xy - 0.5), a.z);
}
fn columns_(uv: vec2f, n: vec2i, salt: i32) -> Plate_ {
  let p: vec2f = uv * f32(n.x);
  let at: vec2i = vec2i(floor(vec2f(p.x, uv.y * f32(n.y))));
  var own: vec3f = vec3f(0.0);
  var near: f32 = 1e9;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = columnAt_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let d: f32 = dot(c.xy - p, c.xy - p);
    if (d < near) {
      near = d;
      own = c;
    }
  }
  var edge: f32 = 9.0;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = columnAt_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let way: vec2f = c.xy - own.xy;
    let l: f32 = length(way);
    if (l > 1e-4) {
      edge = min(edge, dot(0.5 * (c.xy + own.xy) - p, way) / l);
    }
  }
  return Plate_(edge, own.z, p - own.xy);
}

// Thin plates on edge, side by side, all along one way (of a place turned by aslant_), each as thick as it is and broken off here and there: how near its edge
// a place is, of the square's side; the piece's own number; where across its plate and along its piece, 0 to 1. `n`: pieces along, plates across.
fn onEdge_(p: vec2f, n: vec2i, salt: i32) -> Plate_ {
  let q: f32 = p.y * f32(n.y);
  var i: i32 = i32(floor(q));
  let shift: f32 = 0.8 * (dice_(vec2i((i % n.y + n.y) % n.y, 1), 4096, salt).x - 0.5);
  if (q < f32(i) + shift) { i -= 1; }
  if (q >= f32(i + 1) + 0.8 * (dice_(vec2i(((i + 1) % n.y + n.y) % n.y, 1), 4096, salt).x - 0.5)) { i += 1; }
  let mine: i32 = (i % n.y + n.y) % n.y;
  let from_: f32 = f32(i) + 0.8 * (dice_(vec2i(mine, 1), 4096, salt).x - 0.5);
  let to: f32 = f32(i + 1) + 0.8 * (dice_(vec2i(((i + 1) % n.y + n.y) % n.y, 1), 4096, salt).x - 0.5);
  let across: f32 = (q - from_) / (to - from_);
  // (Broken aslant, never two plates at one place.)
  let s: f32 = p.x * f32(n.x) + dice_(vec2i(mine, 2), 4096, salt).x + 0.02 * (across - 0.5);
  let j: i32 = i32(floor(s));
  let along: f32 = s - floor(s);
  let edge: f32 = min(min(q - from_, to - q) / (2.236 * f32(n.y)), min(along, 1.0 - along) / (2.236 * f32(n.x)));
  return Plate_(edge, dice_(vec2i(mine + 7, (j % n.x + n.x) % n.x), 4096, salt + 1).x, vec2f(across, along));
}
