//! uses: hash, iceCracks, lattice, made/blocks

// Ice broken open, as a pixel sees it (rust-plan/20-the-ground, part 15, I6 and I7; the owner, 2026-12-25, of the first ones: "Improve them first"). The land's triangles are some
// 2.4 m wide and more: of them alone a wall was flat panels, a crack's lips a row of teeth. So each pixel follows its own way on from them: into a wall as far as its blocks stand
// back, and down into a crack by that crack's own outline (iceCracks.wgsl), to the wall it meets there. What it meets is told for the light and the paint after: where it is, which
// way it faces, how deep, how much of the sun comes to it.

// A block of broken ice: how far its face stands back, 0 to 1; how that face leans, a slope each way; its middle, m; how far the place is from the next one, m; the way out of the
// side of it that is nearest.
struct IceBlock_ { id: vec3i, back: f32, leans: vec3f, mid: vec3f, gap: f32, side: vec3f }
// What a pixel meets: how far on from its triangle's own place, m, in the eye's axes; its way out; how deep under its ground, m; how much of the sun comes to it, 0 to 1; whether
// it is broken ice at all, or its level ground again.
struct Broke_ { by: vec3f, n: vec3f, down: f32, sun: f32, ice: bool }

// Three numbers of a cell's own, 0 to 1. `cell_`: its products (`iceBlock_`: whole products are slow on a card, and a wall's pixel asks two hundred cells).
fn iceThree_(cell_: u32, n: i32) -> vec3f {
  var h: u32 = cell_ ^ (u32(n) * 1274126177u);
  h = (h ^ (h >> 13u)) * 1103515245u;
  h = (h ^ (h >> 16u)) * 2246822519u;
  h = h ^ (h >> 15u);
  return vec3f(f32(h & 1023u), f32((h >> 10u) & 1023u), f32((h >> 20u) & 1023u)) / 1023.0;
}
// The block a place `at` is in (m, up its second), of those so wide and so high: upright, each turned by itself, no two alike.
fn iceBlock_(at: vec3f, wide: f32, high: f32, n: i32) -> IceBlock_ {
  let size: vec3f = vec3f(wide, high, wide);
  let p: vec3f = at / size;
  let from_: vec3f = floor(p - 0.5);
  let first: vec3i = vec3i(from_);
  let low_: vec3u = vec3u(u32(first.x) * 374761393u, u32(first.y) * 668265263u, u32(first.z) * 2246822519u);
  let high_: vec3u = low_ + vec3u(374761393u, 668265263u, 2246822519u);
  var least: f32 = 9.0;
  var next_: f32 = 9.0;
  var who: vec3i = vec3i(0);
  var by: vec3f = vec3f(0.0);
  var a: vec3f = vec3f(0.0);
  var b: vec3f = vec3f(0.0);
  for (var k: i32 = 0; k < 8; k++) {
    let on_: vec3<bool> = vec3<bool>((k & 1) != 0, (k & 2) != 0, (k & 4) != 0);
    let cell: vec3f = from_ + select(vec3f(0.0), vec3f(1.0), on_);
    let its: vec3u = select(low_, high_, on_);
    let one: vec3f = iceThree_((its.x ^ its.y) ^ its.z, n);
    let two: vec3f = iceThree_((its.x ^ its.y) ^ its.z, n + 1);
    let o: vec3f = p - cell - 0.5 - 0.62 * (one - 0.5);
    let t: f32 = 1.3 * (two.x - 0.5);
    let k_: f32 = 1.0 / sqrt(1.0 + t * t);
    let d: vec3f = vec3f(k_ * (o.x + t * o.z), o.y + 0.3 * (one.x - 0.5) * o.x, k_ * (o.z - t * o.x));
    let far: f32 = max(max(abs(d.x), abs(d.z)), abs(d.y)) + 0.2 * two.z;
    if (far < least) {
      next_ = least;
      least = far;
      who = vec3i(cell);
      by = d;
      a = one;
      b = two;
    } else if (far < next_) {
      next_ = far;
    }
  }
  let t: f32 = 1.3 * (b.x - 0.5);
  var side: vec3f = vec3f(0.0, sign(by.y), 0.0);
  if (abs(by.x) > max(abs(by.y), abs(by.z))) {
    side = sign(by.x) * normalize(vec3f(1.0, 0.0, t));
  } else if (abs(by.z) > abs(by.y)) {
    side = sign(by.z) * normalize(vec3f(-t, 0.0, 1.0));
  }
  return IceBlock_(who, b.y, (vec3f(b.z, a.x, b.x) - 0.5) * vec3f(0.8, 0.3, 0.8), (vec3f(who) + 0.5 + 0.62 * (a - 0.5)) * size, 0.5 * (next_ - least) * wide, side);
}
const BLOCK_WIDE_: f32 = 4.6;
const BLOCK_HIGH_: f32 = 8.0;
const CHIP_WIDE_: f32 = 1.5;
const CHIP_HIGH_: f32 = 2.6;
fn iceBig_(at: vec3f) -> IceBlock_ { return iceBlock_(at, BLOCK_WIDE_, BLOCK_HIGH_, 6081); }
fn iceChip_(at: vec3f) -> IceBlock_ { return iceBlock_(at, CHIP_WIDE_, CHIP_HIGH_, 6083); }
// How far a block's face stands back there, m, of `most`: most of them little, a few far.
fn iceBack_(b: IceBlock_, at: vec3f, most: f32) -> f32 {
  return clamp(most * b.back * b.back + dot(b.leans, at - b.mid) * min(1.0, 0.6 * most), 0.0, most);
}

