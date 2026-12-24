//! uses: bound, ground/painting

// What an ice's square is painted with (rust-plan/20, part 15): old cracks healed as flush bands, cracks that stand in clear ice, holes melted in, the cups the
// sun eats. Each meets itself at the square's edges, `n` cells a side, as ground/painting's.

// Healed cracks: straight bands, most of them near one way, their ends fading: how much of one is there, 0 to 1. `long_`, `wide`: in cells.
fn healed_(uv: vec2f, n: i32, salt: i32, share: f32, long_: f32, wide: f32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  let reach: i32 = i32(ceil(0.5 * long_ + 0.1));
  var most: f32 = 0.0;
  for (var y: i32 = -reach; y <= reach; y++) {
    for (var x: i32 = -reach; x <= reach; x++) {
      let cell: vec2i = at + vec2i(x, y);
      let a: vec4f = dice_(cell, n, salt);
      if (a.z > share) {
        continue;
      }
      let b: vec4f = dice_(cell, n, salt + 1);
      let way: f32 = 0.6 + select(1.25, 0.0, b.x < 0.7) + 0.3 * (b.y - 0.5);
      let r: vec2f = p - vec2f(cell) - a.xy;
      let s: f32 = 1.0 - abs(cos(way) * r.x + sin(way) * r.y) / (0.5 * long_ * (0.5 + 0.5 * a.w));
      let w: f32 = wide * (0.25 + 0.75 * b.z * b.z);
      most = max(most, smoothstep(0.0, 0.7, s) * (1.0 - smoothstep(0.5 * w, w, abs(cos(way) * r.y - sin(way) * r.x))));
    }
  }
  return most;
}

// Cracks that stand in clear ice, five straight pieces each: the white line where one meets the ice's top, and its face going down from there to one side, a
// pale sheet seen through the ice, fainter the deeper (`deep` cells, at most).
fn standing_(uv: vec2f, n: i32, salt: i32, share: f32, long_: f32, deep: f32) -> vec2f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  let reach: i32 = i32(ceil(0.5 * long_ + 0.1));
  var seen: vec2f = vec2f(0.0);
  for (var y: i32 = -reach; y <= reach; y++) {
    for (var x: i32 = -reach; x <= reach; x++) {
      let cell: vec2i = at + vec2i(x, y);
      let a: vec4f = dice_(cell, n, salt);
      if (a.z > share) {
        continue;
      }
      let b: vec4f = dice_(cell, n, salt + 1);
      let c: vec4f = dice_(cell, n, salt + 2);
      let way: f32 = TAU_ * select(select(0.42, 0.29, b.x < 0.85), 0.09, b.x < 0.55) + 0.5 * (b.y - 0.5);
      let l: f32 = long_ * (0.4 + 0.6 * a.w);
      let r: vec2f = p - vec2f(cell) - a.xy;
      let s: f32 = (cos(way) * r.x + sin(way) * r.y) / l + 0.5;
      if (s <= 0.0 || s >= 1.0) {
        continue;
      }
      let k: i32 = i32(floor(5.0 * s));
      let on: vec2i = ((cell % n) + n) % n;
      let from_: f32 = dice_(on + vec2i(7 * k, 0), 4096, salt + 3).x;
      let to: f32 = dice_(on + vec2i(7 * k + 7, 0), 4096, salt + 3).x;
      let off: f32 = cos(way) * r.y - sin(way) * r.x - 0.07 * l * (mix(from_, to, 5.0 * s - f32(k)) - 0.5);
      let ends: f32 = 1.0 - pow(abs(2.0 * s - 1.0), 4.0);
      let thin: f32 = f32(n) * (0.0028 + 0.0028 * c.x * c.x);
      seen.x = max(seen.x, ends * (0.45 + 0.55 * c.y) * (1.0 - smoothstep(0.25 * thin, thin, abs(off))));
      let under: f32 = select(off, -off, b.z < 0.5) / (deep * (0.3 + 0.7 * b.w));
      if (under > 0.0 && under < 1.0) {
        seen.y = max(seen.y, ends * (0.35 + 0.65 * c.z) * pow(1.0 - under, 1.6));
      }
    }
  }
  return seen;
}

// Holes melted straight down, in crowds: how deep in one, 0 to 1; how near the rim of one, 1 at it. `least`, `most`: how wide, in cells.
fn holes_(uv: vec2f, n: i32, salt: i32, share: f32, least: f32, most: f32, crowdN: i32) -> vec2f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var seen: vec2f = vec2f(0.0);
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.z > share * smoothstep(-0.02, 0.28, swell_((vec2f(cell) + a.xy) / f32(n), crowdN, salt + 2))) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 1);
    let c: f32 = cos(TAU_ * b.y);
    let s: f32 = sin(TAU_ * b.y);
    let r: vec2f = p - vec2f(cell) - a.xy;
    let d: f32 = length(vec2f((c * r.x + s * r.y) / (1.0 + 0.35 * b.z), c * r.y - s * r.x)) / (0.5 * mix(least, most, b.x * b.x));
    seen = max(seen, vec2f(1.0 - smoothstep(0.55, 1.0, d), 1.0 - smoothstep(1.0, 1.9, d)));
  }
  return seen;
}

// Cups side by side, thin crests between them: how high there, about 0.
fn cups_(uv: vec2f, n: i32, salt: i32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var sum: f32 = 0.0;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let d: vec2f = c.xy - p;
    sum += exp(-9.0 * dot(d, d) * (0.7 + 0.6 * c.z));
  }
  return clamp(-log(max(sum, 1e-6)) / 9.0, 0.0, 0.7) - 0.15;
}
