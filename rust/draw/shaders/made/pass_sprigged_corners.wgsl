// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, made/painted, painted

fn main_() {
  v_local = a_at;
  v_normal = a_normal;
  v_colour = a_colour;
  v_mat = i32(a_mat.x + 0.5);
  v_uv = a_mat.yz;
  v_k_sprigged = clamp((a_mat.x - floor(a_mat.x + 0.5)) / 0.449, 0.0, 1.0);
  v_high = a_at.y;
  gl_Position = pn.u_view * vec4f(a_at * pn.u_scale, 1.0);
}

var<private> a_at: vec3f;

var<private> a_normal: vec3f;

var<private> a_colour: vec3f;

var<private> a_mat: vec3f;
