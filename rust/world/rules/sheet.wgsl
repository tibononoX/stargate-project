//! uses: hash, lattice, world

// A flat sheet of the planet's own under each place, for forms that are plans on the ground (rust-plan/20-the-ground, part 18): one a face of the cube round it, in metres by equal
// angles, told from the eye or the piece's middle in whole cells of 1,024 m and the rest (`Lattices`), so that 32 bits hold and every asker finds the same cell. Its lengths are 0.7
// to 1 of the true ones. The boxes of the lattices, cut by the ground, leave slivers; and nine cells are read here where they need 27.
const SHEET_: f32 = 1024.0;
// The cell the place's middle is in and its face, the last place read (`sheetAt_`); how far from its face's edge, m.
var<private> sheetCell_: vec3i = vec3i(0);
var<private> sheetEdge_: f32 = 0.0;

// Where a place lies on its sheet, m from that cell's corner. q: its step from the middle its frame is told from, m; d: its way out.
fn sheetAt_(q: vec3f, d: vec3f) -> vec2f {
  let a: vec3f = abs(d);
  let k: i32 = select(select(2, 1, a.y >= a.z), 0, a.x >= a.y && a.x >= a.z);
  let r: vec3f = select(select(q, q.zxy, k == 1), q.yzx, k == 0) / world_.R_;
  let from_: vec4f = lattices.sheetIn[k];
  sheetCell_ = lattices.sheet[k].xyz;
  let st: vec2f = from_.zw;
  // (On its face's plane, less where the middle is: small numbers all the way.)
  let out_: f32 = select(1.0, -1.0, (sheetCell_.z & 1) == 1) / sqrt(1.0 + dot(st, st)) + r.z;
  let by: vec2f = (r.xy - st * r.z) / out_;
  let t: vec2f = by / (1.0 + st * (st + by));
  let turn: vec2f = t * (1.0 - t * t * (0.33333333 - 0.2 * t * t));
  let off: vec2f = abs(st + by);
  sheetEdge_ = 0.7 * world_.R_ * (1.0 - max(off.x, off.y));
  return from_.xy + world_.R_ * turn;
}

// The step from the frame's middle to a place on the sheet of the place read last, m: `sheetAt_`'s other way.
fn sheetTo_(p: vec2f) -> vec3f {
  let k: i32 = sheetCell_.z / 2;
  let from_: vec4f = lattices.sheetIn[k];
  let st: vec2f = from_.zw;
  let turn: vec2f = (p - from_.xy) / world_.R_;
  let t: vec2f = turn * (1.0 + turn * turn / 3.0);
  let by: vec2f = t * (1.0 + st * st) / (1.0 - st * t);
  let k0: f32 = 1.0 / sqrt(1.0 + dot(st, st));
  let k1: f32 = 1.0 / sqrt(1.0 + dot(st + by, st + by));
  let less: f32 = -(2.0 * dot(st, by) + dot(by, by)) * k0 * k0 * k1 * k1 / (k0 + k1);
  let r: vec3f = select(1.0, -1.0, (sheetCell_.z & 1) == 1) * world_.R_ * vec3f(by * k1 + st * less, less);
  return select(select(r, r.yzx, k == 1), r.zxy, k == 0);
}

const SHEET_X_: u32 = 374761393u;
const SHEET_Y_: u32 = 668265263u;
// Its face's and its net's own share of a cell's number, the same for all its cells; that number well stirred.
fn sheetNet_(salt: i32) -> u32 {
  return (u32(sheetCell_.z) * 2246822519u) ^ (u32(salt) * 1274126177u);
}
fn sheetStirred_(of_: u32) -> u32 {
  var h: u32 = of_;
  h = (h ^ (h >> 13u)) * 1103515245u;
  h = (h ^ (h >> 15u)) * 2654435769u;
  return h ^ (h >> 16u);
}
// Four numbers from 0 to 1 for a cell of one of its nets.
fn sheetFour_(c: vec2i, salt: i32) -> vec4f {
  let h: u32 = sheetStirred_(((u32(c.x) * SHEET_X_) ^ (u32(c.y) * SHEET_Y_)) ^ sheetNet_(salt));
  return vec4f(vec4u(h & 255u, (h >> 8u) & 255u, (h >> 16u) & 255u, h >> 24u)) / 255.0;
}

fn sheetTwo_(of_: u32) -> vec2f {
  let h: u32 = sheetStirred_(of_);
  return vec2f(vec2u(h & 255u, (h >> 8u) & 255u)) / 255.0;
}

// Two soft noises over it, 0 to 1, so many of their cells to the sheet's.
fn sheetSoft_(p: vec2f, n: i32, salt: i32) -> vec2f {
  let g: vec2f = p * (f32(n) / SHEET_);
  let o: vec2f = floor(g);
  let c: vec2i = sheetCell_.xy * n + vec2i(o);
  var f: vec2f = g - o;
  f = f * f * (3.0 - 2.0 * f);
  // (The first two numbers of its four corners' cells (`sheetFour_`), what they share worked out once: a cell on is its factor more.)
  let net: u32 = sheetNet_(salt);
  let x: vec2u = vec2u(u32(c.x) * SHEET_X_) + vec2u(0u, SHEET_X_);
  let y: vec2u = vec2u((u32(c.y) * SHEET_Y_) ^ net, (u32(c.y) * SHEET_Y_ + SHEET_Y_) ^ net);
  let a: vec2f = mix(sheetTwo_(x.x ^ y.x), sheetTwo_(x.y ^ y.x), f.x);
  let b: vec2f = mix(sheetTwo_(x.x ^ y.y), sheetTwo_(x.y ^ y.y), f.x);
  return mix(a, b, f.y);
}

// One over many of its cells, 0 to 1: a net of 1,024 m doubled so many times.
fn sheetBroad_(p: vec2f, doubled: i32, salt: i32) -> f32 {
  let many: f32 = f32(1 << u32(doubled));
  let c0: vec2i = vec2i(sheetCell_.x >> u32(doubled), sheetCell_.y >> u32(doubled));
  let g: vec2f = (vec2f(sheetCell_.xy - c0 * (1 << u32(doubled))) + p / SHEET_) / many;
  let o: vec2f = floor(g);
  let c: vec2i = c0 + vec2i(o);
  var f: vec2f = g - o;
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(sheetFour_(c, salt).x, sheetFour_(c + vec2i(1, 0), salt).x, f.x), mix(sheetFour_(c + vec2i(0, 1), salt).x, sheetFour_(c + vec2i(1, 1), salt).x, f.x), f.y);
}

// A field of patches over it, 0 to 1, so many of its cells to the sheet's: bent by a finer one and broken by a third. One soft noise alone goes over from cell to cell along its own net: a field of
// mounds ended at a line drawn with a ruler for 300 m (2026-12-26).
fn sheetField_(p: vec2f, n: i32, salt: i32) -> f32 {
  let bent: vec2f = p + 0.45 * SHEET_ / f32(n) * (sheetSoft_(p, 2 * n + 1, salt + 50) - 0.5);
  return 0.5 + 1.25 * (0.72 * sheetSoft_(bent, n, salt).x + 0.28 * sheetSoft_(p, 4 * n + 1, salt + 51).x - 0.5);
}
