// The sky (glSky360.ts).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: sky.wgsl.

var<private> gl_Position: vec4f;

var<private> a_at: vec2f;

var<private> v_at: vec2f;

fn main_() {
  v_at = a_at;
  gl_Position = vec4f(a_at, 0.99999, 1.0);
}

struct In {
  @builtin(vertex_index) vertex: u32,

}

struct Out {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_at: vec2f,
}

@vertex
fn vs(in: In) -> Out {
  // (The window's four corners.)
  a_at = vec2f(f32(in.vertex & 1u), f32(in.vertex >> 1u)) * 2.0 - 1.0;
  main_();
  // (The picture's first row is its lowest, as in WebGL: turned over when it is shown. Its depth from 0, not from -1.)
  return Out(vec4f(gl_Position.x, -gl_Position.y, 0.5 * (gl_Position.z + gl_Position.w), gl_Position.w), v_at);
}
