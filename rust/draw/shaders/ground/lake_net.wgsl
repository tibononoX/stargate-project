//! uses: bound, ground/clear, ground/cracks_near, ground/drift, lakeIce, made/nearWaterPaint

// A frozen lake's cracks as they are seen beyond a few steps and from the air (rust-plan/20, part 15, I8; the owner, 2026-12-25: "The further texture should still show coherent cracks but
// without parallax"): the same plates as near (ground/plates.wgsl), their seams and the walls under them laid flat, one step in the place of a walk; and long cracks along some of those seams,
// near as far. What a pixel is too wide for goes to its mean, never to nothing.
const SLAB_: f32 = 0.62;
const PLATE_: f32 = 2.7;

// A soft cloud, ragged: down to forms of some 2 cm, as many of them as can be seen.
fn fineIn_(p: vec2f, wide: f32, k: u32, px: f32) -> f32 {
  var sum: f32 = 0.0;
  var by: f32 = 0.448;
  var left: f32 = 1.0;
  var size: f32 = wide;
  for (var i: u32 = 0u; i < 5u; i++) {
    if (px > 0.5 * size) {
      break;
    }
    sum += by * mix(onDrift_(onSpun_(0.4 + 2.2 * f32(i)) * p / size, k + i), 0.5, smoothstep(size / 6.0, size / 2.0, px));
    left -= by;
    by *= 0.56;
    size *= 0.46;
  }
  return sum + 0.5 * left;
}
// A cell's number as ground/clear's `iceMixed_` has it, in two: the next cell's sum is one more of NEXT_X_ or NEXT_Y_ (whole products are slow on a card, and the nets ask some
// seventy cells a pixel).
const NEXT_X_: u32 = 374761393u;
const NEXT_Y_: u32 = 668265263u;
const NEXT_K_: u32 = 2246822519u;
fn cellSum_(c: vec2i, k: u32) -> u32 {
  let v: vec2u = vec2u(c + 1048576) * vec2u(NEXT_X_, NEXT_Y_);
  return v.x + v.y + k * NEXT_K_;
}
fn sumMixed_(s: u32) -> u32 {
  let e: u32 = (s ^ (s >> 13u)) * 1274126177u;
  return e ^ (e >> 16u);
}
// The middle of a plate, one to a cell; how much more room it takes than its neighbours.
fn plateOf_(c: vec2i, k: u32) -> vec3f { return plateBy_(vec2f(c), sumMixed_(cellSum_(c, k))); }
fn plateBy_(c: vec2f, e: u32) -> vec3f {
  let r: f32 = highOf_(e, 30011u);
  return vec3f(c + 0.5 + 0.8 * (vec2f(highOf_(e, 1u), highOf_(e, 40503u)) - 0.5), 0.42 * r * r);
}
// The one that place is of.
fn plateIn_(g: vec2f, salt: u32) -> vec2i {
  let by: vec2i = vec2i(floor(g));
  var a: vec2i = by;
  var best: f32 = 1e9;
  var row: u32 = cellSum_(by - 1, salt);
  for (var y: i32 = -1; y < 2; y++) {
    var sum: u32 = row;
    for (var x: i32 = -1; x < 2; x++) {
      let its: vec3f = plateBy_(vec2f(by + vec2i(x, y)), sumMixed_(sum));
      let off: f32 = dot(its.xy - g, its.xy - g) - its.z;
      if (off < best) {
        best = off;
        a = by + vec2i(x, y);
      }
      sum += NEXT_X_;
    }
    row += NEXT_Y_;
  }
  return a;
}
// A place among the small plates, in their cells: their seams run not quite straight.
fn platePlace_(p: vec2f, px: f32) -> vec2f {
  var at: vec2f = p + 0.09 * (vec2f(onDrift_(p / 0.8, 921u), onDrift_(p / 0.8, 922u)) - 0.5);
  // (Less than a pixel aside: not from the air.)
  if (px < 0.03) {
    at += (1.0 - smoothstep(0.01, 0.03, px)) * 0.014 * (vec2f(onDrift_(p / 0.09, 923u), onDrift_(p / 0.09, 924u)) - 0.5);
  }
  return at / PLATE_;
}
// How open the seams are there: along the whole net where the lake is cracked, here and there where it begins to be, not at all on smooth ice.
fn partedAt_(p: vec2f, px: f32) -> f32 { return smoothstep(0.36, 0.5, cloudIn_(p, 3.1, 977u, px) - 0.5 * (1.0 - lakeNet_.y)); }
// What the lake shows under its ice, through some two metres of water: dark where it is deep, blue and green where its bed comes near, in soft broad forms that slide under the ice as one
// goes; its mean the same as `lakeIceOf_` has it (lakeIce.wgsl).
fn underPlates_(bed: vec3f, p: vec2f, in_: vec3f, px: f32) -> vec3f {
  let at: vec2f = p + in_.xy * in_.z * 2.2;
  // (Calm from the air: its depths as broad as they are there, the small ones gone to their mean, or it would be spotted all over.)
  let calm: f32 = smoothstep(0.02, 0.10, px);
  var small: f32 = 0.5;
  if (calm < 1.0) {
    small = 0.62 * cloudIn_(at, 3.6, 985u, px) + 0.38 * cloudIn_(at, 0.9, 986u, px);
  }
  let broad: f32 = 0.5 + 0.55 * (onDrift_(onSpun_(1.1) * at / vec2f(74.0, 41.0), 989u) - 0.5);
  let deep: f32 = mix(smoothstep(0.30, 0.68, small), broad, calm);
  return bed * mix(vec3f(0.26, 0.40, 0.56), vec3f(1.02, 1.10, 1.02), deep);
}
// How much of a pixel `wide` across, its middle at x, lies between a and b.
fn overlap_(x: f32, a: f32, b: f32, wide: f32) -> f32 {
  return clamp((min(x + 0.5 * wide, b) - max(x - 0.5 * wide, a)) / wide, 0.0, 1.0);
}
// A pixel's width across a line whose side `m` is: long the way one looks, short across it. `low`: the sine of how steeply one looks down.
fn acrossPx_(m: vec2f, way: vec2f, low: f32, px: f32) -> f32 {
  return max(1.4 * px * length(vec2f(dot(m, way), low * (m.x * way.y - m.y * way.x))), 1e-3);
}
// The bends of a long crack: straight runs between corners.
fn kinks_(p: vec2f, k: u32) -> vec2f {
  let i: vec2f = floor(p);
  let t: vec2f = p - i;
  let c: vec2i = vec2i(i);
  let s: u32 = cellSum_(c, k);
  let a: u32 = sumMixed_(s);
  let b: u32 = sumMixed_(s + NEXT_X_);
  let d: u32 = sumMixed_(s + NEXT_Y_);
  let e: u32 = sumMixed_(s + NEXT_X_ + NEXT_Y_);
  return mix(mix(vec2f(highOf_(a, 1u), highOf_(a, 40503u)), vec2f(highOf_(b, 1u), highOf_(b, 40503u)), t.x), mix(vec2f(highOf_(d, 1u), highOf_(d, 40503u)), vec2f(highOf_(e, 1u), highOf_(e, 40503u)), t.x), t.y) - 0.5;
}

