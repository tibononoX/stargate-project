// Made from the game's shaders by tools/today/modules.mjs.
//! uses: craters, hash, lattice, made/blocks, made/cover, relief, world

fn rolled(over: f32) -> f32 {
  return bySea_(over, 600.0, 1000.0);
}

fn shored(over: f32, mid: f32, relief: f32, mean: f32) -> f32 {
  let own: f32 = relief - mean;
  let off: f32 = 0.04 * max(0.0, 1.0 - abs(over) / select(12.0, 40.0, over > 0.0)) * own;
  let o: f32 = over + off;
  let x: f32 = rolled(o) * mid + hilled(o) * select(own, relief, o > 0.0);
  let adds: f32 = off + select(x, -o - o * o / (4.0 * x), o > 0.0 && x < -0.5 * o);
  let h: f32 = over + adds;
  return adds + select((4.0 * h) / (1.0 - h), 0.8 * min(1.0, h / 0.06) * max(0.0, 1.0 - h / 40.0), h > 0.0);
}

// From a place's point on the sphere to the six round it (relief.ts ringOf: a true hexagon, from a basis that never folds), the way d there, m.
const HEX_: array<vec2f, 6> = array<vec2f, 6>(vec2f(1.00000000, 0.00000000), vec2f(0.50000000, 0.86602540), vec2f(-0.50000000, 0.86602540), vec2f(-1.00000000, 0.00000000), vec2f(-0.50000000, -0.86602540), vec2f(0.50000000, -0.86602540));

fn lowOf(about: f32, rugged: f32) -> f32 {
  return 0.6 * about - 20.0 - 60.0 * rugged;
}

fn bumped(over: f32) -> f32 {
  return bySea_(over, 40.0, 1000.0);
}

fn lattice_(i: i32, m: mat3x3f, q: vec3f, n: i32) -> f32 {
  let p: vec3f = lattices.within[i].xyz + m * q;
  let cell: vec3f = floor(p);
  let c: vec3i = lattices.cell[i].xyz + vec3i(cell);
  var f: vec3f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  var a: vec4f = vec4f(one3(c, n), one3(c + vec3i(1, 0, 0), n), one3(c + vec3i(0, 1, 0), n), one3(c + vec3i(1, 1, 0), n));
  let b: vec4f = vec4f(one3(c + vec3i(0, 0, 1), n), one3(c + vec3i(1, 0, 1), n), one3(c + vec3i(0, 1, 1), n), one3(c + vec3i(1, 1, 1), n));
  a = mix(a, b, f.z);
  return 0.5 + 1.16 * (mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y) - 0.5);
}

fn soft_(i: i32, m: mat3x3f, size: f32, q: vec3f, n: i32, px: f32) -> f32 {
  let k: f32 = lost(px, size);
  var t1_: f32;
  if (k >= 1.0) {
    t1_ = 0.5;
  } else {
    t1_ = mix(lattice_(i, m, q, n), 0.5, k);
  }
  return t1_;
}

// What its finest bumps rise and fall about, m.
const FINE_MEAN_: f32 = 2.0800000000000005;

// Its finest bumps, held by the slopes of the relief read last (reliefOf: relief.ts heldFine).
fn fineOf(q: vec3f, px: f32) -> f32 {
  let k: f32 = held_(slopes_);
  return FINE_MEAN_ + k * (26.0 * (soft_(0, R0_, 130.0, q, 1, px) - 0.5) + 9.0 * (soft_(1, R1_, 47.0, q, 2, px) - 0.5) + 1.3 * (soft_(2, R2_, 13.0, q, 3, px) - 0.5) + 0.12 * (soft_(3, R3_, 3.0, q, 4, px) - 0.5));
}

// Frost-cracked ground (relief.ts cracks, frostAt: the same): how far from the nearest crack, in cells; how far its cracks lower the land, m, by its year's
// mean and its summer at its map's height, lost as a piece grows too coarse to hold them.
fn edgeIn_(i: i32, m: mat3x3f, q: vec3f, salt: i32, bend: f32) -> f32 {
  var p: vec3f = lattices.within[i].xyz + m * q;
  if (bend > 0.0) {
    p += bend * (vec3f(lattice_(i, m, q, salt + 3), lattice_(i, m, q, salt + 4), lattice_(i, m, q, salt + 5)) - 0.5);
  }
  let cell: vec3f = floor(p);
  let c: vec3i = lattices.cell[i].xyz + vec3i(cell);
  let f: vec3f = p - cell;
  var d1: f32 = 9.0;
  var d2: f32 = 9.0;
  for (var k: i32 = 0; k < 27 + fr.u_zero; k++) {
    let o: vec3i = vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
    let a: vec3f = vec3f(o) + vec3f(one3(c + o, salt), one3(c + o, salt + 1), one3(c + o, salt + 2)) - f;
    let d: f32 = dot(a, a);
    if (d < d1) {
      d2 = d1;
      d1 = d;
    } else if (d < d2) {
      d2 = d;
    }
  }
  return sqrt(d2) - sqrt(d1);
}

fn cracks_(q: vec3f) -> f32 {
  return edgeIn_(14, R14_, q, 61, 0.0);
}

