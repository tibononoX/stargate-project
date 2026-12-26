//! uses: ground/cracked, ground/drift, made/blocks

// What cracked.wgsl reads, painted.
// How far a crack strays from straight, at `t` of half its length: long straight runs with sudden kinks, those kinked in their turn, down to a few cm ("the crack
// lines themselves needs to look like cracks, not just curved lines"); by all four sizes of kinks, by the two largest.
fn strays_(t: f32, k: u32) -> vec2f {
  let large_: f32 = 0.17 * brokenIn_(t / 0.55, k) + 0.068 * brokenIn_(t / 0.1815, k + 1u);
  return vec2f(large_ + 0.0272 * brokenIn_(t / 0.0599, k + 2u) + 0.0109 * brokenIn_(t / 0.0198, k + 3u), large_);
}
// A soft noise that meets itself at the square's edges, its cells turned: `m`, how many it goes along and across for one of its sides. A corner is the same
// one a side of the square further, whichever: by where it falls among the m.m of them.
fn onCorner_(c: vec2i, m: vec2i, k: u32) -> f32 {
  let n: i32 = m.x * m.x + m.y * m.y;
  let at: vec2i = vec2i(m.x * c.x + m.y * c.y, m.x * c.y - m.y * c.x);
  let v: vec2u = vec2u((at % n + n) % n) * vec2u(374761393u, 668265263u);
  return onStep_(v.x + v.y + k * 2246822519u);
}
fn onSquare_(uv: vec2f, m: vec2i, k: u32) -> f32 {
  let p: vec2f = vec2f(f32(m.x) * uv.x - f32(m.y) * uv.y, f32(m.y) * uv.x + f32(m.x) * uv.y);
  let c: vec2i = vec2i(floor(p));
  let t: vec2f = p - floor(p);
  let u: vec2f = t * t * (3.0 - 2.0 * t);
  return mix(mix(onCorner_(c, m, k), onCorner_(c + vec2i(1, 0), m, k), u.x), mix(onCorner_(c + vec2i(0, 1), m, k), onCorner_(c + vec2i(1, 1), m, k), u.x), u.y);
}
fn onRow_(x: f32, n: i32, k: u32) -> f32 {
  let i: i32 = i32(floor(x));
  let t: f32 = x - floor(x);
  let a: f32 = onStep_(u32((i % n + n) % n) * 374761393u + k * 2246822519u);
  let b: f32 = onStep_(u32(((i + 1) % n + n) % n) * 374761393u + k * 2246822519u);
  return mix(a, b, t * t * (3.0 - 2.0 * t));
}
fn crackedFace_(uv: vec2f) -> vec4f {
  if (fr.u_paint_variant == 0) {
    // (A crack's line, a hair fine and metres long: in two channels, a coarse step and what is left of it, 65 000 steps in all, read rightly between two points too.)
    let row: i32 = i32(uv.y * 512.0);
    let k: u32 = 12345u + 1009u * u32(row);
    let t: f32 = (512.0 * uv.x - 256.0) / 255.5;
    let e: vec2f = 0.5 + (strays_(t, k) - select(vec2f(0.0), strays_(0.0, k), row >= 256)) / STRAYED_;
    let step_: f32 = floor(255.0 * e.x);
    return vec4f(step_ / 255.0, 255.0 * e.x - step_, e.y, mix(alongIt_(t / 0.64, k + 7u), alongIt_(t / 0.28, k + 8u), 0.35));
  }
  // Milky veils, down to forms of some 2 cm; fine scuffs that hang in them, straight down.
  let milk: f32 = 0.448 * onSquare_(uv, vec2i(7, 4), 811u) + 0.251 * onSquare_(uv, vec2i(9, 15), 812u) + 0.14 * onSquare_(uv, vec2i(35, 14), 813u)
    + 0.0787 * onSquare_(uv, vec2i(28, 77), 814u) + 0.0441 * onSquare_(uv, vec2i(158, 84), 815u) + 0.0191;
  let scuff: f32 = onRow_(222.0 * uv.x + 1.2 * milk, 222, 816u) * (0.4 + 0.9 * onRow_(32.0 * uv.x, 32, 817u));
  return vec4f(milk, scuff / 1.3, 0.0, 0.0);
}