// The long cracks (the owner, 2026-12-25: "The cracks should ideally coincide with the parallax ones"): no lines of their own, but those seams of the small plates that lie between two plates
// of a wide net, every small plate being the one's or the other's by where its middle is. So they have the same walls as all seams, and turn at their corners. From so far that no small plate
// is seen, they go over, with no jump, to the wide net's own seams, which they keep to within a plate.
struct Sites_ {
  // (Its three nearest plates, in its cells, how much room each takes in z; their numbers; how far the seam between the two nearest is, m.)
  a: vec3f,
  b: vec3f,
  c: vec3f,
  ids: vec3u,
  off: f32,
  // (And how far the one between the nearest and the third.)
  off3: f32,
}
struct Long_ {
  // (How far the nearest is, m; half as wide as it is; the side it lies on.)
  off: f32,
  wide: f32,
  across: vec2f,
}
const LONG_A_: vec3f = vec3f(26.0, 0.05, 0.17);
const LONG_B_: vec3f = vec3f(130.0, 0.20, 0.52);
const SALT_A_: u32 = 1931u;
const SALT_B_: u32 = 2931u;
var<private> sitesA_: Sites_;
var<private> sitesB_: Sites_;
var<private> longA_: Long_ = Long_(1e9, 0.0, vec2f(1.0, 0.0));
var<private> longB_: Long_ = Long_(1e9, 0.0, vec2f(1.0, 0.0));
// Whether one of each net is near enough to run along a plate's seam here.
var<private> nearA_: bool = false;
var<private> nearB_: bool = false;

