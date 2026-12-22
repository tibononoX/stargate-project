//! uses: bound, things, painted, made/flora, made/strewn, stones/kinds, stones/paint

// A world's own stone as its pictures are made, a pixel of one of its sides (as today's rocks': made/pass_painter): its paint times a middling grey, its
// own colour, its moss and its dark skin given where it is seen; its way out, how much light is left, how ready it is for moss.
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: PaintedRock) -> Painting {
  gl_FragCoord = in.at;
  pn = paintsOf[in.side];
  let kind: i32 = i32(pn.which);
  let cut_: f32 = rockCut(in.v_color.x, in.v_spot);
  // (What is under its ground is never seen.)
  if (in.v_spot.y < -0.01) {
    discard;
  }
  let n: vec3f = normalize(in.v_out);
  var bent_: vec3f = n;
  let c: vec3f = stonePaint_(kind, in.v_spot, &bent_, in.v_color.x, vec3f(0.5), vec3f(0.0), vec2f(0.0), in.v_color.z, in.v_color.y, 0.37, pn.u_wide, n.y, 0.0, in.v_spot.y, cut_);
  return Painting(vec4f(c, 1.0), vec4f(0.5 + 0.5 * dot(n, pn.u_right), 0.5 + 0.5 * dot(n, pn.u_up), 0.5 * in.v_color.y, (rockMoss_ + 0.6) / 2.4));
}
