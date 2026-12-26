// What climbs a world's trees and hangs from them (the plant maker's slice 8, docs/plant-maker-plan/11-vines-and-lianas.md; `forms::climbers`): ropes and
// stems (mat 64), cards of leaves green all year (65) or gone with their host's (66), cards of strands, a beard's or a moss's (67), shelves of fungus
// (68). Every tree of a species and an age is one model: each rope and each string of leaves carries a number of its own, `k`, and a tree standing shows
// those over its own draw, so that no two are laden alike. Put in the made text by tools/today/lean.mjs.

// A tree's own draw, 0 to 1, by its turn and its size: the same as long as it stands.
fn climbDraw_(turn: f32, size: f32) -> f32 {
  return fract(sin(turn * 78.233 + size * 37.719) * 43758.5453);
}
// Whether a corner is of a climber its tree has not; of its stems and leaves the fewer the colder it stands, told in its turn by so many times sixteen whole ones
// (world/src/woods.rs `Standing::told`).
fn climbNot_(mat: i32, k: f32, turn: f32, size: f32) -> bool {
  let cold: f32 = f32(i32(max(turn, 0.0) / 100.530965) & 3) / 3.0;
  return mat >= 64 && (climbDraw_(turn, size) > k || (mat < 67 && cold > fract(7.31 * k)));
}

