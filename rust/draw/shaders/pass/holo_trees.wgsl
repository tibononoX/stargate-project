//! uses: bound, trees, holo, made/pass_shady

var<private> gl_FragCoord: vec4f;

// Its pixel: none past the block's sides, nor where its leaf's or its twig's picture is cut (as the sun's map cuts it); else lit by its turn to the
// light, turned to the eye, amber in the jumper's room. Premultiplied.
@fragment
fn pixels(in: HoloLeaf) -> @location(0) vec4f {
  if (holoOff_(in.place)) {
    discard;
  }
  gl_FragCoord = in.at;
  v_mat = in.v_mat;
  v_uv = in.v_uv;
  v_k_shady = in.v_k;
  v_h = in.v_h;
  tr = treesOf[in.which];
  main_();
  var n = normalize(in.normal);
  if (dot(n, holo.eye.xyz - in.place) < 0.0) {
    n = -n;
  }
  let lit = holo.light.w + (1.0 - holo.light.w) * max(dot(n, holo.light.xyz), 0.0);
  let look = select(holo.thing, holo.room, in.in_room > 0.5);
  return vec4f(look.rgb * lit * look.a, look.a);
}
