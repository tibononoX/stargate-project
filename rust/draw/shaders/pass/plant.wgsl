//! uses: swift, bound, plants, made/pass_plant

var<private> gl_FragCoord: vec4f;
// Lit: today's plants drawn once; those of a world's own kinds where their depth, drawn first, is the nearest (sown_early.wgsl).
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
  v_foot = in.v_foot.xyz;
  v_snowed = in.v_foot.z;
  v_kept = in.v_foot.w;
  v_air_plant = in.v_air;
  v_shine_plant = in.v_shine;
  v_leaf = in.v_leaf;
  tr = treesOf[in.which];
  main_();
  // (Told how fast it goes along the wind: swift.wgsl.)
  return vec4f(o.xyz, swiftTold_(in.v_swift));
}
