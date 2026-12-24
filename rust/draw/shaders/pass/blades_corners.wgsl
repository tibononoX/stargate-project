//! uses: bound, piece, tufts, grass/blade_corners

// A blade's corner: its tuft's numbers one an instance, as the card worked them out.
@vertex
fn corners(b: Blade) -> Bladed {
  a_root = b.a_root;
  a_blade = b.a_blade;
  a_tuftRoot = b.a_tuftRoot;
  a_form = b.a_form;
  a_tone = b.a_tone;
  a_lie = b.a_lie;
  main_();
  // (One left out is put off the picture. The others: seen from the eye, as the land is.)
  if (!all(gl_Position == vec4f(2.0, 2.0, 2.0, 1.0))) {
    gl_Position = dr.u_see * vec4f(v_at - fr.u_eyeAt, 1.0);
  }
  return Bladed(placed(gl_Position), v_at, v_out, vec4f(v_color, v_thin_blades), vec4f(v_ground_blades, v_fade), v_air_blades, v_shine_blades, v_blue, v_orange, v_head.xy, v_head.zw);
}
var<private> gl_Position: vec4f;
