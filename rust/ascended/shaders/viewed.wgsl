//! uses: bound, made/blocks, made/globe, made/groundPaint, made/pass_colour, textures/told

var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  gl_FragCoord = at;
  main_();
  var c = o.xyz;
  // (Light, as the game's scene holds it: through the eye's curve here, for no pass comes after this one as in the game, `tone`. Without it earth was near black and snow burnt out: ticket 207.)
  if (fr.u_albedo <= 0.5) { c = encoded(curved(c)); }
  let px = max(g_L * 0.7, 0.0005);
  // (What is under it: its height, or its brightness against its mean, each told grey.)
  if (pieceTold_.kinds.w >= 2) {
    let m = max(pieceTold_.kinds.x, 0);
    let mats = vec2i(m, max(pieceTold_.kinds.y, 0));
    let b = shareTold_(mats.y) * f32(mats.y != mats.x);
    if (pieceTold_.kinds.w == 2) {
      c = vec3f(mix(groundHeight(mats.x, metAt_, px), groundHeight(mats.y, metAt_, px), b));
    } else {
      c = vec3f(0.5 * groundOf(mats, vec2f(1.0 - b, b), 0.0001, v_at, dpdx(v_at), dpdy(v_at), groundPlanes(v_out), px).x);
    }
  }
  if (pieceTold_.covers.w != 0) { c = mix(c, vec3f(0.9, 0.55, 0.1), 1.0 - smoothstep(0.5, 0.56, edge_)); }
  // (A metre laid on it: a square of one, its sides as thick as a finger or two pixels.)
  if (pieceTold_.eye.w > 0.0) {
    let d = abs(max(abs(metAt_.x), abs(metAt_.y)) - 0.5);
    c = mix(c, vec3f(0.95, 0.8, 0.35), 1.0 - smoothstep(0.5, 1.0, d / max(0.012, 1.4 * px)));
  }
  let out_ = metOff_ < 0.0 || max(abs(metAt_.x), abs(metAt_.y)) > pieceTold_.place.x;
  return vec4f(select(c, pieceTold_.backdrop.xyz, out_), 1.0);
}
