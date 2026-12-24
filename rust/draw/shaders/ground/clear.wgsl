//! uses: ground/drift, made/groundPaint

// Clear ice, seen into (rust-plan/20, part 15; the owner's pictures, 2026-12-24): turquoise, darker where it is deep and nothing in it gives the light back,
// clouds of fine bubbles at two depths, and cracks that stand in it, kinked and forked. A crack is a wall going straight down from its line on top, some 0.5 to 2 m: one sees it
// through the ice, hanging like a curtain on one's own side of that line, and it swings under it as one walks ("the cracks ... are going down in the ground
// and should have some kind [of] parallax effect to them"). Where the way one looks meets each wall is worked out, never marched.

// What is met on the way down: how white the lines on top are; what the walls give back and how much of it; the light left past them all.
struct Into_ {
  line: f32,
  back: vec3f,
  sum: f32,
  left: f32,
}
fn highOf_(e: u32, by: u32) -> f32 { return f32((e * by) >> 16u) / 65536.0; }
// A cell's number, and one more of it: a few products each, not gMixed's nine (drift.wgsl onStep_).
fn iceMixed_(c: vec2i, k: u32) -> u32 {
  let v: vec2u = vec2u(c + 1048576) * vec2u(374761393u, 668265263u);
  var e: u32 = v.x + v.y + k * 2246822519u;
  e = (e ^ (e >> 13u)) * 1274126177u;
  return e ^ (e >> 16u);
}
fn iceAgain_(e: u32, k: u32) -> u32 {
  let m: u32 = ((e + k) ^ (e >> 15u)) * 2246822519u;
  return (m ^ (m >> 13u)) * 3266489917u;
}
// A noise along a line, 0 to 1.
fn alongIt_(x: f32, k: u32) -> f32 {
  let i: f32 = floor(x);
  let t: f32 = x - i;
  let e: u32 = u32(i32(i)) * 374761393u + k * 2246822519u;
  return mix(onStep_(e), onStep_(e + 374761393u), t * t * (3.0 - 2.0 * t));
}
// A broken line: straight runs between corners set unevenly, some one apart; -0.5 to 0.5.
fn cornerIn_(i: i32, k: u32) -> vec2f {
  var e: u32 = u32(i) * 668265263u + k * 2246822519u;
  e = (e ^ (e >> 13u)) * 1274126177u;
  e ^= e >> 16u;
  return vec2f(f32(i) + 0.7 * (f32(e & 0xffffu) / 65536.0 - 0.5), f32(e >> 16u) / 65536.0 - 0.5);
}
fn brokenIn_(x: f32, k: u32) -> f32 {
  // (The nearest corner, then the one on the other side of `x`: two are worked out, never three.)
  let i: i32 = i32(round(x));
  let a: vec2f = cornerIn_(i, k);
  let b: vec2f = cornerIn_(i + select(1, -1, x < a.x), k);
  return mix(a.y, b.y, clamp((x - a.x) / (b.x - a.x), 0.0, 1.0));
}
// How far a crack strays from straight, `u` m along it: long straight runs with sudden kinks, those kinked in their turn, down to a few cm ("the crack lines
// themselves needs to look like cracks, not just curved lines"). 0.139 of `long_` at most (STRAYS_). `sizes`: how many of its four sizes of kinks.
const STRAYS_: f32 = 0.139;
fn strays_(u: f32, long_: f32, k: u32, px: f32, sizes: u32) -> f32 {
  var sum: f32 = 0.0;
  var size: f32 = 0.55 * long_;
  var by: f32 = 0.17 * long_;
  for (var i: u32 = 0u; i < sizes; i++) {
    if (size < max(2.0 * px, 0.02)) {
      break;
    }
    sum += by * brokenIn_(u / size, k + i);
    size *= 0.33;
    by *= 0.4;
  }
  return sum;
}
// One crack: from `from_` to `long_` m along it (a fork begins at 0, where it leaves its own); how deep it goes; half its line's width; how much its wall
// shows; how much the sun is on it.
struct Crack_ {
  from_: f32,
  long_: f32,
  deep: f32,
  thick: f32,
  much: f32,
  lit: f32,
  k: u32,
}
fn thins_(u: f32, q: Crack_) -> f32 { return select(1.0 - select(u, abs(u), q.from_ < 0.0) / q.long_, 0.0, u < q.from_); }
fn hairOf_(off: f32, half_: f32, px: f32) -> f32 { return (1.0 - smoothstep(0.5 * half_, half_ + 0.9 * px, off)) * min(1.0, 1.9 * half_ / max(px, 1e-4)); }
// Its line on top, `off` m beside it: its width jumps from run to run; here and there it parts in two strands that meet again; chips are knocked off it.
fn lineOf_(at: vec2f, off: f32, steep: f32, left: f32, q: Crack_, px: f32) -> f32 {
  let run: f32 = highOf_(iceMixed_(vec2i(i32(floor(at.x / 0.09 + 0.5 * brokenIn_(at.x / 0.03, q.k + 21u))), 1), q.k + 20u), 1u);
  let half_: f32 = q.thick * sqrt(left) * (0.3 + 1.5 * run * run + 0.5 * alongIt_(at.x / 0.02, q.k + 22u));
  var c: f32 = hairOf_(abs(off) / steep, half_, px);
  let apart: f32 = 0.024 * smoothstep(0.02, 0.5, brokenIn_(at.x / 0.55, q.k + 23u)) * min(1.0, 3.0 * left) * (1.1 + 1.2 * brokenIn_(at.x / 0.05, q.k + 24u));
  if (apart > 0.002) {
    c = max(c, max(0.8 * hairOf_(abs(off - apart) / steep, 0.5 * half_, px), select(0.0, 0.07, off * (off - apart) < 0.0)));
  }
  // (Turned from its line, or their sides ran along it as small squares'; no farther from it than crackIn_ draws it.)
  let chip: f32 = smoothstep(0.62, 0.74, onDrift_(onSpun_(0.6) * at / 0.022, q.k + 26u)) * (1.0 - smoothstep(0.0, min(5.0 * half_ + 0.006, 0.08 / steep), abs(off) / steep));
  return max(c, 0.75 * chip * (1.0 - smoothstep(0.004, 0.012, px))) * (0.6 + 0.4 * run);
}
// How far from a place one's sight passes: `to`, the place from where it begins; `run`, how far it runs, and which way.
fn aside_(to: vec2f, run: vec2f) -> f32 { return length(to - run * clamp(dot(to, run) / max(dot(run, run), 1e-6), 0.0, 1.0)); }
// `at`: where one looks at the top, along the crack and beside it; `way`: how far one's sight goes along it and across it for each metre it runs.
fn crackIn_(at: vec2f, way: vec2f, slant: f32, q: Crack_, px: f32, o: ptr<function, Into_>) {
  let far: f32 = q.deep * slant;
  // (Let go unless one's sight comes as near its straight line as it can stray, and to line or wall between its ends: most are.)
  let to: vec2f = at + way * far;
  let band: f32 = select(2.0, 1.0, q.from_ < 0.0) * STRAYS_ * q.long_ + 0.08 + 2.0 * px;
  if (min(at.y, to.y) > band || max(at.y, to.y) < -band || min(at.x, to.x) > q.long_ || max(at.x, to.x) < q.from_) {
    return;
  }
  var first: f32 = 0.0;
  if (q.from_ >= 0.0) {
    first = strays_(0.0, q.long_, q.k, px, 4u);
  }
  let off: f32 = at.y - strays_(at.x, q.long_, q.k, px, 4u) + first;
  let left: f32 = thins_(at.x, q);
  if (left > 0.0 && abs(off) < 0.08 + 2.0 * px) {
    let slope: f32 = (strays_(at.x + 0.006, q.long_, q.k, px, 4u) - strays_(at.x - 0.006, q.long_, q.k, px, 4u)) / 0.012;
    (*o).line = max((*o).line, lineOf_(at, off, sqrt(1.0 + slope * slope), left, q, px));
  }
  // Where one looks through its wall: between which two of five places its side changes, by its two largest kinks; then nearer twice, by three of them, by all.
  var a: f32 = 0.0;
  var ga: f32 = off;
  var b: f32 = 0.0;
  var gb: f32 = off;
  for (var i: i32 = 1; i <= 4; i++) {
    b = 0.25 * far * f32(i);
    gb = at.y + way.y * b - strays_(at.x + way.x * b, q.long_, q.k, px, 2u) + first;
    if (ga * gb <= 0.0) {
      break;
    }
    a = b;
    ga = gb;
  }
  if (ga * gb > 0.0 || far <= 0.0) {
    return;
  }
  for (var i: u32 = 0u; i < 2u; i++) {
    let s1: f32 = a - ga * (b - a) / select(gb - ga, 1e-6, abs(gb - ga) < 1e-6);
    let g1: f32 = at.y + way.y * s1 - strays_(at.x + way.x * s1, q.long_, q.k, px, 3u + i) + first;
    if (g1 * ga > 0.0) {
      a = s1;
      ga = g1;
    } else {
      b = s1;
      gb = g1;
    }
  }
  let s: f32 = a - ga * (b - a) / select(gb - ga, 1e-6, abs(gb - ga) < 1e-6);
  let d: f32 = s / slant;
  let u: f32 = at.x + way.x * s;
  let there: f32 = thins_(u, q);
  let most: f32 = q.deep * sqrt(clamp(1.6 * there, 0.0, 1.0));
  if (there <= 0.0 || d >= most) {
    return;
  }
  // (Its face: a flat facet to each run, that takes the sun its own way; milky veils that hang from its line, fine scuffs in them straight down, blue
  // between; ragged at its foot.)
  let turned: f32 = (strays_(u + 0.02, q.long_, q.k, px, 3u) - strays_(u - 0.02, q.long_, q.k, px, 3u)) / 0.04;
  let lit: f32 = clamp(q.lit + 1.1 * turned, 0.0, 1.0);
  let milk: f32 = fineIn_(vec2f(u, 0.42 * d), 0.36, q.k + 11u, px);
  let scuff: f32 = mix(alongIt_(u / 0.013 + 1.2 * milk, q.k + 5u) * (0.4 + 0.9 * alongIt_(u / 0.09, q.k + 6u)), 0.35, smoothstep(0.004, 0.014, px));
  let ragged: f32 = mix(alongIt_(u / max(0.33, 0.8 * q.deep), q.k + 7u), alongIt_(u / max(0.06, 0.35 * q.deep), q.k + 8u), 0.35);
  let body: f32 = 1.0 - smoothstep(0.15, 1.0, d / (most * (0.45 + 0.55 * ragged)));
  let veil: f32 = 0.55 * smoothstep(0.42, 0.62, milk) + 0.7 * scuff * smoothstep(0.34, 0.56, milk);
  let white: f32 = clamp(veil + 0.25 * exp(-d / 0.03) + 0.3 * (lit - 0.5), 0.0, 1.0);
  let met: f32 = clamp(q.much * body * (0.16 + 0.8 * white) * smoothstep(0.0, 0.3, there), 0.0, 0.92);
  let blue: vec3f = mix(vec3f(0.06, 0.44, 0.56), vec3f(0.34, 0.72, 0.81), lit);
  (*o).back += met * mix(blue, mix(vec3f(0.58, 0.83, 0.90), vec3f(0.93, 0.97, 0.98), lit), white * exp(-0.7 * d));
  (*o).sum += met;
  (*o).left *= 1.0 - met;
}
// Cracks of one size: how many m wide a cell is, each having one; within how many cells of the middle of what is seen through there they are looked for, those
// whose own middle lies farther fading out (cut with the cells, their thin ends stopped dead, and moved as one walked); half as long as `long_` at most, down to `deep` m; whether they run two ways, as a glacier's do, not any way; how much their
// walls show; how many forks each has.
struct Cracks_ {
  wide: f32,
  reach: i32,
  long_: f32,
  deep: f32,
  sets: bool,
  much: f32,
  forks: u32,
  k: u32,
}
// `h`: the way one looks along the ground, `slant`: how far along it the light goes for each metre down; `to`: the way to the sun along the ground.
fn cracksIn_(p: vec2f, h: vec2f, slant: f32, all_: Cracks_, to: vec2f, px: f32, o: ptr<function, Into_>) {
  let far: f32 = all_.deep * slant;
  let by: vec2i = vec2i(floor((p + 0.5 * far * h) / all_.wide));
  let side: i32 = 2 * all_.reach + 1;
  for (var i: i32 = 0; i < side * side; i++) {
    let c: vec2i = by + vec2i(i % side - all_.reach, i / side - all_.reach);
    let e: u32 = iceMixed_(c, all_.k);
    let middle: vec2f = (vec2f(c) + vec2f(highOf_(e, 1u), highOf_(e, 40503u))) * all_.wide;
    let apart: f32 = length(middle - p - 0.5 * far * h) / (f32(all_.reach) * all_.wide);
    if (apart >= 1.0) {
      continue;
    }
    let half_: f32 = all_.long_ * (0.35 + 0.65 * highOf_(e, 30011u));
    // (No nearer one's sight than it reaches with its forks and its lean: let go at once, by the least work first. As far along it, then as far beside it, as
    // a fork can: from 0.75 of it, 0.56 of it long, 0.9 off its way at the most.)
    let leans: f32 = 0.15 * all_.deep + 0.08 + 2.0 * px;
    if (aside_(middle - p, far * h) > select(1.03, 1.4, all_.forks > 0u) * half_ + leans) {
      continue;
    }
    var way: f32 = 6.2832 * highOf_(e, 22483u);
    if (all_.sets) {
      way = 0.5 + 1.3 * step(0.68, highOf_(e, 22483u)) + 0.75 * (highOf_(e, 7919u) - 0.5);
    }
    let turn: mat2x2f = onSpun_(way);
    let at: vec2f = (p - middle) * turn;
    let along: vec2f = h * turn;
    let beside: f32 = select(STRAYS_, 0.74, all_.forks > 0u) * half_ + leans;
    let ends: f32 = at.y + far * along.y;
    // (Whole ice here, broken there.)
    if (min(at.y, ends) > beside || max(at.y, ends) < -beside || highOf_(e, 50021u) > 0.35 + 1.1 * onDrift_(middle / 7.0, all_.k + 4u)) {
      continue;
    }
    let e2: u32 = iceAgain_(e, all_.k + 9u);
    let k: u32 = e2 % 65521u;
    // (It leans a little, never turns.)
    let runs: vec2f = along - vec2f(0.0, 0.3 * (highOf_(e2, 1u) - 0.5) / slant);
    let deep: f32 = all_.deep * (0.35 + 0.65 * highOf_(e2, 60013u)) * smoothstep(0.2, 1.2, half_ / all_.long_ + 0.4);
    let thin_: f32 = highOf_(e2, 35353u);
    let there: f32 = 1.0 - smoothstep(0.8, 1.0, apart);
    let thick: f32 = there * (0.0018 + 0.0065 * thin_ * thin_ * thin_);
    let much: f32 = there * all_.much;
    let lit: f32 = 0.35 + 0.5 * abs(turn[0].x * to.y - turn[0].y * to.x);
    crackIn_(at, runs, slant, Crack_(-half_, half_, deep, thick, much, lit, k), px, o);
    // Its forks leave it to one side or the other, shorter and shallower; from far off they are too fine to be told.
    let told: f32 = 1.0 - smoothstep(0.02, 0.04, px);
    for (var f: u32 = 0u; f < select(0u, all_.forks, told > 0.0); f++) {
      let e3: u32 = iceAgain_(e2, 7919u * (f + 1u) + all_.k);
      let from_: f32 = half_ * (1.5 * highOf_(e3, 1u) - 0.75);
      let far_: f32 = highOf_(e3, 22483u);
      let long_: f32 = half_ * (0.14 + 0.42 * far_ * sqrt(far_));
      let deep_: f32 = 0.5 * deep * highOf_(e3, 7919u);
      if (aside_(vec2f(from_, 0.0) - at, deep_ * slant * runs) > 1.05 * long_ + STRAYS_ * half_ + 0.1) {
        continue;
      }
      let its: vec2f = at - vec2f(from_, strays_(from_, half_, k, px, 4u));
      let fork: mat2x2f = onSpun_(select(1.0, -1.0, highOf_(e3, 40503u) < 0.5) * (0.35 + 0.55 * highOf_(e3, 30011u)));
      crackIn_(its * fork, runs * fork, slant, Crack_(0.0, long_, deep_, 0.8 * told * thick, 0.8 * told * much, lit + 0.1, e3 % 65521u), px, o);
    }
  }
}
// A soft cloud, 0 to 1, its largest forms `wide` m; its mean where they are too small to see.
fn cloudIn_(p: vec2f, wide: f32, k: u32, px: f32) -> f32 {
  var sum: f32 = 0.0;
  var by: f32 = 0.5333;
  var size: f32 = wide;
  for (var i: u32 = 0u; i < 4u; i++) {
    sum += by * mix(onDrift_(onSpun_(0.7 + 1.9 * f32(i)) * p / size, k + i), 0.5, smoothstep(size / 6.0, size / 2.0, px));
    by *= 0.5;
    size *= 0.47;
  }
  return sum;
}
// The same, ragged: down to forms of some 2 cm, as many of them as can be seen.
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
// Bubbles that hang at three depths, few and small, in crowds.
fn bubblesIn_(p: vec2f, along: vec2f, px: f32) -> f32 {
  var most: f32 = 0.0;
  for (var i: i32 = 0; i < 3; i++) {
    let d: f32 = 0.06 + 0.09 * f32(i) + 0.03 * f32(i * i);
    let wide: f32 = 0.055 + 0.02 * f32(i);
    let q: vec2f = onSpun_(0.5 + f32(i)) * (p + along * d);
    let c: vec2i = vec2i(floor(q / wide));
    let e: u32 = iceMixed_(c, 861u + u32(i));
    if (highOf_(e, 1u) < 0.16 * smoothstep(0.55, 0.8, onDrift_(q / 0.7, 871u + u32(i)))) {
      let r: f32 = wide * (0.03 + 0.09 * pow(highOf_(e, 40503u), 2.0));
      let off: f32 = length(q - (vec2f(c) + 0.25 + 0.5 * vec2f(highOf_(e, 30011u), highOf_(e, 22483u))) * wide);
      most = max(most, (1.0 - smoothstep(0.5 * r, r + px, off)) * min(1.0, r / max(px, 1e-4)) * (0.75 - 0.22 * f32(i)));
    }
  }
  return most;
}
// How the light goes down into it from there (`rel`: from the eye to it): the way it runs along the ground; how far along it for each metre down.
// (As light bends going in, a little less than ice bends it: one sees further down.)
fn wayIn_(rel: vec3f) -> vec3f {
  let way: vec3f = normalize(rel);
  let side: f32 = max(length(way.xz), 1e-3);
  let under: f32 = side / 1.25;
  return vec3f(way.xz / side, max(under / sqrt(1.0 - under * under), 0.02));
}
// `to`: the way to the sun along the ground.
fn clearIce_(p: vec2f, rel: vec3f, to: vec2f, px: f32) -> vec3f {
  let in_: vec3f = wayIn_(rel);
  let h: vec2f = in_.xy;
  let slant: f32 = in_.z;
  let murk: f32 = cloudIn_(p + h * slant * 0.9, 3.4, 815u, px);
  let cloud: f32 = cloudIn_(p + h * slant * 0.28, 1.1, 811u, px);
  // (From far off, their mean.)
  let near: f32 = 1.0 - smoothstep(0.02, 0.11, px);
  let white: vec3f = vec3f(0.93, 0.97, 0.98);
  var c: vec3f = mix(vec3f(0.01, 0.13, 0.22), vec3f(0.03, 0.40, 0.52), mix(0.5, smoothstep(0.32, 0.68, murk), 0.35 + 0.65 * near));
  c = mix(c, vec3f(0.20, 0.62, 0.72), 0.65 * (0.3 + 0.7 * near) * smoothstep(0.5, 0.72, cloud));
  // (Seen aslant, through more of it: darker.)
  c = mix(c, vec3f(0.01, 0.12, 0.21), 0.35 * smoothstep(1.25, 1.6, sqrt(1.0 + slant * slant)));
  if (near > 0.0) {
    // Cracks that begin deep in it, faint through the ice over them; then its bubbles; then those that come up to its top.
    var under_: Into_ = Into_(0.0, vec3f(0.0), 0.0, 1.0);
    cracksIn_(p + 1.1 * slant * h, h, slant, Cracks_(2.9, 1, 2.4, 1.1, true, 1.0, 0u, 881u), to, px + 0.02, &under_);
    c = mix(c, mix(vec3f(0.10, 0.50, 0.62), under_.back / max(under_.sum, 1e-4), 0.35), 0.45 * near * (1.0 - under_.left));
    c = mix(c, vec3f(0.20, 0.60, 0.70), 0.35 * near * under_.line);
    c = mix(c, vec3f(0.55, 0.82, 0.88), near * bubblesIn_(p, h * slant, px));
    var o: Into_ = Into_(0.0, vec3f(0.0), 0.0, 1.0);
    cracksIn_(p, h, slant, Cracks_(2.0, 2, 3.0, 2.4, true, 0.8, 4u, 831u), to, px, &o);
    if (px < 0.03) {
      cracksIn_(p, h, slant, Cracks_(0.8, 1, 0.7, 0.45, false, 0.4 * (1.0 - smoothstep(0.015, 0.03, px)), 2u, 841u), to, px, &o);
    }
    c = mix(c, o.back / max(o.sum, 1e-4), near * (1.0 - o.left));
    c = mix(c, white, 0.85 * near * o.line);
  }
  return mix(c, vec3f(0.30, 0.66, 0.76), 0.1 + 0.1 * (1.0 - near));
}
