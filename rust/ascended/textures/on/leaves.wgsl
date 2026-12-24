//! uses: bound, made/blocks, textures/painting, textures/leaf

// Fallen leaves of the three kinds a world's woods shed, to lie one by one over any ground (rust-plan/20, part 12): a sheet of sixteen, each alone in its own
// square, newly fallen; its second face sixteen that lay a while: spotted, eaten, curled. Its height as a sheet's of things: over a half, how high it is there;
// under it, how far outside its outline one is.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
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
