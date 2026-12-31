//! uses: hash, lattice, sums, world

fn crater_(s: f32, deep: f32, rim: f32, complex: bool) -> f32 {
  if (s >= 2.0) {
    return 0.0;
  }
  if (s >= 1.0) {
    return rim * exp_(-9.0 * (s - 1.0) * (s - 1.0));
  }
  if (!complex) {
    return deep * (s * s - 1.0) + rim * pow_(s, 6.0);
  }
  let t: f32 = clamp((s - 0.55) / 0.45, 0.0, 1.0);
  return -deep + (deep + rim) * t * t * (3.0 - 2.0 * t) + 0.3 * deep * exp_(-(s / 0.12) * (s / 0.12));
}

fn craterSeen_(s: f32, deep: f32, rim: f32, complex: bool, gone: f32) -> f32 {
  let v: vec2f = select(vec2f(-1.5707965, 2.9904889), vec2f(-1.9051561, 3.4279560), complex);
  let b: f32 = select((1.0 - s * s / 4.0) * (1.0 - s * s / 4.0), 0.0, s >= 2.0);
  let held: f32 = (deep * v.x + rim * v.y) / 4.1887902 * b;
  var t1_: f32;
  if (gone <= 0.0) {
    t1_ = crater_(s, deep, rim, complex);
  } else {
    t1_ = mix(crater_(s, deep, rim, complex), held, min(gone, 1.0));
  }
  return t1_;
}

fn craters1km_(age: f32) -> f32 {
  return 5.44e-14 * (exp_(6.93 * age) - 1.0) + 8.38e-4 * age;
}

fn cratersOver_(d: f32, age: f32, rate: f32) -> f32 {
  let n: f32 = craters1km_(age) * rate;
  return min(0.08 / (d * d), select(n / (d * d * d), n / (d * d), d >= 1.0));
}

fn effAge_(d: f32, age: f32) -> f32 {
  return select(age, min(age, d / world_.craterRule_.z), world_.craterRule_.z > 0.0);
}