fn climbHash_(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}
// How wide a leaf is at `t` along it, a share of its length: a heart's, an oval's.
fn climbWide_(shape: i32, t: f32) -> f32 {
  if (t <= 0.0 || t >= 1.0) {
    return 0.0;
  }
  if (shape == 1) {
    return 0.46 * sqrt(min(1.0, 5.0 * t)) * pow(1.0 - t, 0.75);
  }
  return 0.27 * sin(3.14159 * pow(t, 0.8));
}
// Whether a point of a leaf's own ground (x along it, y across, shares of its length) is in it. An ivy's: three lobes, the middle one the longest.
fn climbIn_(shape: i32, p: vec2f) -> bool {
  if (shape == 0) {
    let y: f32 = abs(p.y);
    let q: vec2f = vec2f(p.x * 0.68 + y * 0.73, y * 0.68 - p.x * 0.73);
    return y < 0.3 * sin(3.14159 * clamp(p.x, 0.0, 1.0)) || (q.x > 0.0 && abs(q.y) < 0.2 * sin(3.14159 * clamp(q.x / 0.72, 0.0, 1.0)));
  }
  return abs(p.y) < climbWide_(shape, p.x);
}
// How far out a mat's leaves go one way from its middle, of its own reach: at a gate (`k` over 0.9), where they are heaped, all round alike; over the ground in lobes, each of a
// patch's its own (forms::climbers::creep::patch): round, a lone one lay there like a plate.
// (`lobes`: which ways they go, `climbLobes_`, the same for a whole mat.)
fn climbLobes_(k: f32) -> vec4f {
  let t: f32 = 40.0 * k;
  return vec4f(cos(t), sin(t), cos(2.3 * t), sin(2.3 * t));
}
fn climbRim_(p: vec2f, k: f32, lobes: vec4f) -> f32 {
  if (k > 0.9) {
    return 1.0;
  }
  let d: vec2f = p / max(length(p), 1e-4);
  let two: vec2f = vec2f(d.x * d.x - d.y * d.y, 2.0 * d.x * d.y);
  let three: vec2f = vec2f(d.x * two.x - d.y * two.y, d.x * two.y + d.y * two.x);
  return 0.8 + 0.2 * dot(two, lobes.xy) + 0.2 * dot(three, lobes.zw);
}
// A mat's (what creeps, forms::climbers::creep `Flat`): one low flat piece, its leaves all painted, from two dozen to some hundreds of them each its own way, their tips
// its rim; the dark of those under them between them. Its place says which kind of leaf (its row) and how many of them across
// it, so that a kind's leaves are as big on any mat (`LOTS`): under 0 along.
fn climbMat_(uv: vec2f, k_: f32, q: ptr<function, vec4f>) -> i32 {
  let lot: vec2f = round((uv + vec2f(1.5, 0.0)) / 2.5);
  let p: vec2f = uv + vec2f(1.5, 0.0) - 2.5 * lot;
  let shape: i32 = i32(lot.y) + 2;
  let many: f32 = select(select(12.0, 7.0, lot.x > -1.5), 4.0, lot.x > -0.5);
  let cell: vec2f = floor(many * p);
  let lobes: vec4f = climbLobes_(k_);
  var top: f32 = 0.0;
  var got: i32 = -1;
  for (var k: i32 = 0; k < 9; k++) {
    let c: vec2f = cell + vec2f(f32(k % 3), f32(k / 3)) - 1.0;
    let own: vec3f = vec3f(climbHash_(c + 17.3 * lot), climbHash_(c + 9.1 * lot + 31.7), climbHash_(c + 5.7 * lot + 63.1));
    let mid: vec2f = (c + 0.35 + 0.3 * own.xy) / many;
    // (Those within its rim, a ragged one; the later one over the others.)
    if (own.z < top || length(mid) > min(climbRim_(mid, k_, lobes) * (0.55 + select(0.24, 0.4, k_ < 0.9) * own.x), 0.98 - 1.07 / many)) {
      continue;
    }
    let a: f32 = atan2(mid.y, mid.x) + 2.4 * (own.y - 0.5);
    let way: vec2f = vec2f(cos(a), sin(a));
    let long_: f32 = (1.65 + 0.5 * own.x) / many;
    let d: vec2f = (p - mid) / long_;
    let l: vec2f = vec2f(dot(d, way) + 0.5, d.y * way.x - d.x * way.y);
    if (climbIn_(shape, l)) {
      top = own.z;
      got = 100 + i32(c.x) + 16 * i32(c.y);
      *q = vec4f(l.x, abs(l.y), select(1.0, -1.0, l.y < 0.0), a);
    }
  }
  return select(got, 20, got < 0 && length(p) < 0.56 * climbRim_(p, k_, lobes));
}
// Which leaf of its card a point is in, 0 to 8, 20 its stem, under 0 none; `q` its place in it, along and across, which side of its rib, how it is turned on its card. The card: 1 long, 0.35 to each side; its leaf's shape told
// by twos along it (forms::climbers `Leaf`): nine to a card, or one, a big leaf's sail or a rosette's strap.
fn climbLeaf_(uv: vec2f, k: f32, q: ptr<function, vec4f>) -> i32 {
  if (uv.x < -0.2) {
    return climbMat_(uv, k, q);
  }
  let shape: i32 = i32(floor(0.5 * uv.x + 0.02));
  let x: f32 = uv.x - 2.0 * f32(shape);
  *q = vec4f(x, abs(uv.y), select(1.0, -1.0, uv.y < 0.0), 0.0);
  if (shape == 4) {
    let wide: f32 = smoothstep(0.0, 0.35, x) * 0.55 + 0.45;
    return select(-1, 0, abs(uv.y) < wide * sqrt(max(0.0, 1.0 - pow(x, 3.0))));
  }
  let p: vec2f = vec2f(x, uv.y * 0.35);
  if (shape == 3) {
    // (A big leaf, its sides cut toward its rib as it is older: each card by its own place.)
    let half_: f32 = 0.35 * sqrt(min(1.0, 6.0 * x)) * pow(max(0.0, 1.0 - x), 0.6);
    let slit: f32 = abs(fract(6.0 * x - 2.4 * abs(p.y)) - 0.5);
    return select(-1, 0, abs(p.y) < half_ && !(slit < 0.07 && abs(p.y) > 0.45 * half_ && x > 0.2 && x < 0.86));
  }
  for (var i: i32 = 8; i >= 0; i--) {
    let own: f32 = climbHash_(vec2f(f32(i), 4.7));
    let side: f32 = select(-1.0, 1.0, i % 2 == 0);
    let foot: vec2f = vec2f(0.02 + 0.085 * f32(i), 0.0);
    let a: f32 = side * (0.95 - 0.055 * f32(i) + 0.4 * (own - 0.5));
    let long_: f32 = 0.33 * (0.8 + 0.35 * own);
    let d: vec2f = p - foot;
    let l: vec2f = vec2f(d.x * cos(a) + d.y * sin(a), d.y * cos(a) - d.x * sin(a)) / long_;
    // (Each on its stalk, a fifth of its length.)
    let in_: vec2f = vec2f((l.x - 0.18) / 0.82, l.y);
    if (climbIn_(shape, in_)) {
      *q = vec4f(in_.x, abs(in_.y), select(1.0, -1.0, in_.y < 0.0), a);
      return i;
    }
  }
  return select(-1, 20, abs(p.y) < 0.006 && x < 0.8);
}
// Whether a point of a card of strands is off them all: nine across it, each its own length, drawn thinner to its end and wavering.
fn climbStrands_(uv: vec2f) -> f32 {
  // (Its top rounded: no square corner hangs in the air beside its bough.)
  if (abs(uv.y) > sqrt(clamp(uv.x / 0.16, 0.0, 1.0))) {
    return -1.0;
  }
  let y: f32 = uv.y * 4.5 + 0.16 * sin(5.0 * uv.x + 9.0 * uv.y) + 0.1 * sin(17.0 * uv.x + 4.0 * uv.y);
  let i: f32 = floor(y);
  let own: f32 = climbHash_(vec2f(i, 9.1));
  let long_: f32 = (0.3 + 0.7 * own) * (1.0 - 0.55 * uv.y * uv.y);
  let thick: f32 = mix(1.15, 0.2, clamp(uv.x / long_, 0.0, 1.0)) * (0.7 + 0.3 * climbHash_(vec2f(i, floor(uv.x * 9.0))));
  return select(-1.0, own, uv.x < long_ && abs(fract(y) - 0.5) < 0.5 * thick);
}

