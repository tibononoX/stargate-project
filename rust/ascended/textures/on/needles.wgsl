//! uses: bound, made/blocks, textures/painting

// Fallen needles (rust-plan/20, part 12): a sheet of sixteen handfuls, each alone in its own square, thin ones that lie every way over one another; its second
// face shorter ones, in pairs. Its height as a sheet's of things.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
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
