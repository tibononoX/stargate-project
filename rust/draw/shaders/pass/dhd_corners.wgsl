//! uses: bound, piece, dhd, made/pass_dhd_corners

@vertex
fn corners(c: DhdCorner) -> DhdSeen {
  a_at = c.a_at;
  a_out = c.a_out;
  a_part = c.a_part;
  main_();
  return DhdSeen(placed(gl_Position), v_at, v_out, v_part_dhd, v_key, v_air_dhd, v_shine_dhd, v_world);
}
var<private> gl_Position: vec4f;