// How near its strand's end a point of such a card is, 0 to 1: a little up it, the most at its tip (what glows of it by night: glowed_near).
fn climbTip_(uv: vec2f) -> f32 {
  let y: f32 = uv.y * 4.5 + 0.16 * sin(5.0 * uv.x + 9.0 * uv.y) + 0.1 * sin(17.0 * uv.x + 4.0 * uv.y);
  let own: f32 = climbHash_(vec2f(floor(y), 9.1));
  let to: f32 = clamp(uv.x / ((0.3 + 0.7 * own) * (1.0 - 0.55 * uv.y * uv.y)), 0.0, 1.0);
  return (0.05 * to + 0.95 * smoothstep(0.7, 0.94, to)) * (0.4 + 0.6 * climbHash_(vec2f(floor(y), 2.7)));
}

// Whether a point of a climber is cut out. `on`: how much of its host's leaves are on it now.
fn climbCut_(mat: i32, uv: vec2f, k: f32, on: f32) -> bool {
  if (mat == 65 || mat == 66) {
    var q: vec4f;
    let i: i32 = climbLeaf_(uv, k, &q);
    if (i == 20) {
      // (The dark between a mat's leaves goes with them, in crumbs; a card's stem stays.)
      return mat == 66 && uv.x < -0.2 && climbHash_(floor(30.0 * uv) + 41.0 * k) > on;
    }
    return i < 0 || (mat == 66 && fract(k * 517.3 + 0.618034 * f32(i)) > on);
  }
  return mat == 67 && climbStrands_(uv) < 0.0;
}
// The same in its host's pictures, one for all its trees: each leaf and each strand as often as its trees have it, the ropes and the shelves where half of
// them do.
fn climbCutFar_(mat: i32, uv: vec2f, k: f32, on: f32) -> bool {
  if (mat == 64 || mat == 68) {
    return k < 0.5;
  }
  if (climbCut_(mat, uv, k, on)) {
    return true;
  }
  if (mat == 67) {
    return fract(climbStrands_(uv) * 7.31 + k * 91.7) > k;
  }
  var q: vec4f;
  return fract(k * 977.1 + 0.618034 * f32(climbLeaf_(uv, k, &q))) > k;
}

// The year of what sheds on a tree, `year` its host's: an ivy's crimson while its host turns, whatever that turns to (as on the ground, forms::climbers::creep::season,
// whose crimson it leaves as it is); a twiner's as its host's.
fn climbYear_(mat: i32, uv: vec2f, year: vec3f) -> vec3f {
  let ivy: bool = mat == 66 && select(uv.x < 1.9, round(uv.y / 2.5) < -1.5, uv.x < -0.2);
  let turns: f32 = smoothstep(1.25, 1.8, year.x / max(year.y, 0.01)) * smoothstep(0.1, 0.2, year.y / max(year.x, 0.01));
  return select(year, mix(year, year.x * vec3f(0.7, 0.09, 0.25), turns), ivy);
}

// Its colour, `year`: what its host's leaves' colours are times now.
fn climbPaint_(mat: i32, uv: vec2f, colour: vec3f, k: f32, year: vec3f, foliage: ptr<function, f32>) -> vec3f {
  if (mat == 64) {
    // (A rope: fibres along it, winding; paler where it is worn.)
    let fibre: f32 = climbHash_(vec2f(floor(9.0 * uv.x + 2.5 * uv.y), floor(uv.y * 1.3 + 5.0 * uv.x)));
    return colour * (0.82 + 0.3 * fibre);
  }
  if (mat == 68) {
    // (A shelf: its zones from its heart to its pale rim, over; its pores' pale, under.)
    if (uv.y > 0.5) {
      return mix(colour, vec3f(0.72, 0.66, 0.54), 0.6);
    }
    let zone: f32 = 0.5 + 0.5 * sin(uv.x * uv.x * 15.0 + 9.0 * k);
    return mix(colour * mix(0.62, 1.12, zone), vec3f(0.78, 0.72, 0.6), smoothstep(0.88, 0.97, uv.x));
  }
  *foliage = 1.0;
  if (mat == 67) {
    return colour * (0.78 + 0.34 * climbHash_(vec2f(floor(uv.y * 4.5), 2.2))) * (0.86 + 0.22 * uv.x);
  }
  var q: vec4f;
  let i: i32 = climbLeaf_(uv, k, &q);
  if (i == 20) {
    // (The dark between a mat's leaves: less so in a patch over the ground, thin there, told by its own number, forms::climbers::creep::patch.)
    return colour * select(0.78, 0.5, k > 0.9) * select(vec3f(1.0), year, mat == 66 && uv.x < -0.2);
  }
  // (Each leaf a little lighter or darker, paler along its midrib.)
  let c: vec3f = colour * (0.8 + 0.3 * climbHash_(vec2f(f32(i), 3.0 + 40.0 * k)) + 0.1 * q.x + 0.16 * smoothstep(0.035, 0.0, q.y));
  return select(c, c * year, mat == 66);
}