fn wideAt_(p: vec2f, cell: f32, salt: u32) -> vec2f { return p / cell + 0.11 * kinks_(onSpun_(0.6) * p / (0.27 * cell), salt + 1u); }
fn sitesAt_(p: vec2f, cell: f32, salt: u32) -> Sites_ {
  let g: vec2f = wideAt_(p, cell, salt);
  let by: vec2i = vec2i(floor(g));
  var s: Sites_;
  var far: vec3f = vec3f(1e9);
  let from_: u32 = cellSum_(by - 1, salt);
  for (var i: u32 = 0u; i < 9u; i++) {
    let sum: u32 = from_ + (i % 3u) * NEXT_X_ + (i / 3u) * NEXT_Y_;
    let its: vec3f = plateBy_(vec2f(by) + vec2f(f32(i % 3u), f32(i / 3u)) - 1.0, sumMixed_(sum));
    let d: f32 = dot(its.xy - g, its.xy - g) - its.z;
    if (d < far.x) {
      far = vec3f(d, far.xy);
      s.c = s.b;
      s.b = s.a;
      s.a = its;
      s.ids = vec3u(sum, s.ids.xy);
    } else if (d < far.y) {
      far = vec3f(far.x, d, far.y);
      s.c = s.b;
      s.b = its;
      s.ids = vec3u(s.ids.x, sum, s.ids.y);
    } else if (d < far.z) {
      far.z = d;
      s.c = its;
      s.ids.z = sum;
    }
  }
  s.ids = vec3u(sumMixed_(s.ids.x + 3u * NEXT_K_), sumMixed_(s.ids.y + 3u * NEXT_K_), sumMixed_(s.ids.z + 3u * NEXT_K_));
  s.off = cell * 0.5 * (far.y - far.x) / max(length(s.b.xy - s.a.xy), 0.05);
  s.off3 = cell * 0.5 * (far.z - far.x) / max(length(s.c.xy - s.a.xy), 0.05);
  return s;
}
// Whose a small plate is, its middle at p, m.
fn whose_(p: vec2f, s: Sites_, cell: f32, salt: u32) -> u32 {
  let g: vec2f = wideAt_(p, cell, salt);
  let d: vec3f = vec3f(dot(s.a.xy - g, s.a.xy - g) - s.a.z, dot(s.b.xy - g, s.b.xy - g) - s.b.z, dot(s.c.xy - g, s.c.xy - g) - s.c.z);
  return select(select(s.ids.z, s.ids.y, d.y <= d.z), s.ids.x, d.x <= d.y && d.x <= d.z);
}
// Half as wide as the crack between two of a wide net's plates is, m: none where that seam of it is whole.
fn wideOf_(a: u32, b: u32, half_: vec2f) -> f32 {
  if (a == b) {
    return 0.0;
  }
  let v: u32 = (a ^ b) * 2246822519u;
  let e: u32 = v ^ (v >> 15u);
  return mix(half_.x, half_.y, highOf_(e, 40503u)) * smoothstep(0.0, 0.4, lakeNet_.x) * smoothstep(0.0, 0.12, 0.35 + 0.45 * lakeNet_.x - highOf_(e, 1u));
}
// Whether the seam between two small plates, their middles at a and b, m, is one of a long crack's.
fn longSeam_(a: vec2f, b: vec2f) -> bool {
  if (nearA_ && wideOf_(whose_(a, sitesA_, LONG_A_.x, SALT_A_), whose_(b, sitesA_, LONG_A_.x, SALT_A_), LONG_A_.yz) > 0.01) {
    return true;
  }
  return nearB_ && wideOf_(whose_(a, sitesB_, LONG_B_.x, SALT_B_), whose_(b, sitesB_, LONG_B_.x, SALT_B_), LONG_B_.yz) > 0.01;
}
// Whether a long crack of a net may run by there: no small plate's seam is farther from the wide net's than a plate, and not all of those are open; round a corner of that net any of
// its three.
fn longBy_(s: Sites_, half_: vec2f, px: f32) -> bool {
  let by: f32 = 3.6 + 1.5 * min(px, 1.0);
  if (px >= 3.0 || s.off >= by) {
    return false;
  }
  return wideOf_(s.ids.x, s.ids.y, half_) > 0.01 || (s.off3 < by && max(wideOf_(s.ids.x, s.ids.z, half_), wideOf_(s.ids.y, s.ids.z, half_)) > 0.01);
}
// The wide nets there, before the small plates are looked through.
fn longFind_(p: vec2f, px: f32) {
  nearA_ = false;
  nearB_ = false;
  longA_ = Long_(1e9, 0.0, vec2f(1.0, 0.0));
  longB_ = longA_;
  if (lakeNet_.x <= 0.004) {
    return;
  }
  if (px < 0.8 * LONG_A_.x) {
    sitesA_ = sitesAt_(p, LONG_A_.x, SALT_A_);
    longA_ = Long_(sitesA_.off, wideOf_(sitesA_.ids.x, sitesA_.ids.y, LONG_A_.yz), normalize(sitesA_.b.xy - sitesA_.a.xy));
    nearA_ = longBy_(sitesA_, LONG_A_.yz, px);
  }
  if (px < 0.8 * LONG_B_.x) {
    sitesB_ = sitesAt_(p, LONG_B_.x, SALT_B_);
    longB_ = Long_(sitesB_.off, wideOf_(sitesB_.ids.x, sitesB_.ids.y, LONG_B_.yz), normalize(sitesB_.b.xy - sitesB_.a.xy));
    nearB_ = longBy_(sitesB_, LONG_B_.yz, px);
  }
}
// One net's nearest crack: along the plates' seams (`on`: how far one lies, its side), or as the net itself has it (`by`) where a pixel is wide.
fn longFrom_(by: Long_, on: Long_, first: bool, low: f32, px: f32) -> Long_ {
  // (From some 200 m up its small corners go, or it is a fringe; not far off on foot, where the plates beside it are seen.)
  let t: f32 = max(smoothstep(0.25, 1.1, px * sqrt(low)), smoothstep(1.5, 3.0, px));
  // (On which side of it: so that it slides from the one to the other, never seen twice.)
  let side: f32 = select(-1.0, 1.0, first);
  return Long_(abs(mix(side * min(on.off, 4.0), by.off, t)), mix(on.wide, by.wide, t), select(by.across, on.across, t < 0.5));
}

