//! uses: swift, bound, trees, made/pass_trees

var<private> gl_FragCoord: vec4f;
// The second of a tree's two passes: lit, where its depth is the nearest.
fn isEarly_() -> bool { return false; }

@fragment
fn pixels(in: Leafed) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_local = in.v_local;
  v_normal = in.v_normal;
  v_colour = in.v_colour;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_how = in.v_how;
  v_at = in.v_at;
  v_k_trees = in.v_k;
  v_h = in.v_h;
  v_foot = in.v_foot;
  v_air_trees = in.v_air;
  v_shine_trees = in.v_shine;
  tr = treesOf[in.which];
  main_();
  // (Told how fast it goes along the wind: swift.wgsl.)
  return vec4f(o.xyz, swiftTold_(in.v_swift));
}