fn airLets_(d: f32) -> f32 {
  let t: f32 = clamp((d - 0.5 * world_.craterRule_.y) / (1.5 * world_.craterRule_.y), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}

fn seenOver_(d: f32, age: f32) -> f32 {
  var t1_: f32;
  if (world_.craterRule_.x <= 0.0 || age <= 0.0) {
    t1_ = 0.0;
  } else {
    t1_ = cratersOver_(d, effAge_(d, age), world_.craterRule_.x) * airLets_(d);
  }
  return t1_;
}

fn seenYoung_(d: f32, age: f32) -> f32 {
  if (world_.craterRule_.x <= 0.0 || age <= 0.0) {
    return 0.0;
  }
  let a: f32 = effAge_(d, age);
  let young: f32 = 8.38e-4 * min(1.0, a) * world_.craterRule_.x * select(1.0 / (d * d * d), 1.0 / (d * d), d >= 1.0);
  return min(1.0, young / max(1e-30, cratersOver_(d, a, world_.craterRule_.x)));
}

// The two ages its ground may have there, and how much of the second there is: its plains', its old high ground's; under its sea its floor's alone.
// (Each age's craters are laid whole, then the one ground turns into the other. By one age between the two, told where a place lies and not where a crater does, a crater was there on one
// side of a line of height and not on the other: it ended in a wall 1,770 m high, for 30 km along a moon's great crater, ticket 290. Over so much height as the land is high.)
fn groundAges_(over: f32) -> vec3f {
  if (over < 0.0) {
    return vec3f(world_.craterAges_.w, 0.0, 0.0);
  }
  if (world_.craterAges_.x == world_.craterAges_.y) {
    return vec3f(world_.craterAges_.y, 0.0, 0.0);
  }
  let by: f32 = max(200.0, 0.06 * world_.craterAges_.z);
  return vec3f(world_.craterAges_.yx, smoothstep(world_.craterAges_.z - by, world_.craterAges_.z + by, over));
}

fn cellsHold_(cellKm: f32, age: f32) -> vec2f {
  let lo: f32 = seenOver_(0.20 * cellKm, age);
  let hi: f32 = seenOver_(0.80 * cellKm, age);
  return vec2f(clamp(max(0.0, lo - hi) * cellKm * cellKm, 0.0, 1.0), select(2.0, log_(lo / hi) / 1.3862944, hi > 0.0 && lo > hi));
}

fn widthOf_(cellKm: f32, slope: f32, u: f32) -> f32 {
  let k: f32 = max(0.3, slope);
  return 0.20 * cellKm * pow_(1.0 - u * (1.0 - pow_(4.0, -k)), -1.0 / k);
}

fn wornOf_(u: f32) -> f32 {
  return 0.3 + 0.7 * (1.0 - u) * (1.0 - u);
}

// A small moon's craters from so wide on (km) are its map's (world/src/map/rock.rs CRATERS_FROM: 0.07 of its sphere's radius), none of its lattices'; a
// world's, none so wide.
fn widest_() -> f32 {
  return select(1.0e9, 0.07 * world_.R_ / 1000.0, world_.R_ < 300000.0);
}

fn levelWhole_(cellKm: f32, px: f32) -> bool {
  return px <= 11.0000 * cellKm;
}

fn levelGone_(cellKm: f32, px: f32) -> bool {
  return px >= 160.0000 * cellKm;
}

fn depthsOf_(widthKm: f32, worn: f32) -> vec3f {
  let c: f32 = world_.craterComplex_;
  let k: f32 = 1000.0 * widthKm * worn * select(1.0, 0.70, world_.craterRule_.w > 0.5) * select(1.0, pow_(c / widthKm, 0.70), widthKm > c);
  let old: f32 = clamp((1.0 - worn) / 0.7, 0.0, 1.0);
  let ghost: f32 = select(0.0, old * smoothstep(10.0, 100.0, widthKm), world_.craterRule_.w > 0.5);
  return vec3f(0.200 * k * (1.0 - world_.craterFill_ * old) * (1.0 - 0.90 * ghost), 0.036 * k * (1.0 - 0.70 * ghost), select(0.0, 1.0, widthKm > c));
}

fn levelMean_(cellKm: f32, hold: vec2f, age: f32) -> f32 {
  if (hold.x <= 0.0) {
    return 0.0;
  }
  var v: f32 = 0.0;
  for (var i: i32 = 0; i < 5; i++) {
    let width: f32 = widthOf_(cellKm, hold.y, 0.1 + 0.2 * f32(i));
    if (width >= widest_()) {
      continue;
    }
    let young: f32 = seenYoung_(width, age);
    let d: vec3f = depthsOf_(width, young + (1.0 - young) * 0.53333333);
    let vol: vec2f = select(vec2f(-1.5707965, 2.9904889), vec2f(-1.9051561, 3.4279560), d.z > 0.5);
    v += (d.x * vol.x + d.y * vol.y) * (500.0 * width) * (500.0 * width);
  }
  return hold.x / (cellKm * cellKm * 1e6) * v / 5.0;
}

// Whether nothing in the cell `o` cells off comes within `far` of the place (f: where it is in its own cell) and within half a cell of its ground (u: its way up, slab: half
// how far a cell goes along it): told before any of the cell's numbers is drawn, for most of the 27 about a place.
fn cellPast_(f: vec3f, o: vec3f, u: vec3f, slab: f32, far: f32) -> bool {
  let out_: vec3f = max(max(o - f, f - o - 1.0), vec3f(0.0));
  return dot(out_, out_) >= far * far || abs(dot(f - o - 0.5, u)) >= slab + 0.501;
}

fn cratersAged2_(q: vec3f, up: vec3f, age: f32, px: f32, px2: f32, levels: i32, differ: bool) -> vec2f {
  if (world_.craterRule_.x <= 0.0) {
    return vec2f(0.0);
  }
  var h: vec2f = vec2f(0.0);
  for (var l: i32 = 0; l < levels + lattices.zero; l++) {
    let i: i32 = 16 + l;
    let cellKm: f32 = SIZE_ALL_[i] / 1000.0;
    if (0.20 * cellKm >= widest_()) {
      continue;
    }
    let goneA: bool = levelGone_(cellKm, px);
    let goneB: bool = levelGone_(cellKm, px2);
    if (differ && ((goneA && goneB) || (levelWhole_(cellKm, px) && levelWhole_(cellKm, px2)))) {
      continue;
    }
    let hold: vec2f = cellsHold_(cellKm, age);
    if (hold.x <= 0.0) {
      continue;
    }
    var t1_: f32;
    if (goneA || goneB) {
      t1_ = levelMean_(cellKm, hold, age);
    } else {
      t1_ = 0.0;
    }
    let mean: f32 = t1_;
    if (goneA && goneB) {
      h += vec2f(mean);
      continue;
    }
    let m: mat3x3f = R_ALL_[i];
    let p: vec3f = lattices.within[i].xyz + m * q;
    let u: vec3f = normalize(m * up);
    let cell: vec3f = floor(p);
    let c: vec3i = lattices.cell[i].xyz + vec3i(cell);
    let f: vec3f = p - cell;
    let slab: f32 = 0.5 * (abs(u.x) + abs(u.y) + abs(u.z));
    var sum: vec2f = vec2f(0.0);
    for (var k: i32 = 0; k < 27 + lattices.zero; k++) {
      let o: vec3i = vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
      // (A crater is no wider than 0.8 of its cell, and gone past its width: sqrt(0.8 * 0.8 + 0.5 * 0.5).)
      if (cellPast_(f, vec3f(o), u, slab, 0.9444)) {
        continue;
      }
      let at: vec3i = c + o;
      if (one3(at, 71 + world_.craterSalt_) >= hold.x) {
        continue;
      }
      let off: vec3f = f - vec3f(o) - vec3f(one3(at, 72 + world_.craterSalt_), one3(at, 73 + world_.craterSalt_), one3(at, 74 + world_.craterSalt_));
      let v: f32 = dot(off, u);
      if (abs(v) >= 0.5) {
        continue;
      }
      let width: f32 = widthOf_(cellKm, hold.y, one3(at, 75 + world_.craterSalt_));
      if (width >= widest_()) {
        continue;
      }
      let s: f32 = length(off - v * u) / (width / cellKm / 2.0);
      if (s >= 2.0) {
        continue;
      }
      var t2_: f32;
      if (one3(at, 76 + world_.craterSalt_) < seenYoung_(width, age)) {
        t2_ = 1.0;
      } else {
        t2_ = wornOf_(one3(at, 77 + world_.craterSalt_));
      }
      let worn: f32 = t2_;
      let dr: vec3f = depthsOf_(width, worn);
      let complex: bool = dr.z > 0.5;
      var t3_: f32;
      if (goneA) {
        t3_ = 0.0;
      } else {
        t3_ = craterSeen_(s, dr.x, dr.y, complex, lost(px, 250.0 * width));
      }
      var t4_: f32;
      if (goneB) {
        t4_ = 0.0;
      } else {
        t4_ = craterSeen_(s, dr.x, dr.y, complex, lost(px2, 250.0 * width));
      }
      sum += vec2f(t3_, t4_);
    }
    h += sum + vec2f(select(0.0, mean, goneA), select(0.0, mean, goneB));
  }
  return h;
}

fn cratersOf2(q: vec3f, up: vec3f, over: f32, px: f32, px2: f32, levels: i32, differ: bool) -> vec2f {
  let ages: vec3f = groundAges_(over);
  var h: vec2f = vec2f(0.0);
  for (var a: i32 = 0; a < 2 + lattices.zero; a++) {
    let age: f32 = select(ages.x, ages.y, a == 1);
    let by: f32 = select(1.0 - ages.z, ages.z, a == 1);
    if (age <= 0.0 || by <= 0.0) {
      continue;
    }
    h += by * cratersAged2_(q, up, age, px, px2, levels, differ);
  }
  return h;
}

fn cratersAged6_(q: vec3f, ex: vec3f, ez: vec3f, e: f32, up: vec3f, age: f32, px: f32, px2: f32, hs: ptr<function, array<vec2f, 3>>) {
  if (world_.craterRule_.x <= 0.0) {
    return;
  }
  for (var l: i32 = 0; l < 7 + lattices.zero; l++) {
    let i: i32 = 16 + l;
    let cellKm: f32 = SIZE_ALL_[i] / 1000.0;
    if (0.20 * cellKm >= widest_()) {
      continue;
    }
    let goneA: bool = levelGone_(cellKm, px);
    let goneB: bool = levelGone_(cellKm, px2);
    if ((goneA && goneB) || (levelWhole_(cellKm, px) && levelWhole_(cellKm, px2))) {
      continue;
    }
    let hold: vec2f = cellsHold_(cellKm, age);
    if (hold.x <= 0.0) {
      continue;
    }
    var t1_: f32;
    if (goneA || goneB) {
      t1_ = levelMean_(cellKm, hold, age);
    } else {
      t1_ = 0.0;
    }
    let mean: f32 = t1_;
    let m: mat3x3f = R_ALL_[i];
    let u: vec3f = normalize(m * up);
    let step_: f32 = e / SIZE_ALL_[i];
    let once_: bool = step_ <= 0.2;
    let far_: f32 = 0.9433981132056604 + select(0.0, step_, once_) + 0.001;
    for (var b: i32 = 0; b < select(3, 1, once_) + lattices.zero; b++) {
      let p: vec3f = lattices.within[i].xyz + m * select(select(q + ez, q + ex, b == 1), q, b == 0);
      let cell: vec3f = floor(p);
      let c: vec3i = lattices.cell[i].xyz + vec3i(cell);
      let f: vec3f = p - cell;
      for (var k: i32 = 0; k < 27 + lattices.zero; k++) {
        let o: vec3i = vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
        let out_: vec3f = max(max(vec3f(o) - f, f - vec3f(o) - 1.0), vec3f(0.0));
        if (dot(out_, out_) >= far_ * far_) {
          continue;
        }
        let at: vec3i = c + o;
        if (one3(at, 71 + world_.craterSalt_) >= hold.x) {
          continue;
        }
        let mid: vec3f = f - vec3f(o) - vec3f(one3(at, 72 + world_.craterSalt_), one3(at, 73 + world_.craterSalt_), one3(at, 74 + world_.craterSalt_));
        if (dot(mid, mid) >= far_ * far_) {
          continue;
        }
        let width: f32 = widthOf_(cellKm, hold.y, one3(at, 75 + world_.craterSalt_));
        if (width >= widest_()) {
          continue;
        }
        var t2_: f32;
        if (one3(at, 76 + world_.craterSalt_) < seenYoung_(width, age)) {
          t2_ = 1.0;
        } else {
          t2_ = wornOf_(one3(at, 77 + world_.craterSalt_));
        }
        let worn: f32 = t2_;
        let dr: vec3f = depthsOf_(width, worn);
        let lost_: vec2f = vec2f(lost(px, 250.0 * width), lost(px2, 250.0 * width));
        for (var t: i32 = select(b, 0, once_); t < select(b + 1, 3, once_) + lattices.zero; t++) {
          let off: vec3f = select(mid, mid + m * select(ez, ex, t == 1), once_ && t > 0);
          let v: f32 = dot(off, u);
          if (abs(v) >= 0.5) {
            continue;
          }
          let s: f32 = length(off - v * u) / (width / cellKm / 2.0);
          if (s >= 2.0) {
            continue;
          }
          var t3_: f32;
          if (goneA) {
            t3_ = 0.0;
          } else {
            t3_ = craterSeen_(s, dr.x, dr.y, dr.z > 0.5, lost_.x);
          }
          var t4_: f32;
          if (goneB) {
            t4_ = 0.0;
          } else {
            t4_ = craterSeen_(s, dr.x, dr.y, dr.z > 0.5, lost_.y);
          }
          (*hs)[t] += vec2f(t3_, t4_);
        }
      }
    }
    for (var t: i32 = 0; t < 3; t++) {
      (*hs)[t] += vec2f(select(0.0, mean, goneA), select(0.0, mean, goneB));
    }
  }
}

fn cratersOf6(q: vec3f, ex: vec3f, ez: vec3f, e: f32, up: vec3f, over: f32, px: f32, px2: f32, hs: ptr<function, array<vec2f, 3>>) {
  let ages: vec3f = groundAges_(over);
  for (var a: i32 = 0; a < 2 + lattices.zero; a++) {
    let age: f32 = select(ages.x, ages.y, a == 1);
    let by: f32 = select(1.0 - ages.z, ages.z, a == 1);
    if (age <= 0.0 || by <= 0.0) {
      continue;
    }
    var aged: array<vec2f, 3>;
    aged[0] = vec2f(0.0);
    aged[1] = vec2f(0.0);
    aged[2] = vec2f(0.0);
    cratersAged6_(q, ex, ez, e, up, age, px, px2, &aged);
    (*hs)[0] += by * aged[0];
    (*hs)[1] += by * aged[1];
    (*hs)[2] += by * aged[2];
  }
}

fn freshAged_(q: vec3f, up: vec3f, age: f32, px: f32) -> f32 {
  if (world_.craterRule_.x <= 0.0) {
    return 0.0;
  }
  var bright: f32 = 0.0;
  for (var l: i32 = 0; l < 4 + lattices.zero; l++) {
    let i: i32 = 16 + l;
    let cellKm: f32 = SIZE_ALL_[i] / 1000.0;
    if (0.20 * cellKm >= widest_()) {
      continue;
    }
    if (px >= 1000.0 * 0.8 * cellKm) {
      break;
    }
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
    let slab: f32 = 0.5 * (abs(u.x) + abs(u.y) + abs(u.z));
    for (var k: i32 = 0; k < 27 + lattices.zero; k++) {
      let o: vec3i = vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
      // (Its rays go no further than a cell: sqrt(1 + 0.5 * 0.5).)
      if (cellPast_(f, vec3f(o), u, slab, 1.1191)) {
        continue;
      }
      let at: vec3i = c + o;
      // (Its youth first, the draw most cells fail: none young past so many.)
      let young_: f32 = one3(at, 76 + world_.craterSalt_);
      if (young_ >= 0.30 || one3(at, 71 + world_.craterSalt_) >= hold.x) {
        continue;
      }
      let off: vec3f = f - vec3f(o) - vec3f(one3(at, 72 + world_.craterSalt_), one3(at, 73 + world_.craterSalt_), one3(at, 74 + world_.craterSalt_));
      let v: f32 = dot(off, u);
      if (abs(v) >= 0.5) {
        continue;
      }
      let flat_: vec3f = off - v * u;
      let d: f32 = length(flat_);
      if (d >= 1.0) {
        continue;
      }
      let wide_: f32 = widthOf_(cellKm, hold.y, one3(at, 75 + world_.craterSalt_));
      if (wide_ >= widest_()) {
        continue;
      }
      let share: f32 = min(0.30, seenYoung_(wide_, age));
      if (young_ >= share) {
        continue;
      }
      // (How young among the young: 1 just made, 0 as old as RAYS_LAST.)
      let youth: f32 = 1.0 - young_ / share;
      let r: f32 = wide_ / cellKm / 2.0;
      let s: f32 = d / r;
      bright = max(bright, youth * (1.0 - smoothstep(0.8, 2.2, s)));
      // (Its rays, in the ground's plane round it.)
      let t1: vec3f = normalize(cross(u, vec3f(one3(at, 100 + world_.craterSalt_), one3(at, 101 + world_.craterSalt_), one3(at, 102 + world_.craterSalt_)) - 0.5));
      let t2: vec3f = cross(u, t1);
      let a: f32 = atan2_(dot(flat_, t2), dot(flat_, t1));
      let far: f32 = min(1.0 / r, 9.0);
      var rays_: f32 = 0.0;
      for (var n: i32 = 0; n < 7 + lattices.zero; n++) {
        let hx: f32 = one3(at, 103 + 2 * n + world_.craterSalt_);
        let hy: f32 = one3(at, 104 + 2 * n + world_.craterSalt_);
        var da: f32 = a - 6.2831853 * hx;
        da -= 6.2831853 * floor(da / 6.2831853 + 0.5);
        if (abs(da) > 1.5) {
          continue;
        }
        let side: f32 = s * sin_(abs(da));
        let reach: f32 = min(3.0 + 6.0 * hy, far);
        rays_ = max(rays_, exp_(-side * side / (0.06 + 0.03 * s)) * (1.0 - smoothstep(0.3 * reach, reach, s)) * smoothstep(1.0, 1.8, s));
      }
      bright = max(bright, 0.8 * youth * rays_ * (1.0 - smoothstep(0.7, 1.0, d)));
    }
  }
  return bright;
}

fn craterFresh(q: vec3f, up: vec3f, over: f32, px: f32) -> f32 {
  let ages: vec3f = groundAges_(over);
  var bright: f32 = 0.0;
  for (var a: i32 = 0; a < 2 + lattices.zero; a++) {
    let age: f32 = select(ages.x, ages.y, a == 1);
    let by: f32 = select(1.0 - ages.z, ages.z, a == 1);
    if (age <= 0.0 || by <= 0.0) {
      continue;
    }
    bright += by * freshAged_(q, up, age, px);
  }
  return bright;
}
