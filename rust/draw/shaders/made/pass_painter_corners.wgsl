// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/inputs, made/strewn, painted

fn main_() {
  v_out = a_out;
  v_color = a_color;
  v_spot = a_at;
  gl_Position = pn.u_view * vec4f(a_at, 1.0);
}

var<private> a_at: vec3f;

var<private> a_out: vec3f;

var<private> a_color: vec3f;