// Blanket peat's hags (relief.ts PEAT, peatAt: the same): how far its gullies lower the land, m, by its year's mean, its summer, its wets and its
// relief's slopes² (slopes_), lost as a piece grows too coarse to hold them.
fn peatOf(q: vec3f, px: f32, mean: f32, summer: f32, wets: f32, sq: f32) -> f32 {
  let k: f32 = smoothstep(1.5, 2.5, wets) * (1.0 - smoothstep(9.0, 12.0, summer)) * smoothstep(-3.0, -1.0, mean) * (1.0 - smoothstep(0.08, 0.25, sq));
  let gone: f32 = lost(px, 32.0);
  if (k <= 0.0 || gone >= 1.0) {
    return 0.0;
  }
  let w: f32 = 0.0625;
  return -1.6 * k * (1.0 - gone) * (1.0 - smoothstep(w * 0.55, w, edgeIn_(15, R15_, q, 64, 0.3)));
}

fn frostOf(q: vec3f, px: f32, mean: f32, summer: f32) -> f32 {
  let k: f32 = (1.0 - smoothstep(-6.0, -3.0, mean)) * smoothstep(-2.0, 0.0, summer);
  let gone: f32 = lost(px, 18.0);
  if (k <= 0.0 || gone >= 1.0) {
    return 0.0;
  }
  return -0.5 * k * (1.0 - gone) * (1.0 - smoothstep(0.0, 0.16666666666666666, cracks_(q)));
}

fn cratersOf(q: vec3f, up: vec3f, over: f32, px: f32) -> f32 {
  return cratersOf2(q, up, over, px, px, 7, false).x;
}

// How strewn with the blocks its fresh craters threw the ground is there, 0 to 1 (relief.ts craterBlocksAt: the same), on its old crust's age.
fn craterBlocks(q: vec3f, up: vec3f) -> f32 {
  if (world_.craterRule_.x <= 0.0 || world_.craterAges_.x <= 0.0) {
    return 0.0;
  }
  let age: f32 = world_.craterAges_.x;
  var most: f32 = 0.0;
  for (var l: i32 = 0; l < 7 + fr.u_zero; l++) {
    let i: i32 = 16 + l;
    let cellKm: f32 = SIZE_ALL_[i] / 1000.0;
    let hold: vec2f = cellsHold_(cellKm, age);
    if (hold.x <= 0.0) {
      continue;
    }
    let m: mat3x3f = R_ALL_[i];
    let p: vec3f = lattices.within[i].xyz + m * q;
    let u: vec3f = normalize(m * up);
    let cell: vec3f = floor(p);
    let c: vec3i = lattices.cell[i].xyz + vec3i(cell);
    let f: vec3f = p - cell;
    for (var k: i32 = 0; k < 27 + fr.u_zero; k++) {
      let o: vec3i = vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
      let at: vec3i = c + o;
      let young_: f32 = one3(at, 76 + world_.craterSalt_);
      if (young_ >= 0.30 || one3(at, 71 + world_.craterSalt_) >= hold.x) {
        continue;
      }
      let off: vec3f = f - vec3f(o) - vec3f(one3(at, 72 + world_.craterSalt_), one3(at, 73 + world_.craterSalt_), one3(at, 74 + world_.craterSalt_));
      let v: f32 = dot(off, u);
      if (abs(v) >= 0.5) {
        continue;
      }
      let across: f32 = length(off - v * u);
      if (across >= 1.0) {
        continue;
      }
      let wide_: f32 = widthOf_(cellKm, hold.y, one3(at, 75 + world_.craterSalt_));
      let share: f32 = min(0.30, seenYoung_(wide_, age));
      if (young_ >= share) {
        continue;
      }
      let s: f32 = across / (wide_ / cellKm / 2.0);
      most = max(most, (1.0 - young_ / share) * (1.0 - smoothstep(0.8, 2.2, s)));
    }
  }
  return most;
}

// The land the way d, x from the middle on the cube (the gate's land's frame; ab: the point it is, a patch's grid steps), m over the gate's ground less level_(), faded by a
// spacing px, its map read at a level: land.ts heightAt (groundAt's at the finest), its sea's surface where it is under it (globe.ts globeHeight).
// Where a place lies among its map's own land round it (relief.ts shapeFrom), by how far under the mean of the six heights round it its own is, and how far
// under the lowest of them (m): a valley's floor, a ridge (0 to 1), a closed hollow's depth (m).
fn shapeFrom(under: f32, hollow: f32) -> vec3f {
  return vec3f(smoothstep(30.0, 230.0, under), smoothstep(30.0, 230.0, -under), max(0.0, hollow));
}

fn ringFrame(d: vec3f) -> mat3x3f {
  let v: vec3f = select(vec3f(0.0, 0.0, 1.0), vec3f(1.0, 0.0, 0.0), abs(d.x) < 0.7);
  let a: vec3f = normalize(v - dot(v, d) * d);
  return mat3x3f(a, cross(d, a), d);
}

// (As far down as the sphere falls away over that far.)
fn ringStep(frame: mat3x3f, k: i32) -> vec3f {
  return 900.0 * (HEX_[k].x * frame[0] + HEX_[k].y * frame[1]) - 405000.0 / world_.R_ * frame[2];
}

fn floored(h: f32, floor_: f32) -> f32 {
  return h - 0.850 * floor_ * fineRise_;
}
