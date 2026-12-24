//! uses: bound, textures/painting

// What a rock's own pictures are painted with, over the ground's tools (docs/plant-maker-plan/23-rocks-painted-better.md). A height is told as the ground's are,
// its 1 being 1.2 % of the square's side, but may go past 0 and 1: a slope is worked out from it whole (made/pass_paint).

// A granite's grains, locked together, some `n` a square across: grey ones, pale ones a little proud, dark flakes in companies. Over a tone and a height.
fn crystals_(uv: vec2f, n: i32, salt: i32) -> vec2f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  let many: f32 = swell_(uv, 6, salt + 1);
  var near: f32 = 9.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    near = min(near, length(vec2f(cell) + dice_(cell, n, salt).xy - p));
  }
  // (Two that touch go into each other over a point of the picture, or their rims would stand in teeth.)
  var sum: vec3f = vec3f(0.0);
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    let dark: f32 = 1.0 - step(0.11 + 0.2 * many, a.z);
    let pale: f32 = step(0.76 - 0.12 * many, a.z);
    let w: f32 = exp((near - length(vec2f(cell) + a.xy - p)) * 512.0 / (0.6 * f32(n)));
    sum += w * vec3f(0.1 * pale - 0.2 * dark + 0.06 * (fract(a.z * 7.0) - 0.5), 0.05 * pale - 0.05 * dark, 1.0);
  }
  return sum.xy / sum.z;
}
// Broken rock: flat faces of three sides, some `n` a square across, that meet along their edges with no step, as steep as `steep` where most: the points they
// hang from stand askew, each higher or lower. Its height about 0, its face's own number.
fn hung_(cell: vec2i, n: i32, salt: i32) -> vec3f {
  let a: vec4f = dice_(cell, n, salt);
  return vec3f(vec2f(cell) + 0.5 + 0.64 * (a.xy - 0.5), a.z - 0.5);
}
fn facets_(uv: vec2f, n: i32, salt: i32, steep: f32) -> vec2f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  for (var k: i32 = 0; k < 16; k++) {
    let cell: vec2i = at + vec2i(k % 4 - 2, k / 4 - 2);
    let q: vec4f = dice_(cell, n, salt + 1);
    // (A square of four points, cut in two one way or the other.)
    let way: i32 = i32(q.x < 0.5);
    let a: vec3f = hung_(cell + vec2i(way, 0), n, salt);
    let b: vec3f = hung_(cell + vec2i(1 - way, 1), n, salt);
    for (var side: i32 = 0; side < 2; side++) {
      let c: vec3f = hung_(cell + vec2i(select(way, 1 - way, side == 0), side), n, salt);
      let u: vec2f = b.xy - a.xy;
      let v: vec2f = c.xy - a.xy;
      let r: vec2f = p - a.xy;
      let all: f32 = u.x * v.y - v.x * u.y;
      let s: f32 = (r.x * v.y - v.x * r.y) / all;
      let t: f32 = (u.x * r.y - r.x * u.y) / all;
      if (s >= 0.0 && t >= 0.0 && s + t <= 1.0) {
        return vec2f((a.z + s * (b.z - a.z) + t * (c.z - a.z)) * steep / (0.012 * f32(n)), fract(q.y * 7.0 + 0.37 * f32(side)));
      }
    }
  }
  return vec2f(0.0, 0.5);
}
// Sheets that peel, some `n` pieces a square across, broken straight: whether one lies there, 0 to 1 over its edge; how near under its edge one is.
fn sheet_(uv: vec2f, n: i32, salt: i32, from_: f32) -> vec2f {
  let s: f32 = slabs_(uv, n, salt, from_).inside;
  let on: f32 = smoothstep(-0.03, 0.08, s);
  return vec2f(on, (1.0 - on) * smoothstep(-0.17, -0.01, s));
}
// Bubbles that froze in it, a cell each of `n` a square across, there or not (`many`, 0 to 1), a little longer one way: how deep in one, 0 to 1 for the widest.
fn bubbles_(uv: vec2f, n: i32, salt: i32, many: f32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var most: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.z > many) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 1);
    let r: vec2f = p - vec2f(cell) - a.xy;
    let way: f32 = 0.6 + 0.8 * (b.x - 0.5);
    let wide: f32 = mix(0.16, 0.44, b.y * b.y);
    let q: f32 = length(vec2f((cos(way) * r.x + sin(way) * r.y) / (1.1 + 0.4 * b.z), cos(way) * r.y - sin(way) * r.x)) / wide;
    most = max(most, wide / 0.44 * max(0.0, 1.0 - q * q));
  }
  return most;
}
// Pale needles lying every way, a cell each of `n` a square across, so many of them there: how much on one, 0 to 1.
fn needles_(uv: vec2f, n: i32, salt: i32, many: f32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  let half_: f32 = 0.9 * f32(n) / 512.0;
  var most: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.z > many) {
      continue;
    }
    let r: vec2f = p - vec2f(cell) - a.xy;
    let way: f32 = TAU_ * a.w;
    let along: f32 = max(abs(cos(way) * r.x + sin(way) * r.y) - 0.24, 0.0);
    most = max(most, 1.0 - smoothstep(0.5 * half_, 1.6 * half_, length(vec2f(along, cos(way) * r.y - sin(way) * r.x))));
  }
  return most;
}
// Scoops struck out of it, wide and narrow, some `n` a square across, that meet in sharp curved ridges, as steep as `steep` there: its height about 0, a scoop's own
// number.
fn scoops_(uv: vec2f, n: i32, salt: i32, steep: f32) -> vec2f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var low: vec2f = vec2f(9.0, 0.0);
  for (var k: i32 = 0; k < 25; k++) {
    let cell: vec2i = at + vec2i(k % 5 - 2, k / 5 - 2);
    let a: vec4f = dice_(cell, n, salt);
    let r: vec2f = p - vec2f(cell) - a.xy;
    // (One struck deeper takes from its neighbours.)
    let h: f32 = dot(r, r) + 0.9 * a.z;
    low = select(low, vec2f(h, a.w), h < low.x);
  }
  return vec2f((low.x - 0.5) * steep / (0.012 * f32(n)), low.y);
}
// Round hollows side by side, a cell each of `n` a square across, so many of the cells hollowed: how deep in one, 0 to 1; walls stand between them.
fn hollows_(uv: vec2f, n: i32, salt: i32, many: f32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var most: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.z > many) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 1);
    let r: vec2f = p - vec2f(cell) - 0.5 - 0.42 * (a.xy - 0.5);
    let wide: f32 = mix(0.3, 0.56, b.x);
    let way: f32 = TAU_ * b.z;
    let q: f32 = length(vec2f((cos(way) * r.x + sin(way) * r.y) / (1.0 + 0.3 * b.y), cos(way) * r.y - sin(way) * r.x)) / wide;
    most = max(most, wide / 0.56 * (1.0 - smoothstep(0.35, 1.0, q)));
  }
  return most;
}
// Short arcs, a cell each of `n` a square across, so many of them there: how much on one, 0 to 1; every way, or all near one way (`alike`).
fn arcs_(uv: vec2f, n: i32, salt: i32, many: f32, alike: f32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  let point: f32 = f32(n) / 512.0;
  var most: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.z > many) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 1);
    let r: vec2f = p - vec2f(cell) - a.xy;
    let way: f32 = select(TAU_ * a.w, 0.9 * (a.w - 0.5), alike > 0.5);
    let wide: f32 = mix(0.16, 0.36, b.x);
    let turned: f32 = dot(r, vec2f(cos(way), sin(way))) / max(length(r), 1e-4);
    let there: f32 = smoothstep(mix(0.75, -0.6, b.y * (1.0 - alike)), mix(0.95, -0.2, b.y * (1.0 - alike)), turned);
    most = max(most, there * (1.0 - smoothstep(0.5 * point, 1.6 * point, abs(length(r) - wide))));
  }
  return most;
}
// Bits of other rock held in it, a cell each of `n` a square across, so many of them there, round (1) or with sharp corners (0): how far within one, 0 to 1; its own
// number; how near its rim one is outside it.
fn bits_(uv: vec2f, n: i32, salt: i32, many: f32, round_: f32) -> vec3f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var best: vec3f = vec3f(0.0);
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.z > many) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 1);
    let away: vec2f = p - vec2f(cell) - 0.5 - 0.5 * (a.xy - 0.5);
    let way: f32 = TAU_ * b.z;
    let r: vec2f = vec2f((cos(way) * away.x + sin(way) * away.y) / (1.0 + 0.5 * b.y), cos(way) * away.y - sin(way) * away.x) / mix(0.24, 0.56, sqrt(b.x));
    // (Its flat sides: five, each its own way and as far off as it is.)
    var sides: f32 = 0.0;
    for (var s: i32 = 0; s < 5; s++) {
      let c: vec4f = dice_(((cell % n + n) % n) * vec2i(3, 5) + vec2i(s, 0), 4096, salt + 2);
      let turn: f32 = TAU_ * (f32(s) + 0.8 * (c.x - 0.5)) / 5.0;
      sides = max(sides, dot(r, vec2f(cos(turn), sin(turn))) / (0.62 + 0.4 * c.y));
    }
    let q: f32 = mix(sides, length(r), round_);
    if (1.0 - q > best.x) {
      best = vec3f(1.0 - q, fract(a.w * 7.3 + b.w), best.z);
    }
    best.z = max(best.z, (1.0 - smoothstep(1.0, 1.35, q)) * step(1.0, q));
  }
  return vec3f(best.xy, best.z * (1.0 - step(1e-5, best.x)));
}
// A crust split in plates, wide and narrow, some `n` a square across: how far the nearest crack is, in cells; that crack's own number, the same from both its sides.
fn crust_(uv: vec2f, n: i32, salt: i32) -> vec2f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var near: vec4f = vec4f(9.0, 0.0, 0.0, 0.0);
  var next: vec4f = near;
  for (var k: i32 = 0; k < 25; k++) {
    let cell: vec2i = at + vec2i(k % 5 - 2, k / 5 - 2);
    let a: vec4f = dice_(cell, n, salt);
    let c: vec2f = vec2f(cell) + a.xy;
    let here: vec4f = vec4f(dot(c - p, c - p) + 0.9 * a.z, a.w, c);
    if (here.x < near.x) {
      next = near;
      near = here;
    } else if (here.x < next.x) {
      next = here;
    }
  }
  return vec2f((next.x - near.x) / (2.0 * max(length(next.zw - near.zw), 0.05)), fract((near.y + next.y) * 57.31));
}
// Crusts that grow each from its own middle, a cell each of `n` a square across, so many of them there, up to `most` cells round, until they meet: how far within one,
// 1 its middle, 0 its rim or none; its own number; how far on the next one is. `lobed`: how uneven their rims; `ring`: how many died in their middle.
fn thalli_(uv: vec2f, n: i32, salt: i32, many: f32, most: f32, lobed: f32, ring: f32) -> vec3f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var best: vec2f = vec2f(0.0);
  var next: f32 = 0.0;
  for (var k: i32 = 0; k < 25; k++) {
    let cell: vec2i = at + vec2i(k % 5 - 2, k / 5 - 2);
    let a: vec4f = dice_(cell, n, salt);
    if (a.z > many) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 1);
    let r: vec2f = p - vec2f(cell) - 0.5 - 0.7 * (a.xy - 0.5);
    let round_: f32 = 17.0 * (atan2(r.y, r.x) / TAU_ + 0.5);
    let lobe: i32 = i32(floor(round_));
    let own: vec2i = ((cell % n + n) % n) * vec2i(1, 37);
    let from_: f32 = dice_(own + vec2i(97 * (lobe % 17), 0), 4096, salt + 2).x;
    let to: f32 = dice_(own + vec2i(97 * ((lobe + 1) % 17), 0), 4096, salt + 2).x;
    let d: f32 = length(r) / (most * mix(0.3, 1.0, b.x * b.x) * (1.0 + lobed * (mix(from_, to, smoothstep(0.0, 1.0, round_ - f32(lobe))) - 0.5)));
    var q: f32 = 1.0 - d;
    if (b.y < ring) {
      q = min(q, 1.6 * (d - 0.34));
    }
    // (Some come later than others.)
    q *= mix(0.6, 1.0, b.w);
    if (q > best.x) {
      next = best.x;
      best = vec2f(q, b.z);
    } else {
      next = max(next, q);
    }
  }
  return vec3f(best, select(1.0, best.x - next, next > 0.0));
}
