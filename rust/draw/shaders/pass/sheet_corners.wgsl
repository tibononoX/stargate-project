//! uses: bound, piece, horizon, made/pass_sheet_corners

@vertex
fn corners(@location(0) st: vec2f) -> SheetSeen {
  a_st = st;
  main_();
  return SheetSeen(placed(gl_Position), v_unit, v_st, v_lit, v_air_sheet, v_shine_sheet);
}
var<private> gl_Position: vec4f;
