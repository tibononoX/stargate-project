//! uses: noised, soft

// The scratches of a windshield (the owner, 2026-12-30: "Those scratches needs much improvements"), after photographs of worn plane windows and windscreens against the sun: hundreds of hairlines a hand
// long, each a little bent, every way across each other, more where the glass was rubbed the most; of each only the stretch that runs square to the light shines, so that together they are a fine web
// round the sun; pits between them; a few deep ones that are seen by any light.
// A pixel looks for the hairlines that run the one way that can shine there, no others: thousands of them for the price of four.

// One line of a set: how much of it is there; how much of the light that falls on it it sends to the eye; its own tint, 0 to 1.
struct OneLine_ {
  much: f32,
  lit: f32,
  tint: f32,
}
// A set of lines all one way: so many ways in all, so far apart, each within so long a stretch, m; so wide at the most, m; pressed harder and softer every so far, m; how much each is bent, how much it leans
// off that way, in its row's own height.
struct LineSet_ {
  ways: f32,
  apart: f32,
  reach: f32,
  wide: f32,
  press: f32,
  bent: f32,
  leans: f32,
  own: i32,
}
// `p`: the place on the glass; `h`: along the glass, the way to the eye and the way to the light, added: a line shines where it runs square to it. `k`: which way of the set's; `share`: of its lines, how
// many are there.
fn strand_(s: LineSet_, p: vec2f, h: vec2f, k: f32, share: f32, px: f32) -> OneLine_ {
  let none_: OneLine_ = OneLine_(0.0, 0.0, 0.0);
  let turn: f32 = k * 3.14159265 / s.ways;
  let way: vec2f = vec2f(cos(turn), sin(turn));
  let along: f32 = dot(p, way);
  let z: i32 = s.own + i32(8.0 * k);
  let across: f32 = (p.y * way.x - p.x * way.y) / s.apart + 7.3 * fract(0.618 * k);
  let i: f32 = floor(across);
  let row: vec3f = roundWay_(vec3i(i32(i), 17, z));
  let a: f32 = along / s.reach + 3.0 * row.x;
  let j: f32 = floor(a);
  let r: vec3f = roundWay_(vec3i(i32(i), i32(j), z + 400));
  if (r.z < 1.0 - 2.0 * share) {
    return none_;
  }
  let m: vec3f = fract(23.7 * r + 7.0);
  // (Most are short, some as long as they may be.)
  let half_: f32 = 0.08 + 0.4 * m.x * m.x;
  let t: f32 = (a - j - 0.5 - (0.5 - half_) * r.x) / half_;
  if (abs(t) >= 1.0) {
    return none_;
  }
  let tilt: f32 = s.leans * r.y;
  let bend: f32 = s.bent * (2.0 * m.y - 1.0);
  let wide: f32 = s.wide * (0.35 + 1.6 * m.z * m.z * m.z * m.z);
  // (Beside it, not on it: most of what is looked at is.)
  let aim: f32 = (across - i - 0.5 - 0.18 * row.y - tilt * t - bend * t * t) * s.apart;
  let fades: f32 = 0.5 * wide + 0.36 * px;
  if (abs(aim) > 0.35 * wide + 3.2 * fades) {
    return none_;
  }
  // Pressed harder here than there, and never quite straight.
  let b: f32 = along / s.press + 9.0 * row.z;
  let step_: f32 = floor(b);
  let f: f32 = smoothstep(0.0, 1.0, b - step_);
  let pressed: vec2f = mix(roundWay_(vec3i(i32(step_), i32(i), z + 800)).xy, roundWay_(vec3i(i32(step_) + 1, i32(i), z + 800)).xy, f);
  let far: f32 = (aim + 0.35 * wide * pressed.y) / fades;
  let much: f32 = exp(-far * far) * min(1.0, wide / px) * min(1.0, 3.0 * (1.0 - t * t)) * (0.12 + 0.88 * smoothstep(-0.55, 0.75, pressed.x));
  // (Most are faint, a few cut deep.)
  let cut: f32 = fract(57.0 * m.y);
  // (The rougher it is, the longer the stretch of it that shines, and the dimmer.)
  let rough: f32 = 0.03 + 0.11 * m.y * m.y;
  let runs: vec2f = way + vec2f(-way.y, way.x) * (tilt + 2.0 * bend * t) * s.apart / (half_ * s.reach);
  let aside: f32 = dot(runs, h) / rough;
  return OneLine_(much, much * exp(-aside * aside) * 0.045 / (0.02 + rough) * (0.16 + 0.9 * cut * cut), fract(31.0 * m.x));
}
// The pits grit left: so far apart at the most, m, a cell of theirs in so many with one.
fn gritPits_(p: vec2f, apart: f32, share: f32, px: f32, own: i32) -> f32 {
  let cell: vec2f = floor(p / apart);
  let r: vec3f = roundWay_(vec3i(vec2i(cell), own));
  let off: vec2f = (p / apart - cell - 0.5 - 0.38 * r.xy) * apart;
  if (r.z < 1.0 - 2.0 * share) {
    return 0.0;
  }
  let m: f32 = fract(23.7 * r.z + 7.0);
  let wide: f32 = 0.00012 + 0.0004 * m * m * m * m * m;
  let soft: f32 = 0.5 * wide + 0.5 * px;
  return (0.1 + 0.9 * m * m * m) * exp(-dot(off, off) / (soft * soft)) * min(1.0, wide * wide / (px * px));
}
// (Next to white: a scratch splits the light a little.)
fn tinted_(t: f32) -> vec3f { return 1.0 + 0.16 * sin(6.2832 * t + vec3f(0.0, 2.1, 4.2)); }

