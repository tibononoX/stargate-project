//! uses: made/groundPaint, textures/laid_on

// Clear ice, seen into (rust-plan/20, part 15; the owner's pictures, 2026-12-24): turquoise, darker where it is deep and nothing in it gives the light back,
// clouds of fine bubbles at two depths, and cracks that stand in it. A crack is a wall going straight down from its line on top, some 0.5 to 2 m: one sees it
// through the ice, hanging like a curtain on one's own side of that line, and it swings under it as one walks ("the cracks ... are going down in the ground
// and should have some kind [of] parallax effect to them"). Where the way one looks meets each wall is worked out, never marched.

// What is met on the way down: how white the lines on top are; what the walls give back, by how much of each is met; the light left past them all.
struct Into_ {
  line: f32,
  white: f32,
  sum: f32,
  left: f32,
}
fn highOf_(e: u32, by: u32) -> f32 { return f32((e * by) >> 16u) / 65536.0; }
fn iceMixed_(c: vec2i, k: u32) -> u32 { return gMixed(vec3u(vec2u(c + 1048576), k)); }
// A noise along a line, 0 to 1.
fn alongIt_(x: f32, k: u32) -> f32 {
  let i: f32 = floor(x);
  let t: f32 = x - i;
  return mix(highOf_(iceMixed_(vec2i(i32(i), 7), k), 1u), highOf_(iceMixed_(vec2i(i32(i) + 1, 7), k), 1u), t * t * (3.0 - 2.0 * t));
}
// How far a crack's line strays from straight, `u` m along it from its middle: one long bend, two finer. `long_`: half its length.
fn strays_(u: f32, long_: f32, e: u32) -> f32 {
  let t: f32 = u / long_;
  return long_ * (0.7 * (highOf_(e, 40503u) - 0.5) * (t * t - 0.3) + 0.1 * highOf_(e, 30011u) * sin(2.9 * t + 6.2832 * highOf_(e, 22483u))
    + 0.03 * highOf_(e, 7919u) * sin(8.3 * t + 6.2832 * highOf_(e, 50021u)));
}
// Cracks of one size: one to a cell `wide` m, half as long as `long_` at most, down to `deep` m; the cells within `reach` of the middle of what is seen
// through there, which hold every crack that is met. `h`: the way one looks along the ground, `slant`: how far along it the light goes for each metre down.
fn cracksIn_(p: vec2f, h: vec2f, slant: f32, wide: f32, reach: i32, long_: f32, k: u32, deep: f32, px: f32, o: ptr<function, Into_>) {
  let far: f32 = deep * slant;
  let by: vec2i = vec2i(floor((p + 0.5 * far * h) / wide));
  let side: i32 = 2 * reach + 1;
  for (var i: i32 = 0; i < side * side; i++) {
    let c: vec2i = by + vec2i(i % side - reach, i / side - reach);
    let e: u32 = iceMixed_(c, k);
    let r: vec2f = p - (vec2f(c) + vec2f(highOf_(e, 1u), highOf_(e, 40503u))) * wide;
    let half_: f32 = long_ * (0.4 + 0.6 * highOf_(e, 30011u));
    let way: f32 = 6.2832 * highOf_(e, 22483u);
    let u0: f32 = cos(way) * r.x + sin(way) * r.y;
    let v0: f32 = cos(way) * r.y - sin(way) * r.x;
    if (abs(u0) > half_ + far || abs(v0) > 0.45 * half_ + far) {
      continue;
    }
    let e2: u32 = gMixed(vec3u(e, 5u, k + 9u));
    let own: u32 = e2 % 65521u;
    // Its line on top, thinner to its ends.
    let g0: f32 = v0 - strays_(u0, half_, e2);
    let t0: f32 = abs(u0) / half_;
    if (t0 < 1.0) {
      let slope: f32 = (strays_(u0 + 0.01, half_, e2) - strays_(u0 - 0.01, half_, e2)) / 0.02;
      let thin: f32 = (0.0016 + 0.004 * pow(highOf_(e2, 35353u), 2.0)) * (1.0 - t0 * t0);
      let drawn: f32 = min(1.0, 2.4 * thin / max(px, 1e-4)) * (0.45 + 0.55 * alongIt_(u0 / 0.35, own));
      (*o).line = max((*o).line, (1.0 - smoothstep(0.4 * thin, thin + px, abs(g0) / sqrt(1.0 + slope * slope))) * drawn);
    }
    // Where one looks through its wall: between which two places its side changes, then nearer three times. (It leans a little, never turns.)
    let hu: f32 = cos(way) * h.x + sin(way) * h.y;
    let hv: f32 = cos(way) * h.y - sin(way) * h.x - 0.25 * (highOf_(e2, 1u) - 0.5) / slant;
    var a: f32 = 0.0;
    var ga: f32 = g0;
    var b: f32 = 0.5 * far;
    var gb: f32 = v0 + hv * b - strays_(u0 + hu * b, half_, e2);
    if (ga * gb > 0.0) {
      a = b;
      ga = gb;
      b = far;
      gb = v0 + hv * b - strays_(u0 + hu * b, half_, e2);
      if (ga * gb > 0.0) {
        continue;
      }
    }
    for (var n: i32 = 0; n < 3; n++) {
      let s1: f32 = a - ga * (b - a) / select(gb - ga, 1e-6, abs(gb - ga) < 1e-6);
      let g1: f32 = v0 + hv * s1 - strays_(u0 + hu * s1, half_, e2);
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
    let u: f32 = u0 + hu * s;
    let t: f32 = min(abs(u) / half_, 1.0);
    let most: f32 = deep * (0.25 + 0.75 * highOf_(e2, 60013u)) * sqrt(1.0 - t * t * t * t);
    if (d >= most) {
      continue;
    }
    // (Its face hangs in streaks, straight down, each as far as it goes; it gives back the more light the more it faces it.)
    let streak: f32 = alongIt_(u / 0.028, own + 11u);
    let broad: f32 = alongIt_(u / 0.16, own + 12u);
    let end_: f32 = most * (0.45 + 0.55 * mix(broad, streak, 0.45));
    let fine: f32 = mix(streak * streak, 0.33, smoothstep(0.006, 0.02, px));
    let lit: f32 = 0.35 + 0.65 * abs(0.8 * cos(way) - 0.6 * sin(way));
    let met: f32 = min(1.25 * pow(1.0 - smoothstep(0.0, end_, d), 0.8) * (0.16 + 0.84 * fine) * (0.5 + 0.5 * broad) * lit * (1.0 - smoothstep(0.65, 1.0, t)), 0.92);
    (*o).white += met * exp(-0.8 * d);
    (*o).sum += met;
    (*o).left *= 1.0 - met;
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
// `rel`: from the eye to it.
fn clearIce_(p: vec2f, rel: vec3f, px: f32) -> vec3f {
  let way: vec3f = normalize(rel);
  let side: f32 = max(length(way.xz), 1e-3);
  let h: vec2f = way.xz / side;
  // (As light bends going in, a little less than ice bends it: one sees further down.)
  let under: f32 = side / 1.25;
  let slant: f32 = max(under / sqrt(1.0 - under * under), 0.02);
  let murk: f32 = cloudIn_(p + h * slant * 0.7, 3.0, 815u, px);
  let cloud: f32 = cloudIn_(p + h * slant * 0.15, 0.9, 811u, px);
  let middle: vec3f = vec3f(0.04, 0.38, 0.50);
  let pale: vec3f = vec3f(0.30, 0.68, 0.77);
  let white: vec3f = vec3f(0.88, 0.96, 0.98);
  var c: vec3f = mix(vec3f(0.02, 0.15, 0.23), middle, smoothstep(0.3, 0.68, murk));
  c = mix(c, mix(middle, pale, 0.4), 0.7 * smoothstep(0.5, 0.74, cloud));
  // (From far off, their mean.)
  let near: f32 = 1.0 - smoothstep(0.02, 0.06, px);
  if (near > 0.0) {
    c = mix(c, mix(pale, white, 0.4), near * bubblesIn_(p, h * slant, px));
    var o: Into_ = Into_(0.0, 0.0, 0.0, 1.0);
    cracksIn_(p, h, slant, 2.1, 2, 2.7, 831u, 2.2, px, &o);
    cracksIn_(p, h, slant, 1.1, 1, 0.8, 841u, 0.35, px, &o);
    c = mix(c, mix(pale, white, o.white / max(o.sum, 1e-4)), near * (1.0 - o.left));
    c = mix(c, white, 0.85 * near * o.line);
  }
  return mix(c, pale, 0.16 * (1.0 - near));
}
