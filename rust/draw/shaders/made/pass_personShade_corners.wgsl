// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/flora, made/inputs

var<private> v_at: vec3f;

fn main_() {
  v_at = skinned(vec4f(a_at, 1.0)) - vec3f(prs.u_from.x, 0.0, prs.u_from.y);
  v_out = skinned(vec4f(a_out, 0.0));
  v_color = a_color;
  v_paint_personShade = a_paint;
  v_look_personShade = a_look;
  gl_Position = dr.u_see * vec4f(v_at, 1.0);
}

var<private> a_at: vec3f;

var<private> a_out: vec3f;

var<private> a_color: vec3f;

var<private> a_paint: vec4f;

var<private> a_look: vec2f;

var<private> a_joints: vec4u;

var<private> a_shares: vec4f;
