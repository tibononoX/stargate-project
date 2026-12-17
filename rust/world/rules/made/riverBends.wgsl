// Made from the game's shaders by tools/today/modules.mjs.
//! uses: lattice, made/blocks, made/pieces, made/relief, made/rivers, sums, world

const BEND_LAT_: array<i32, 6> = array<i32, 6>(11, 12, 13, 0, 1, 2);

const BEND_BY_: array<f32, 6> = array<f32, 6>(0.1, 0.2, 0.22, 0.14, 0.1, 0.06);

const THREAD_LAT_: array<i32, 6> = array<i32, 6>(0, 13, 12, 11, 9, 8);

fn bendsAt(q: vec3f) -> vec2f {
  var by: vec2f = vec2f(0.0);
  for (var k: i32 = 0; k < 6 + fr.u_zero; k++) {
    let i: i32 = BEND_LAT_[k];
    by += 2.0 * BEND_BY_[k] * SIZE_ALL_[i] * (vec2f(lattice_(i, R_ALL_[i], q, 2130 + 2 * k), lattice_(i, R_ALL_[i], q, 2131 + 2 * k)) - 0.5);
  }
  let at: vec2f = vec2f(fr.u_base[axis_].yz) + local_ + 0.5;
  let in_: vec2f = min(at, 24576.0 - at);
  return by * smoothstep(0.0, 6.0, min(in_.x, in_.y)) / (1.5707963267948966 * world_.R_ / 24576.0);
}

fn threadsOf(q: vec3f, w: Water_) -> vec2f {
  var wide: f32 = 0.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    wide = max(wide, w.r[i].y * min(1.0, 4.0 * abs(w.threads[i])));
  }
  if (wide <= 0.0) {
    return vec2f(0.0);
  }
  let size: f32 = clamp(10.0 * wide, 130.013, 8999.1);
  var k: i32 = 0;
  for (var j: i32 = 1; j < 5 + fr.u_zero; j++) {
    if (SIZE_ALL_[THREAD_LAT_[j]] < size) {
      k = j;
    }
  }
  let a: f32 = SIZE_ALL_[THREAD_LAT_[k]];
  let by: f32 = log_(size / a) / log_(SIZE_ALL_[THREAD_LAT_[k + 1]] / a);
  var v: vec2f = vec2f(0.0);
  for (var j: i32 = 0; j < 2 + fr.u_zero; j++) {
    var i: i32 = THREAD_LAT_[k + j];
    v += select(by, 1.0 - by, j == 0) * vec2f(lattice_(i, R_ALL_[i], q, 2110 + 2 * (k + j)), lattice_(i, R_ALL_[i], q, 2111 + 2 * (k + j)));
  }
  v = clamp(1.9 * (2.0 * v - 1.0), vec2f(-1.0), vec2f(1.0));
  return v * (1.5 - 0.5 * v * v);
}