// On from a place `at` of a wall that faces `out_`, the way `way`: its blocks, each its own flat face, set back by `most` m at the most, their sides seen between them; the smaller
// broken off them by how each leans alone. `sun`: the way to it; `px`: a pixel there, m.
fn iceWallMet_(at: vec3f, way: vec3f, out_: vec3f, most: f32, sun: vec3f, px: f32) -> Broke_ {
  let into: f32 = max(-dot(way, out_), 0.2);
  let left_: f32 = most * (1.0 - lost(px, BLOCK_WIDE_));
  let step_: f32 = left_ / (6.0 * into);
  var b: IceBlock_ = iceBig_(at);
  var t: f32 = 0.0;
  var n: vec3f = out_;
  if (left_ > 0.02) {
    var was: vec3i = b.id;
    for (var i: i32 = 0; i < 7; i++) {
      let here: vec3f = at + way * t;
      if (i > 0) {
        b = iceBig_(here);
      }
      if (t * into >= iceBack_(b, here, left_)) {
        if (i > 0 && any(b.id != was)) {
          // (In by its side: where that is, more nearly.)
          var lo: f32 = t - step_;
          var hi: f32 = t;
          for (var j: i32 = 0; j < 4; j++) {
            let mid: f32 = 0.5 * (lo + hi);
            let c: IceBlock_ = iceBig_(at + way * mid);
            if (any(c.id != b.id)) {
              lo = mid;
            } else {
              hi = mid;
              b = c;
            }
          }
          t = hi;
          // (By how far in it met it, never yes or no: hatched in fine lines where the two were as near as the steps to it.)
          let past: f32 = select(0.0, smoothstep(0.03, 0.16, t * into - iceBack_(b, at + way * t, left_)), dot(b.side, way) < 0.0);
          n = normalize(mix(normalize(out_ + b.leans), b.side, past));
        } else {
          let lean: f32 = min(1.0, 0.6 * left_);
          t = clamp((left_ * b.back * b.back + lean * dot(b.leans, at - b.mid)) / max(into - lean * dot(b.leans, way), 0.1), max(0.0, t - step_), t);
          n = normalize(out_ + b.leans);
        }
        break;
      }
      was = b.id;
      t += step_;
    }
  }
  let there: vec3f = at + way * t;
  // (Its smaller pieces, and their edges.)
  let near: f32 = 1.0 - lost(px, CHIP_WIDE_);
  if (near > 0.02) {
    let c: IceBlock_ = iceChip_(there + 0.4 * n);
    n = normalize(n + near * (0.95 * c.leans + 0.35 * (c.back - 0.5) * c.side * (1.0 - smoothstep(0.0, 0.22, c.gap))));
  }
  // (What stands before it on its way to the sun.)
  var open_: f32 = 1.0;
  let rise: f32 = dot(sun, out_);
  if (left_ > 0.02 && dot(n, sun) > 0.0) {
    let deep: f32 = t * into;
    for (var i: i32 = 0; i < 2; i++) {
      let l: f32 = select(2.0, 0.7, i == 0);
      let q: vec3f = there + sun * l;
      let s: f32 = deep - l * rise;
      if (s > 0.0) {
        open_ *= 1.0 - smoothstep(0.0, 0.25, s - iceBack_(iceBig_(q), q, left_) - 0.04);
      }
    }
  }
  return Broke_(way * t, n, 0.8 * t * into, open_, true);
}

