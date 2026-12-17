//! uses: made/pass_sky_corners

struct Sky { @builtin(position) at: vec4f, @location(0) v_at: vec2f }

@vertex
fn corners(@builtin(vertex_index) i: u32) -> Sky {
  a_at = vec2f(f32(i & 1u), f32(i >> 1u)) * 2.0 - 1.0;
  main_();
  return Sky(vec4f(gl_Position.x, -gl_Position.y, 0.0, 1.0), v_at);
}
var<private> gl_Position: vec4f;