// The plates laid flat over `c`, what is seen under them: the walls as wide as they stand in the ice seen that way, the frost along the seams; and which of the seams are long cracks'.
// `to`: the way to the sun along the ground; `bare`: whether any of it is seen through the snow.
fn platesFlat_(c: vec3f, p: vec2f, in_: vec3f, low: f32, to: vec2f, bare: bool, px: f32) -> vec3f {
  let milky: vec3f = mix(c, vec3f(0.42, 0.70, 0.82), 0.08);
  let wall: vec3f = vec3f(0.42, 0.72, 0.83);
  let white: vec3f = vec3f(0.92, 0.96, 0.98);
  // (Their mean: some 0.74 m of seam to a square metre.)
  let mean: vec3f = mix(mix(milky, wall, 0.17 * in_.z * lakeNet_.y), white, 0.075 * lakeNet_.y);
  let far: f32 = smoothstep(1.1, 2.2, px);
  let long_: bool = nearA_ || nearB_;
  if (!long_ && (far >= 1.0 || lakeNet_.y <= 0.004 || !bare)) {
    return mean;
  }
  let g: vec2f = platePlace_(p, px);
  let a: vec2i = plateIn_(g, 931u);
  let by: vec2i = vec2i(floor(g));
  let mine: vec3f = plateOf_(a, 931u);
  let some: f32 = smoothstep(0.0, 0.3, lakeNet_.y);
  var parted: f32 = 0.0;
  if (bare && some > 0.0) {
    parted = partedAt_(p, px) * some;
  }
  // (How near a seam has to be for a long crack along it to be painted here; all of them while they go over to the wide net's own.)
  let reach: vec2f = select(vec2f(4.0), 2.0 * vec2f(LONG_A_.z, LONG_B_.z) + 1.5 * px, px < 0.25);
  var ownA: u32 = 0u;
  var ownB: u32 = 0u;
  if (nearA_) {
    ownA = whose_(PLATE_ * mine.xy, sitesA_, LONG_A_.x, SALT_A_);
  }
  if (nearB_) {
    ownB = whose_(PLATE_ * mine.xy, sitesB_, LONG_B_.x, SALT_B_);
  }
  var onA: Long_ = Long_(1e9, 0.0, vec2f(1.0, 0.0));
  var onB: Long_ = onA;
  var least: f32 = 1e9;
  var across: vec2f = vec2f(1.0, 0.0);
  var other: vec2i = a;
  var met: f32 = 0.0;
  var lit: f32 = 0.5;
  let from_: u32 = cellSum_(by - 1, 931u);
  for (var i: i32 = 0; i < 9; i++) {
    let k: vec2i = by + vec2i(i % 3 - 1, i / 3 - 1);
    if (all(k == a)) {
      continue;
    }
    let its: vec3f = plateBy_(vec2f(k), sumMixed_(from_ + u32(i % 3) * NEXT_X_ + u32(i / 3) * NEXT_Y_));
    let apart: f32 = length(its.xy - mine.xy);
    let m: vec2f = (its.xy - mine.xy) / apart;
    let off: f32 = PLATE_ * (0.5 * (apart + (mine.z - its.z) / apart) - dot(g - mine.xy, m));
    if (off < least) {
      least = off;
      across = m;
      other = k;
    }
    // (The wall one sees is the far side's of the plate one looks into; a pixel over the seam holds some of it too.)
    let meets: f32 = dot(in_.xy, m);
    let wall_: f32 = overlap_(select(-off, off, meets > 0.0), 0.0, SLAB_ * in_.z * abs(meets), acrossPx_(m, in_.xy, low, px));
    let hidden: bool = wall_ <= 0.0 || !bare;
    var open_: f32 = parted;
    if (nearA_ && !(hidden && off > reach.x)) {
      let wide: f32 = wideOf_(ownA, whose_(PLATE_ * its.xy, sitesA_, LONG_A_.x, SALT_A_), LONG_A_.yz);
      if (wide > 0.01) {
        open_ = 1.0;
        if (off < onA.off) {
          onA = Long_(off, wide, m);
        }
      }
    }
    if (nearB_ && !(hidden && off > reach.y)) {
      let wide: f32 = wideOf_(ownB, whose_(PLATE_ * its.xy, sitesB_, LONG_B_.x, SALT_B_), LONG_B_.yz);
      if (wide > 0.01) {
        open_ = 1.0;
        if (off < onB.off) {
          onB = Long_(off, wide, m);
        }
      }
    }
    let here: f32 = open_ * wall_;
    if (here > met) {
      met = here;
      lit = 0.5 - 0.5 * dot(m, to) * sign(meets);
    }
  }
  if (nearA_) {
    longA_ = longFrom_(longA_, onA, ownA == sitesA_.ids.x, low, px);
  }
  if (nearB_) {
    longB_ = longFrom_(longB_, onB, ownB == sitesB_.ids.x, low, px);
  }
  let r: f32 = f32((iceMixed_(a, 932u) ^ iceMixed_(other, 932u)) % 9973u) / 9973.0;
  let half_: f32 = 0.026 + 0.056 * r * r;
  var seen: vec3f = mix(milky, mix(vec3f(0.27, 0.58, 0.72), vec3f(0.62, 0.84, 0.91), lit), 0.60 * met);
  seen = mix(seen, white, overlap_(least, -half_, half_, acrossPx_(across, in_.xy, low, px)) * (0.12 * some + 0.88 * parted));
  return mix(seen, mean, far);
}

