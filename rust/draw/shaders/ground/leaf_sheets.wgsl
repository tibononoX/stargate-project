//! uses: bound, made/blocks, ground/painting, ground/leaf

// Fallen leaves of the three kinds a world's woods shed, to lie one by one over any ground (rust-plan/20, part 12): a sheet of sixteen, each alone in its own
// square, newly fallen; its second face sixteen that lay a while: spotted, eaten, curled. Its height as a sheet's of things: over a half, how high it is there;
// under it, how far outside its outline one is.
fn leavesOn_(v: i32, uv: vec2f) -> vec2f {
  let salt: i32 = 611 + 40 * v;
  let old: f32 = f32(v);
  let cell: vec2i = vec2i(floor(uv * 4.0));
  let b: vec4f = dice_(cell, 4, salt);
  let c: vec4f = dice_(cell, 4, salt + 5);
  // (Its outline a little ragged, more so as it dries.)
  let at: vec2f = (2.0 * (fract(uv * 4.0) - 0.5) + (0.02 + 0.045 * old) * vec2f(swell_(uv, 60, salt + 7), swell_(uv, 60, salt + 8))) / 0.92;
  let l: Leaf_ = leaf_(at, shed_((cell.x + 2 * cell.y) % 3), b);
  var inside: f32 = l.in_;
  // (Bites out of its edge, a hole or two.)
  for (var k: i32 = 0; k < 3; k++) {
    let d: vec4f = dice_(cell + vec2i(4 + 4 * k, 0), 4096, salt + 9);
    if (d.z < 0.15 + 0.5 * old) {
      inside = min(inside, length(at - 1.1 * (d.xy - 0.5)) - 0.04 - 0.12 * d.w);
    }
  }
  if (inside <= 0.0) {
    return vec2f(0.5, 0.5 - 0.5 * clamp(-inside / 0.3, 0.0, 1.0));
  }
  let up: f32 = curled_(l, vec4f(b.x, c.y, min(1.0, c.z + 0.3 * old), c.w));
  let spots: f32 = smoothstep(0.12, 0.3, swells_(uv, 34, salt + 11, 2)) * (0.35 + 0.65 * old);
  let dry: f32 = smoothstep(0.55, 1.0, l.out_ + 0.6 * swell_(uv, 30, salt + 13));
  return vec2f(clamp(0.5 + 0.13 * l.vein + 0.1 * (up - 0.5) - 0.17 * spots - 0.1 * dry + 0.12 * swell_(uv, 16, salt + 15) + 0.05 * swells_(uv, 70, salt + 16, 2), 0.0, 1.0),
    0.52 + 0.48 * up);
}

// Fallen needles (rust-plan/20, part 12): a sheet of sixteen handfuls, each alone in its own square, thin ones that lie every way over one another; its second
// face shorter ones, in pairs. Its height as a sheet's of things.
fn needlesOn_(v: i32, uv: vec2f) -> vec2f {
  let salt: i32 = 701 + 40 * v;
  let cell: vec2i = vec2i(floor(uv * 4.0));
  let at: vec2f = 2.0 * (fract(uv * 4.0) - 0.5);
  var off: f32 = 9.0;
  var high: f32 = 0.0;
  var tone: f32 = 0.5;
  for (var k: i32 = 0; k < 18; k++) {
    let a: vec4f = dice_(cell + vec2i(4 * k, 0), 4096, salt);
    let b: vec4f = dice_(cell + vec2i(4 * (k / (1 + v)), 0), 4096, salt + 1);
    let way: f32 = TAU_ * b.x + 0.35 * f32(v * (k & 1));
    let long_: f32 = (0.34 - 0.12 * f32(v)) * (0.7 + 0.6 * a.z);
    // (More of them near its middle than at its edge.)
    let r: vec2f = at - 1.15 * (b.yz - 0.5) * sqrt(b.w);
    let s: f32 = dot(r, vec2f(cos(way), sin(way)));
    let x: f32 = dot(r, vec2f(-sin(way), cos(way))) - 0.22 * (a.y - 0.5) * (s * s / long_ - 0.4 * long_);
    let d: f32 = length(vec2f(max(0.0, abs(s) - long_), x)) - 0.021 * (1.2 - 0.6 * abs(s) / long_);
    let h: f32 = 0.35 + 0.6 * a.x + 0.25 * (a.w - 0.5) * s / long_;
    if (d < 0.0 && h > high) {
      high = h;
      tone = 0.5 + 0.5 * (a.w - 0.45);
    }
    off = min(off, d);
  }
  if (high <= 0.0) {
    return vec2f(0.5, 0.5 - 0.5 * clamp(off / 0.3, 0.0, 1.0));
  }
  return vec2f(clamp(tone, 0.0, 1.0), 0.52 + 0.48 * min(high, 1.0));
}
