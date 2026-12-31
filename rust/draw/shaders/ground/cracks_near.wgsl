//! uses: ground/cracked, ground/drift

// Which of clear ice's cracks one's sight may meet (clear.wgsl draws them): each stands in a cell of its own, all told by the cell's number. Asked once for a tile of the window
// (pass/sort.wgsl, read by found.wgsl), for its pixels nearly all meet the same: asked by each of them it was 6.5 ms of a frame, looking down at it, of the 9 its cracks took (2026-12-31).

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
// How the light goes down into it from there (`rel`: from the eye to it): the way it runs along the ground; how far along it for each metre down.
// (As light bends going in, a little less than ice bends it: one sees further down.)
fn wayIn_(rel: vec3f) -> vec3f {
  let way: vec3f = normalize(rel);
  let side: f32 = max(length(way.xz), 1e-3);
  let under: f32 = side / 1.25;
  return vec3f(way.xz / side, max(under / sqrt(1.0 - under * under), 0.02));
}
// How far from a place one's sight passes: `to`, the place from where it begins; `run`, how far it runs, and which way.
fn aside_(to: vec2f, run: vec2f) -> f32 { return length(to - run * clamp(dot(to, run) / max(dot(run, run), 1e-6), 0.0, 1.0)); }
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
// One of them, by its cell `c`: its own straight line's frame, `at` where one looks at the top in it, `runs` how one's sight goes in it for each metre along the
// ground; half as long as `half_`, down to `deep`; `there`, how much of it is left so far from the middle of what is seen; its numbers `e` and `e2`.
struct One_ {
  at: vec2f,
  runs: vec2f,
  half_: f32,
  deep: f32,
  there: f32,
  lit: f32,
  e: u32,
  e2: u32,
}
fn cellOf_(p: vec2f, mid: vec2f, all_: Cracks_, i: i32) -> vec2i {
  let side: i32 = 2 * all_.reach + 1;
  return vec2i(floor((p + mid) / all_.wide)) + vec2i(i % side - all_.reach, i / side - all_.reach);
}
fn oneIn_(p: vec2f, h: vec2f, slant: f32, all_: Cracks_, c: vec2i, to: vec2f) -> One_ {
  let e: u32 = iceMixed_(c, all_.k);
  let middle: vec2f = (vec2f(c) + vec2f(highOf_(e, 1u), highOf_(e, 40503u))) * all_.wide;
  let apart: f32 = length(middle - p - 0.5 * all_.deep * slant * h) / (f32(all_.reach) * all_.wide);
  let half_: f32 = all_.long_ * (0.35 + 0.65 * highOf_(e, 30011u));
  let any_: f32 = highOf_(e, 22483u);
  let turn: mat2x2f = onSpun_(select(6.2832 * any_, 0.5 + 1.3 * step(0.68, any_) + 0.75 * (highOf_(e, 7919u) - 0.5), all_.sets));
  let e2: u32 = iceAgain_(e, all_.k + 9u);
  // (It leans a little, never turns.)
  let runs: vec2f = h * turn - vec2f(0.0, 0.3 * (highOf_(e2, 1u) - 0.5) / slant);
  let deep: f32 = all_.deep * (0.35 + 0.65 * highOf_(e2, 60013u)) * smoothstep(0.2, 1.2, half_ / all_.long_ + 0.4);
  return One_((p - middle) * turn, runs, half_, deep, 1.0 - smoothstep(0.8, 1.0, apart), 0.35 + 0.5 * abs(turn[0].x * to.y - turn[0].y * to.x), e, e2);
}
// Its `f`th fork leaves it to one side or the other, shorter and shallower: from where along it, how long, how deep, its slope from its own (20 to 52 degrees).
fn forkOf_(o: One_, all_: Cracks_, f: u32) -> vec4f {
  let e3: u32 = iceAgain_(o.e2, 7919u * f + all_.k);
  let far_: f32 = highOf_(e3, 22483u);
  return vec4f(o.half_ * (1.5 * highOf_(e3, 1u) - 0.75), o.half_ * (0.14 + 0.42 * far_ * sqrt(far_)), 0.5 * o.deep * highOf_(e3, 7919u),
    select(1.0, -1.0, highOf_(e3, 40503u) < 0.5) * (0.365 + 0.895 * highOf_(e3, 30011u)));
}
fn sloped_(t: f32) -> mat2x2f {
  let by: f32 = inverseSqrt(1.0 + t * t);
  return mat2x2f(by, by * t, -by * t, by);
}
// Whether one's sight, from `at` as far as `run`, comes as near a crack's straight line as `band`, between its ends.
fn meets_(at: vec2f, run: vec2f, ends: vec2f, band: f32) -> bool {
  let to: vec2f = at + run;
  return min(at.y, to.y) < band && max(at.y, to.y) > -band && min(at.x, to.x) < ends.y && max(at.x, to.x) > ends.x;
}
// Whether one's sight may meet it, or one of its forks: a bit for its own line, then one for each fork. `wide`: how far beside its line it is still drawn; `more`: how much farther
// one's sight may pass, 0 for one pixel, m.
fn meetsIts_(q: One_, all_: Cracks_, slant: f32, wide: f32, more: f32) -> u32 {
  var o: u32 = 0u;
  if (meets_(q.at, q.deep * slant * q.runs, vec2f(-q.half_ - more, q.half_ + more), STRAYS_ * q.half_ + wide + more)) {
    o = 1u;
  }
  for (var f: u32 = 1u; f <= all_.forks; f++) {
    if (meetsFork_(q, forkOf_(q, all_, f), slant, wide, more)) {
      o |= 1u << f;
    }
  }
  return o;
}
fn meetsFork_(q: One_, its: vec4f, slant: f32, wide: f32, more: f32) -> bool {
  let turn: mat2x2f = sloped_(its.w);
  // (Where it leaves its own is not worked out yet: as far off as that can stray.)
  let loose: f32 = STRAYS_ * q.half_;
  return meets_((q.at - vec2f(its.x, 0.0)) * turn, its.z * slant * q.runs * turn, vec2f(-loose - more, its.y + loose + more), 2.0 * STRAYS_ * its.y + loose + wide + more);
}
// The same of cell `c`'s, nought where it has none, or stands too far off. `h`: the way one looks along the ground, `slant`: how far along it the light goes for each metre down;
// `to`: the way to the sun along the ground.
fn cellNear_(c: vec2i, p: vec2f, h: vec2f, slant: f32, all_: Cracks_, to: vec2f, px: f32, more: f32) -> u32 {
  let run: vec2f = all_.deep * slant * h;
  let wide: f32 = 0.08 + 2.0 * px;
  let far: f32 = f32(all_.reach) * all_.wide + more;
  // (By the least work first: too far off, no nearer one's sight than it reaches with its forks and its lean, whole ice here and broken there.)
  let e: u32 = iceMixed_(c, all_.k);
  let to_: vec2f = (vec2f(c) + vec2f(highOf_(e, 1u), highOf_(e, 40503u))) * all_.wide - p;
  let off: vec2f = to_ - 0.5 * run;
  if (dot(off, off) >= far * far || aside_(to_, run) > select(1.03, 1.4, all_.forks > 0u) * all_.long_ * (0.35 + 0.65 * highOf_(e, 30011u)) + 0.15 * all_.deep + wide + more) {
    return 0u;
  }
  let whole: f32 = highOf_(e, 50021u);
  if (whole > 0.35 && whole > 0.35 + 1.1 * onDrift_((to_ + p) / 7.0, all_.k + 4u)) {
    return 0u;
  }
  return meetsIts_(oneIn_(p, h, slant, all_, c, to), all_, slant, wide, more);
}
// The three sizes: those that come up to its top, the largest, then shorter ones between; those that begin deep in it.
fn sizeOf_(which: u32, told: f32, small: f32) -> Cracks_ {
  if (which == 0u) {
    return Cracks_(2.0, 2, 3.0, 2.4, true, 0.8, select(0u, 4u, told > 0.0), 831u);
  }
  if (which == 1u) {
    return Cracks_(0.8, 1, 0.7, 0.45, false, 0.4 * small, 2u, 841u);
  }
  return Cracks_(2.9, 1, 2.4, 1.1, true, 1.0, 0u, 881u);
}
// (Forks and short ones are too fine to be told from far off.)
fn toldBy_(px: f32) -> f32 { return 1.0 - smoothstep(0.02, 0.04, px); }
fn smallBy_(px: f32) -> f32 { return 1.0 - smoothstep(0.015, 0.03, px); }