// How much of the pixel is a long crack's frost, how much the ice frozen again between a wide one's two lips.
fn longCrack_(p: vec2f, its: Long_, net: vec3f, salt: u32, way: vec2f, low: f32, px: f32) -> vec2f {
  let left: f32 = 1.0 - smoothstep(0.35 * net.x, 0.8 * net.x, px);
  if (left <= 0.0 || its.wide <= 0.004 || its.off > 2.0 * its.wide + 1.5 * px) {
    return vec2f(0.0);
  }
  // (Ragged near, wide here and narrow there.)
  let ragged: f32 = its.wide * (0.35 + 0.75 * onDrift_(p / (9.0 * net.z), salt + 5u) + 0.55 * onDrift_(p / (2.6 * net.z), salt + 6u) + 0.9 * (fineIn_(p, 0.5 * net.z, salt + 4u, px) - 0.5));
  let over: f32 = acrossPx_(its.across, way, low, px);
  // (Thinner than a pixel, up to twice as wide, or it would be lost too soon from the air.)
  let edge: f32 = max(ragged, min(0.4 * over, 2.2 * ragged));
  let all_: f32 = overlap_(its.off, -edge, edge, over);
  let again: f32 = overlap_(its.off, -0.3 * edge, 0.3 * edge, over) * smoothstep(0.24, 0.40, edge);
  return left * vec2f(max(all_ - again, 0.0), again);
}
// The long cracks over all of it, its snow too, where `platesFlat_` found them: heaped along each, blue where one froze again. How much of the pixel is theirs, in `lakeFrost_`.
var<private> lakeFrost_: f32 = 0.0;
fn longCracks_(c: vec3f, p: vec2f, in_: vec3f, low: f32, snow: f32, px: f32) -> vec3f {
  lakeFrost_ = 0.0;
  let met: vec2f = max(longCrack_(p, longA_, LONG_A_, SALT_A_, in_.xy, low, px), longCrack_(p, longB_, LONG_B_, SALT_B_, in_.xy, low, px));
  if (met.x + met.y <= 0.002) {
    return c;
  }
  // (On snow, a heap of it with ice in it: bluer than the snow, or it would not be seen.)
  let milk: f32 = smoothstep(0.32, 0.62, fineIn_(p, 0.34, 1941u, px));
  let frost: vec3f = mix(vec3f(0.55, 0.79, 0.88), vec3f(0.94, 0.97, 0.98), mix(milk, 0.3 * milk, snow));
  lakeFrost_ = clamp(met.x + 0.4 * met.y, 0.0, 1.0);
  return mix(mix(c, frost, 0.92 * met.x), vec3f(0.16, 0.42, 0.52), 0.8 * met.y);
}

