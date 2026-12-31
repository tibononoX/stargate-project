//! uses: ground/cracked, ground/cracks_near, ground/drift

// Clear ice, seen into (rust-plan/20, part 15; the owner's pictures, 2026-12-24): turquoise, darker where it is deep and nothing in it gives the light back,
// clouds of fine bubbles at two depths, and cracks that stand in it, kinked and forked. A crack is a wall going straight down from its line on top, some 0.5 to 2 m: one sees it
// through the ice, hanging like a curtain on one's own side of that line, and it swings under it as one walks ("the cracks ... are going down in the ground
// and should have some kind [of] parallax effect to them"). Where the way one looks meets each wall is worked out, never marched. The lines themselves
// and what hangs in the walls are painted once for a world (ground/cracked.wgsl): worked out here at each point, they were 8 ms of a frame.

// What is met on the way down: how white the lines on top are; what the walls give back and how much of it; the light left past them all.
struct Into_ {
  line: f32,
  back: vec3f,
  sum: f32,
  left: f32,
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
  row: f32,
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
// `at`: where one looks at the top, along the crack and beside it; `way`: how far one's sight goes along it and across it for each metre it runs.
fn crackIn_(at: vec2f, way: vec2f, slant: f32, q: Crack_, px: f32, o: ptr<function, Into_>) {
  let far: f32 = q.deep * slant;
  let top: vec4f = strayed_(at.x, q.long_, q.row, px);
  let off: f32 = at.y - top.x;
  let left: f32 = thins_(at.x, q);
  if (left > 0.0 && abs(off) < 0.08 + 2.0 * px) {
    let slope: f32 = (strayed_(at.x + 0.006, q.long_, q.row, px).x - strayed_(at.x - 0.006, q.long_, q.row, px).x) / 0.012;
    (*o).line = max((*o).line, lineOf_(at, off, sqrt(1.0 + slope * slope), left, q, px));
  }
  // Where one looks through its wall: between which two of five places its side changes, by its two largest kinks; then nearer twice, by all.
  var a: f32 = 0.0;
  var ga: f32 = at.y - top.y;
  var b: f32 = 0.0;
  var gb: f32 = ga;
  for (var i: i32 = 1; i <= 4; i++) {
    b = 0.25 * far * f32(i);
    gb = at.y + way.y * b - strayed_(at.x + way.x * b, q.long_, q.row, px).y;
    if (ga * gb <= 0.0) {
      break;
    }
    a = b;
    ga = gb;
  }
  if (ga * gb > 0.0 || far <= 0.0) {
    return;
  }
  for (var i: i32 = 0; i < 2; i++) {
    let s1: f32 = a - ga * (b - a) / select(gb - ga, 1e-6, abs(gb - ga) < 1e-6);
    let g1: f32 = at.y + way.y * s1 - strayed_(at.x + way.x * s1, q.long_, q.row, px).x;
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
  let after: vec4f = strayed_(u + 0.02, q.long_, q.row, px);
  let lit: f32 = clamp(q.lit + 1.1 * (after.x - strayed_(u - 0.02, q.long_, q.row, px).x) / 0.04, 0.0, 1.0);
  let wall: vec2f = walled_(u, d, q.k, px);
  let body: f32 = 1.0 - smoothstep(0.15, 1.0, d / (most * (0.45 + 0.55 * after.z)));
  let veil: f32 = 0.55 * smoothstep(0.42, 0.62, wall.x) + 0.7 * wall.y * smoothstep(0.34, 0.56, wall.x);
  let white: f32 = clamp(veil + 0.25 * exp(-d / 0.03) + 0.3 * (lit - 0.5), 0.0, 1.0);
  let met: f32 = clamp(q.much * body * (0.16 + 0.8 * white) * smoothstep(0.0, 0.3, there), 0.0, 0.92);
  let blue: vec3f = mix(vec3f(0.06, 0.44, 0.56), vec3f(0.34, 0.72, 0.81), lit);
  (*o).back += met * mix(blue, mix(vec3f(0.58, 0.83, 0.90), vec3f(0.93, 0.97, 0.98), lit), white * exp(-0.7 * d));
  (*o).sum += met;
  (*o).left *= 1.0 - met;
}
fn joined_(a: Into_, b: Into_) -> Into_ { return Into_(max(a.line, b.line), a.back + b.back, a.sum + b.sum, a.left * b.left); }
// The row its line is painted in (crack_faces.wgsl): the first half for whole ones, the second for forks, which begin on their straight line.
fn rowOf_(e: u32, fork: bool) -> f32 { return f32((e >> 7u) % 256u + select(0u, 256u, fork)); }
// Which of a size's cracks one's sight may meet, a bit for each cell; which of their forks, those of each cell's first in y and so on (one of `forks` in all).
struct Near_ {
  own: u32,
  forks: vec4u,
}
fn nearIn_(p: vec2f, h: vec2f, slant: f32, all_: Cracks_, to: vec2f, px: f32) -> Near_ {
  var o: Near_ = Near_(0u, vec4u(0u));
  let side: i32 = 2 * all_.reach + 1;
  for (var i: i32 = 0; i < side * side; i++) {
    let those: u32 = cellNear_(cellOf_(p, 0.5 * all_.deep * slant * h, all_, i), p, h, slant, all_, to, px, 0.0);
    o.own |= (those & 1u) << u32(i);
    o.forks |= ((vec4u(those) >> vec4u(1u, 2u, 3u, 4u)) & vec4u(1u)) << vec4u(u32(i));
  }
  return o;
}
// All that one's sight meets: on its top and under it (`over_`), and of those that begin deep in it (`under_`).
struct Seen_ {
  over_: Into_,
  under_: Into_,
}
fn noneSeen_() -> Seen_ { return Seen_(Into_(0.0, vec3f(0.0), 0.0, 1.0), Into_(0.0, vec3f(0.0), 0.0, 1.0)); }
// One of them more: its size, its cell, which of its forks, 0 its own.
fn crackSeen_(which: u32, c: vec2i, f: u32, p: vec2f, h: vec2f, slant: f32, to: vec2f, px: f32, all_seen: ptr<function, Seen_>) {
  let told: f32 = toldBy_(px);
  let all_: Cracks_ = sizeOf_(which, told, smallBy_(px));
  let from_: vec2f = select(p, p + 1.1 * slant * h, which == 2u);
  let fine: f32 = select(px, px + 0.02, which == 2u);
  let q: One_ = oneIn_(from_, h, slant, all_, c, to);
  if (q.there <= 0.0 || f > all_.forks || (which == 1u && smallBy_(px) <= 0.0)) {
    return;
  }
  let wide: f32 = 0.08 + 2.0 * fine;
  var fork: vec4f = vec4f(0.0);
  if (f > 0u) {
    fork = forkOf_(q, all_, f);
    if (!meetsFork_(q, fork, slant, wide, 0.0)) {
      return;
    }
  } else if (!meets_(q.at, q.deep * slant * q.runs, vec2f(-q.half_, q.half_), STRAYS_ * q.half_ + wide)) {
    return;
  }
  let k: u32 = q.e2 % 65521u;
  let thin_: f32 = highOf_(q.e2, 35353u);
  let thick: f32 = q.there * (0.0018 + 0.0065 * thin_ * thin_ * thin_);
  let row: f32 = rowOf_(q.e2, false);
  var its: Crack_ = Crack_(-q.half_, q.half_, q.deep, thick, q.there * all_.much, q.lit, k, row);
  var at: vec2f = q.at;
  var runs: vec2f = q.runs;
  if (f > 0u) {
    let turn: mat2x2f = sloped_(fork.w);
    at = (at - vec2f(fork.x, strayed_(fork.x, q.half_, row, fine).x)) * turn;
    runs = runs * turn;
    let e4: u32 = iceAgain_(q.e2, 7919u * f + all_.k);
    its = Crack_(0.0, fork.y, fork.z, 0.8 * told * thick, 0.8 * told * its.much, q.lit + 0.1, e4 % 65521u, rowOf_(e4, true));
  }
  var each: Into_ = Into_(0.0, vec3f(0.0), 0.0, 1.0);
  crackIn_(at, runs, slant, its, fine, &each);
  if (which == 2u) {
    (*all_seen).under_ = joined_((*all_seen).under_, each);
  } else {
    (*all_seen).over_ = joined_((*all_seen).over_, each);
  }
}
// First which they may be, then each of them, one after the other: points side by side look through other cracks, and a card that works at 64 of them together went through all that
// any of them met (13 ms of a frame, standing).
fn cracksIn_(p: vec2f, h: vec2f, slant: f32, to: vec2f, px: f32) -> Seen_ {
  let told: f32 = toldBy_(px);
  let small: f32 = smallBy_(px);
  let below: vec2f = p + 1.1 * slant * h;
  let large_: Near_ = nearIn_(p, h, slant, sizeOf_(0u, told, small), to, px);
  var a: vec4u = large_.forks;
  var b: vec4u = vec4u(large_.own, 0u, 0u, nearIn_(below, h, slant, sizeOf_(2u, told, small), to, px + 0.02).own);
  if (small > 0.0) {
    let short: Near_ = nearIn_(p, h, slant, sizeOf_(1u, told, small), to, px);
    b.y = short.own;
    b.z = short.forks.x | (short.forks.y << 9u);
  }
  var o: Seen_ = noneSeen_();
  // (As many as any place was seen to have, and more.)
  for (var n: i32 = 0; n < 48; n++) {
    var which: u32 = 0u;
    var f: u32 = 0u;
    var i: u32 = 0u;
    if (b.x != 0u) {
      i = firstTrailingBit(b.x);
      b.x &= b.x - 1u;
    } else if (a.x != 0u) {
      i = firstTrailingBit(a.x);
      a.x &= a.x - 1u;
      f = 1u;
    } else if (a.y != 0u) {
      i = firstTrailingBit(a.y);
      a.y &= a.y - 1u;
      f = 2u;
    } else if (a.z != 0u) {
      i = firstTrailingBit(a.z);
      a.z &= a.z - 1u;
      f = 3u;
    } else if (a.w != 0u) {
      i = firstTrailingBit(a.w);
      a.w &= a.w - 1u;
      f = 4u;
    } else if (b.y != 0u) {
      i = firstTrailingBit(b.y);
      b.y &= b.y - 1u;
      which = 1u;
    } else if (b.z != 0u) {
      i = firstTrailingBit(b.z);
      b.z &= b.z - 1u;
      which = 1u;
      f = 1u + i / 9u;
      i = i % 9u;
    } else if (b.w != 0u) {
      i = firstTrailingBit(b.w);
      b.w &= b.w - 1u;
      which = 2u;
    } else {
      break;
    }
    let from_: vec2f = select(p, below, which == 2u);
    let all_: Cracks_ = sizeOf_(which, told, small);
    crackSeen_(which, cellOf_(from_, 0.5 * all_.deep * slant * h, all_, i32(i)), f, p, h, slant, to, px, &o);
  }
  return o;
}
// A soft cloud, 0 to 1, its largest forms `wide` m; its mean where they are too small to see.
fn cloudIn_(p: vec2f, wide: f32, k: u32, px: f32) -> f32 {
  var sum: f32 = 0.0;
  var by: f32 = 0.5333;
  var size: f32 = wide;
  for (var i: u32 = 0u; i < 4u; i++) {
    var here: f32 = 0.5;
    if (px < 0.5 * size) {
      here = mix(onDrift_(onSpun_(0.7 + 1.9 * f32(i)) * p / size, k + i), 0.5, smoothstep(size / 6.0, size / 2.0, px));
    }
    sum += by * here;
    by *= 0.5;
    size *= 0.47;
  }
  return sum;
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
// `to`: the way to the sun along the ground.
fn clearIce_(p: vec2f, rel: vec3f, to: vec2f, px: f32) -> vec3f {
  let in_: vec3f = wayIn_(rel);
  var seen: Seen_ = noneSeen_();
  if (iceShows_(px) > 0.0) {
    seen = cracksIn_(p, in_.xy, in_.z, to, px);
  }
  return clearWith_(p, in_.xy, in_.z, px, seen);
}
// How much of what is in it shows. (From far off, its mean.)
fn iceShows_(px: f32) -> f32 { return 1.0 - smoothstep(0.02, 0.11, px); }
// With the cracks one's sight meets there told already.
fn clearWith_(p: vec2f, h: vec2f, slant: f32, px: f32, seen: Seen_) -> vec3f {
  let murk: f32 = cloudIn_(p + h * slant * 0.9, 3.4, 815u, px);
  let cloud: f32 = cloudIn_(p + h * slant * 0.28, 1.1, 811u, px);
  let near: f32 = iceShows_(px);
  let white: vec3f = vec3f(0.93, 0.97, 0.98);
  var c: vec3f = mix(vec3f(0.01, 0.13, 0.22), vec3f(0.03, 0.40, 0.52), mix(0.5, smoothstep(0.32, 0.68, murk), 0.35 + 0.65 * near));
  c = mix(c, vec3f(0.20, 0.62, 0.72), 0.65 * (0.3 + 0.7 * near) * smoothstep(0.5, 0.72, cloud));
  // (Seen aslant, through more of it: darker.)
  c = mix(c, vec3f(0.01, 0.12, 0.21), 0.35 * smoothstep(1.25, 1.6, sqrt(1.0 + slant * slant)));
  if (near > 0.0) {
    // Cracks that begin deep in it, faint through the ice over them; then its bubbles; then those that come up to its top.
    let under_: Into_ = seen.under_;
    let o: Into_ = seen.over_;
    c = mix(c, mix(vec3f(0.10, 0.50, 0.62), under_.back / max(under_.sum, 1e-4), 0.35), 0.45 * near * (1.0 - under_.left));
    c = mix(c, vec3f(0.20, 0.60, 0.70), 0.35 * near * under_.line);
    c = mix(c, vec3f(0.55, 0.82, 0.88), near * bubblesIn_(p, h * slant, px));
    c = mix(c, o.back / max(o.sum, 1e-4), near * (1.0 - o.left));
    c = mix(c, white, 0.85 * near * o.line);
  }
  return mix(c, vec3f(0.30, 0.66, 0.76), 0.1 + 0.1 * (1.0 - near));
}
