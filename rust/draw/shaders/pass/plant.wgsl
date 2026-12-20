//! uses: bound, plants, made/pass_plant

var<private> gl_FragCoord: vec4f;
// A plant is drawn once, lit: not its depth first.
fn isEarly_() -> bool { return false; }

@fragment
fn pixels(in: Sprung) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_local = in.v_local;
  v_normal = in.v_normal;
  v_colour = in.v_colour;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_how = in.v_how;
  v_at = in.v_at;
  v_k_plant = in.v_k;
  v_h = in.v_h;
  v_air_plant = in.v_air;
  v_shine_plant = in.v_shine;
  v_leaf = in.v_leaf;
  tr = treesOf[in.which];
  main_();
  return o;
}