// A lake's ice in the place of its mean (made/nearWaterPaint.wgsl): over what its water shows of its bed its plates, its snow, its long cracks, all flat. Near, ice_deep.wgsl sees into it.
fn lakeFlat_(c: vec3f, p: vec2f, rel: vec3f, px: f32) -> vec3f {
  if (lakeK_ <= 0.004) {
    return c;
  }
  let in_: vec3f = wayIn_(rel);
  let low: f32 = clamp(-rel.y / max(length(rel), 1e-3), 0.02, 1.0);
  let to: vec2f = fr.u_sunTo.xz / max(length(fr.u_sunTo.xz), 1e-3);
  longFind_(p, px);
  let bare: bool = lakeSnow_ < 0.99;
  var seen: vec3f = underIce_;
  if (bare) {
    seen = underPlates_(underIce_, p, in_, px);
  }
  seen = mix(platesFlat_(seen, p, in_, low, to, bare, px), fr.u_snow * 0.97, lakeSnow_);
  let snow: f32 = lakeSnow_;
  seen = longCracks_(seen, p, in_, low, snow, px);
  // (Its mean is in `c` already, where some of the pixel is no lake's too.)
  let was: vec3f = lakeIceOf_(underIce_, snow);
  lakeSnow_ = max(snow, lakeFrost_);
  return max(c + lakeK_ * (seen - was), vec3f(0.0));
}
