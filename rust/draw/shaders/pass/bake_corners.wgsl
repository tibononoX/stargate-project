//! uses: bound, trees, bake, made/pass_bake_corners

@vertex
fn corners(@location(0) at: vec4f, @location(1) normal: vec4f, @location(2) colour: vec4f, @location(3) uv: vec2f, @builtin(instance_index) side: u32) -> Baked {
  p_at = at;
  p_normal = normal;
  p_colour = colour;
  p_uv = uv;
  bk = bakesOf[side];
  tr = treesOf[bk.which];
  main_();
  return Baked(flat_(gl_Position, false), v_normal, v_colour, v_at, v_mat, v_uv, v_k_bake, side);
}
var<private> gl_Position: vec4f;
