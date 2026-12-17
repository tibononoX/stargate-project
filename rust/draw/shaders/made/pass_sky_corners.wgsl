// Made from the game's shaders by tools/today/modules.mjs.

var<private> v_at: vec2f;

fn main_() {
  v_at = a_at;
  gl_Position = vec4f(a_at, 0.99999, 1.0);
}

var<private> a_at: vec2f;
