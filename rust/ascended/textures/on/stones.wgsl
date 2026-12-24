//! uses: bound, made/blocks, textures/painting, textures/stone

// Broken stones, in the shape their world's stone breaks in, to lie one by one on any ground (rust-plan/20, part 10): a sheet of sixteen, each alone in its own square, a quarter of the sheet a side; its
// second face sixteen more, rounder, for the small ones. Its height tells more than a ground's: over a half, how high the stone stands there; under it, how far
// outside its outline one is, down to 0 at 0.3 of its square's half.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let salt: i32 = 301 + 40 * v;
  let cell: vec2i = vec2i(floor(uv * 4.0));
  let b: vec4f = dice_(cell, 4, salt);
  let a: vec4f = dice_(cell, 4, salt + 5);
  let round_: f32 = f32(v);
  let w: Stone_ = itsStone_();
  let o: Things_ = Things_(1.0, 1.0, 1.0, 1.0, 1.0, w.sides - v, mix(w.round_, 0.75, 0.4 * round_), 1.0, 0.0, 0.8 * w.lean, w.flat_, 0.0, vec3f(1.0, 0.0, 1.0), 4, w.cut * (1.0 - 0.4 * round_));
  let long_: f32 = mix(1.0, 1.2 * w.long_, a.x);
  // (Its outline bent a little, chipped.)
  let at: vec2f = 2.0 * (fract(uv * 4.0) - 0.5) + 0.09 * vec2f(swell_(uv, 24, salt + 7), swell_(uv, 24, salt + 8)) + 0.035 * vec2f(swell_(uv, 72, salt + 9), swell_(uv, 72, salt + 10));
  let s: vec2f = shaped_(vec2f(at.x, at.y * long_) / 0.68, cell, salt, b, o);
  if (s.x >= 1.0) {
    return vec2f(0.5, 0.5 - 0.5 * clamp((s.x - 1.0) * 0.68 / 0.3, 0.0, 1.0));
  }
  let grain: f32 = swells_(uv, 40, salt + 11, 3);
  let broad: f32 = swell_(uv, 13, salt + 15);
  let pit: f32 = smoothstep(0.14, 0.34, -swell_(uv, 88, salt + 17)) * smoothstep(-0.1, 0.2, broad);
  let rim: f32 = smoothstep(0.0, 0.05, (1.0 - s.x) * 0.68);
  // (As tall as its stone's are: the sheet's pieces are all laid as tall for their width as a granite's.)
  let up: f32 = clamp(s.y * min(1.0, 1.5 * w.tall), 0.0, 1.0);
  // (Its bands across it, its crystals, its bubbles.)
  let band: f32 = w.bands * (bands_(uv, vec2i(1, 2), 34, salt + 21) + 0.6 * bands_(uv, vec2i(1, 2), 71, salt + 22));
  let grains: vec3f = grains_(uv, 110, salt + 23);
  let c: f32 = w.crystals * (0.4 * (grains.x - grains.y) + 0.3 * grains.z);
  let hole: f32 = w.bubbles * pits_(uv, 60, salt + 24, 0.05);
  return vec2f(clamp(0.5 + 0.12 * (smoothstep(0.1, 0.8, s.y) - 0.7) + 0.2 * grain + 0.12 * broad - 0.09 * pit + 0.2 * band + 0.16 * c - 0.14 * hole, 0.0, 1.0),
    0.5 + 0.5 * clamp(rim * (up + 0.045 * grain * smoothstep(0.1, 0.5, up) - 0.04 * pit - 0.05 * hole), 0.01, 1.0));
}
