//! uses: bound, painted, made/pass_sprigged_corners

// A plant seen flat from one of its pictures' ways, its kind's own numbers the trees' list's.
@vertex
fn corners(@location(0) at: vec3f, @location(1) normal: vec3f, @location(2) colour: vec3f, @location(3) mat: vec3f, @builtin(instance_index) side: u32) -> PaintedPlant {
  a_at = at;
  a_normal = normal;
  a_colour = colour;
  a_mat = mat;
  pn = paintsOf[side];
  tr = treesOf[PLANTS_AT + pn.which];
  main_();
  return PaintedPlant(laidFlat_(gl_Position), v_local, v_normal, v_colour, v_mat, v_uv, v_k_sprigged, v_high, side);
}
var<private> gl_Position: vec4f;
