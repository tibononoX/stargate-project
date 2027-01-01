//! uses: stones/look

// A picture of a cave's rock (cave_skin.wgsl), painted as the stones' are (pass/look.wgsl), but deep: its 1 stands a twentieth of its side over its 0, and a climb
// is told up to two and a half times as high as wide.
const LOOK_WIDE_: f32 = 512.0;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  // (Nine places round it, the nearer ones counting more: a step of its height in one alone stood in stitches along every edge.)
  var told: vec2f = vec2f(0.0);
  var climb: vec2f = vec2f(0.0);
  for (var i: i32 = 0; i < 9; i++) {
    let by: vec2f = vec2f(f32(i % 3 - 1), f32(i / 3 - 1));
    let w: vec2f = 0.5 - 0.25 * abs(by);
    let p: vec2f = painted(fract((at.xy + 0.8 * by) / LOOK_WIDE_));
    told += w.x * w.y * p;
    climb += p.y * by * w.yx;
  }
  climb *= LOOK_WIDE_ * 0.05 / 1.6;
  return vec4f(clamp(told, vec2f(0.0), vec2f(1.0)), clamp(climb / 5.0 + 0.5, vec2f(0.0), vec2f(1.0)));
}