// How far inside its wall a place is, m (under 0: in the open crack), so far along it, across it and down, narrower the deeper; how fast that changes along it; its side; how deep
// its floor is there, m. `deep`: that floor's where it is deepest.
var<private> riftHalf_: f32 = 0.0;
fn riftIn_(a: Rift_, along: f32, aside: f32, down: f32, deep: f32) -> vec4f {
  riftHalf_ = 0.0;
  let s: f32 = riftEnds_(a, along);
  if (a.is_ <= 0.0 || s >= 0.999) {
    return vec4f(9.0, 0.0, 1.0, 0.0);
  }
  let lip: vec4f = riftLip_(a, s, along, aside);
  let floor_: f32 = deep * (1.0 - smoothstep(0.55, 1.0, s));
  let in_: f32 = 0.55 * lip.w * min(1.0, down / max(floor_, 0.5));
  riftHalf_ = lip.w - in_;
  return vec4f(lip.x + in_, lip.y, lip.z, floor_);
}
// One crack as a pixel's way crosses it: the crack; the ways across it and along it, in the eye's axes; its place across it and along it where the way is `t` 0; how fast the way
// goes across it and along it; how deep its floor is where that is deepest, m.
struct Crossed_ { a: Rift_, x: vec3f, y: vec3f, from_: vec2f, goes: vec2f, whole: f32 }
fn crossed_(a: Rift_, way: vec3f, whole: f32) -> Crossed_ {
  let x: vec3f = (transpose(R0_) * a.across * OPENS_) * fr.u_eyeFrame;
  let y: vec3f = (transpose(R0_) * a.ahead * OPENS_) * fr.u_eyeFrame;
  return Crossed_(a, x, y, vec2f(dot(a.off, a.across), dot(a.off, a.ahead)), vec2f(dot(way, x), dot(way, y)), whole);
}
// The same so far on along its way, so deep: riftIn_; .w how far on it may go and meet no wall of it.
struct Within_ { e: vec4f, free: f32 }
fn within_(c: Crossed_, t: f32, down: f32, fall: f32) -> Within_ {
  let e: vec4f = riftIn_(c.a, c.from_.y + t * c.goes.y, c.from_.x + t * c.goes.x, down, c.whole);
  let rate: f32 = abs(c.goes.x) + 0.5 * abs(c.goes.y) + 0.6 * c.a.wide / max(c.whole, 1.0) * fall + 0.02;
  // (Off the wall it goes away from, as far as the other.)
  let off: bool = e.z * c.goes.x < -0.9 * abs(c.goes.y);
  return Within_(e, max(-e.x, select(0.0, 2.0 * riftHalf_ + e.x, off)) / rate);
}
// How deep a crack's floor is where that is deepest, m, by what is told of it at a place: no deeper than it may be (told a few metres of near its end, it was some twenty times that).
fn riftWhole_(a: Rift_, deep: f32) -> f32 {
  return min(deep / max(0.05, 1.0 - smoothstep(0.55, 1.0, riftEnds_(a, dot(a.off, a.ahead)))), max(a.tall, 0.5));
}
// Which of two that meet the way goes by, `down` m deep: the other, or the first. Where one is open still the way goes on, the other's floor or wall there or not: the land has the
// deepest of the two. Where neither is, the nearer whose floor is not over it: a shallow one's hung over the open deep one, a shelf of nothing.
fn riftOther_(first: Within_, other: Within_, down: f32) -> bool {
  let opens: vec2<bool> = vec2<bool>(first.e.x < -0.015 && down < first.e.w - 0.02, other.e.x < -0.015 && down < other.e.w - 0.02);
  let over_: vec2<bool> = vec2<bool>(first.e.w < down - 0.1, other.e.w < down - 0.1);
  if (opens.x || opens.y) {
    return opens.y && (!opens.x || other.free > first.free);
  }
  if (over_.x != over_.y) {
    return over_.x;
  }
  return other.e.x < first.e.x;
}
// How much of the sun comes in over their lips to what lies `down` m deep, `by` from where the way began: from one side to the other of it, softer the farther.
fn riftSunned_(one: Crossed_, two: Crossed_, by: vec3f, down: f32, lean: vec2f, sun: vec3f) -> f32 {
  let climbs: f32 = sun.y + dot(lean, sun.xz);
  if (climbs <= 0.01) {
    return 0.0;
  }
  let l: f32 = down / climbs;
  let up_: vec3f = by + sun * l;
  var out_: f32 = riftIn_(one.a, one.from_.y + dot(up_, one.y), one.from_.x + dot(up_, one.x), 0.0, 1.0).x;
  if (two.a.is_ > 0.0) {
    out_ = min(out_, riftIn_(two.a, two.from_.y + dot(up_, two.y), two.from_.x + dot(up_, two.x), 0.0, 1.0).x);
  }
  return 1.0 - smoothstep(-0.05 - 0.012 * l, 0.03, out_);
}
// The crack a pixel looks into. `q`, `up`, `steep`: the place of its triangle, as the lattice and as `riftShare_` have it; `at`: the same on the chart, m, its height its second;
// `way`: from the eye, `far` m; `top`: the way out of its ground; `low`: how far the triangle hangs under that ground there, m; `deep`: how deep the crack is; `own`: that triangle's
// way out; `sun`: the way to it; `wide`: a pixel's, a slope.
fn riftMet_(q: vec3f, up: vec3f, steep: f32, at: vec3f, way: vec3f, far: f32, top: vec3f, low: f32, deep: f32, own: vec3f, sun: vec3f, wide: f32) -> Broke_ {
  let lean: vec2f = top.xz / max(top.y, 0.2);
  // (How fast it goes down under its ground; where it went under it, back along its way.)
  let fall: f32 = -(way.y + dot(lean, way.xz));
  var start: f32 = 0.0;
  if (low > 0.0) {
    start = -low / max(fall, 1e-4);
  }
  let from_in: bool = fall < 0.002 || -start > far - 0.15;
  start = select(start, 0.0, from_in);
  // (Its slope here is not to a hair the one its land was cut by: a crack that land has was none for the pixel, and its triangles were seen as they are. One it has not is let in
  // as rarely.)
  let share: f32 = min(1.0, riftShare_(q, steep) + 0.12);
  let p: vec3f = lattices.within[0].xyz + R0_ * q;
  let u: vec3f = normalize(R0_ * up);
  let cell: vec3f = floor(p);
  let c: vec3i = lattices.cell[0].xyz + vec3i(cell);
  // (The one it goes down in, or the nearest; and the next, which may run into it.)
  var a: Rift_ = Rift_(c, vec3f(0.0), vec3f(0.0), vec3f(0.0), 1.0, 0.0, 0.0, 9.0, 0.0);
  var b: Rift_ = a;
  var best: f32 = 1e9;
  var next_: f32 = 1e9;
  for (var k: i32 = 0; k < 27; k++) {
    let one: Rift_ = riftOf_(c, vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1), p - cell, u, share);
    if (one.is_ <= 0.0 || abs(one.high) >= 1.0) {
      continue;
    }
    let of_: Crossed_ = crossed_(one, way, 1.0);
    let e: f32 = riftIn_(one, of_.from_.y + start * of_.goes.y, of_.from_.x + start * of_.goes.x, 0.0, 1.0).x;
    if (e < best) {
      next_ = best;
      b = a;
      best = e;
      a = one;
    } else if (e < next_) {
      next_ = e;
      b = one;
    }
  }
  if (!from_in && best >= 0.0) {
    return Broke_(way * start, top, 0.0, 1.0, false);
  }
  if (best > 8.0) {
    return Broke_(vec3f(0.0), own, 0.0, 1.0, false);
  }
  // (Its floor's depth where that is deepest, by what is told of it so far along.)
  let one: Crossed_ = crossed_(a, way, riftWhole_(a, max(deep, low)));
  b.is_ = select(0.0, b.is_, next_ < 14.0);
  let two: Crossed_ = crossed_(b, way, riftWhole_(b, max(deep, low)));
  var t: f32 = start;
  var down: f32 = low;
  var n: vec3f = own;
  var onFloor: bool = false;
  var in_: Crossed_ = one;
  if (!from_in) {
    var e: vec4f = vec4f(0.0);
    for (var i: i32 = 0; i < 14; i++) {
      down = (t - start) * fall;
      let first: Within_ = within_(one, t, down, fall);
      var on: Within_ = first;
      in_ = one;
      if (b.is_ > 0.0) {
        let other: Within_ = within_(two, t, down, fall);
        if (riftOther_(first, other, down)) {
          on = other;
          in_ = two;
        }
      }
      e = on.e;
      if (e.x >= -0.015 && i > 0) {
        break;
      }
      if (down >= e.w - 0.02 && e.x < -0.015) {
        onFloor = true;
        break;
      }
      t += min(max(on.free, 0.03), max(0.8 * (e.w - down) / fall, 0.02));
    }
    n = normalize(-e.z * in_.x - e.y * in_.y + (0.55 * in_.a.wide / max(e.w, 1.0)) * top);
  }
  let near: f32 = max(far + t, 0.1);
  if (onFloor) {
    n = top;
  }
  var met: Broke_ = Broke_(vec3f(0.0), n, 0.0, 1.0, true);
  if (!onFloor && n.y < 0.9) {
    met = iceWallMet_(at + way * t, way, n, 0.25 + 0.75 * smoothstep(0.5, 3.0, down), sun, near * wide / max(-dot(n, way), 0.3));
  }
  let by: vec3f = way * t + met.by;
  down = max(0.0, low - by.y - dot(lean, by.xz));
  let open_: f32 = riftSunned_(one, two, by, down, lean, sun);
  // (As dark as one so wide is so deep.)
  return Broke_(by, met.n, down * clamp(4.2 / in_.a.wide, 0.7, 1.7), open_ * met.sun, true);
}