const HAIRS_: LineSet_ = LineSet_(13.0, 0.0032, 0.07, 0.00013, 0.0045, 0.14, 0.16, 1000);
const LINES_: LineSet_ = LineSet_(11.0, 0.010, 0.2, 0.00024, 0.006, 0.14, 0.16, 2000);
const GOUGES_: LineSet_ = LineSet_(3.0, 0.11, 0.5, 0.0006, 0.031, 0.14, 0.16, 3000);

// Of the light that falls on the glass, what its scratches send to the eye (xyz); how much they hide of what is behind (w). `near`: 0 looking straight at the light, 4 with one's back to it; `worn`: how rubbed
// the glass is; `struck`: how many deep ones.
fn scratched_(q: vec2f, h: vec2f, near: f32, worn: f32, struck: f32, px: f32) -> vec4f {
  // The glass as if pulled about: its lines bend together over a hand's breadth, and are a little crooked within a finger's.
  let n1: vec4f = softNoise_(vec3f(2.6 * q, 11.3), 2.6 * px);
  let n2: vec4f = softNoise_(vec3f(2.6 * q, 23.6), 2.6 * px);
  let n3: vec4f = softNoise_(vec3f(14.0 * q, 41.2), 14.0 * px);
  let p: vec2f = q + 0.1 * (vec2f(n1.w, n2.w) - 0.5) + vec2f(0.009, -0.009) * (n3.w - 0.5);
  let gx: vec2f = vec2f(1.0, 0.0) + 0.26 * n1.xy + 0.126 * n3.xy;
  let gy: vec2f = vec2f(0.0, 1.0) + 0.26 * n2.xy - 0.126 * n3.xy;
  let g: vec2f = vec2f(gy.y * h.x - gy.x * h.y, gx.x * h.y - gx.y * h.x) / max(gx.x * gy.y - gx.y * gy.x, 0.2);
  // (Rubbed here, nearly clean there.)
  let rub: f32 = 0.12 + 0.88 * smoothstep(-0.15, 0.22, 0.7 * (softNoise_(vec3f(3.7 * q, 31.9 + 1.1 * q.x), 3.7 * px).w - 0.5) + 0.45 * (softNoise_(vec3f(11.0 * q, 37.4 + 3.3 * q.x), 11.0 * px).w - 0.5));
  // (The way that can shine, as a share of half a turn.)
  let shines: f32 = fract(atan2(g.x, -g.y) / 3.14159265 + 1.0);
  var lit: vec3f = vec3f(0.0);
  var hides: f32 = 0.0;
  for (var e: i32 = 0; e < 2; e++) {
    let kh: f32 = floor(shines * HAIRS_.ways) + f32(e);
    let kl: f32 = floor(shines * LINES_.ways) + f32(e);
    let wh: f32 = smoothstep(1.0, 0.0, abs(shines * HAIRS_.ways - kh));
    let wl: f32 = smoothstep(1.0, 0.0, abs(shines * LINES_.ways - kl));
    let hair: OneLine_ = strand_(HAIRS_, p, g, select(kh, 0.0, kh >= HAIRS_.ways), (0.12 + 0.75 * worn) * rub, px);
    let line: OneLine_ = strand_(LINES_, p, g, select(kl, 0.0, kl >= LINES_.ways), (0.06 + 0.5 * worn) * rub, px);
    lit += 1.2 * wh * hair.lit * tinted_(hair.tint) + 1.5 * wl * line.lit * tinted_(line.tint);
    hides = max(hides, 0.1 * max(wh * hair.much, wl * line.much));
  }
  // (These went their own way, all but straight.)
  for (var k: i32 = 0; k < 3; k++) {
    let deep: OneLine_ = strand_(GOUGES_, q + 0.1 * (p - q), h, f32(k) + 0.37, 0.42 * struck, px);
    lit += 1.1 * deep.lit * tinted_(deep.tint);
    hides = max(hides, 0.35 * deep.much);
  }
  lit += 0.55 * gritPits_(q, 0.0045, 0.16 * worn * rub * rub, px, 51) + 0.55 * gritPits_(q + 0.3, 0.013, 0.2 * worn * rub, px, 52);
  // (Brightest close to the sun: the lines alone, its glare is halo.wgsl's.)
  return vec4f(lit * (0.03 + 1.9 * exp(-5.0 * near) + 3.0 * exp(-40.0 * near)), hides);
}
