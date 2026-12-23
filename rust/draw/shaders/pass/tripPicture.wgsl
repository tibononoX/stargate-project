//! uses: bound, trip, made/pass_tripPicture

@fragment
fn pixels(in: TripWhole) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_uv = in.v_uv;
  main_();
  return o;
}
var<private> gl_FragCoord: vec4f;
