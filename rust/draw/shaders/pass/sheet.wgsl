//! uses: bound, horizon, made/globe, made/pass_sheet

@fragment
fn pixels(in: SheetSeen) -> @location(0) vec4f {
  v_unit = in.v_unit;
  v_st = in.v_st;
  v_lit = in.v_lit;
  v_air_sheet = in.v_air;
  v_shine_sheet = in.v_shine;
  main_();
  return paintedOver(o);
}
