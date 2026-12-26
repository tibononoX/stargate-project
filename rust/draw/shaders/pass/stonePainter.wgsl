//! uses: bound, things, painted, made/flora, made/strewn, stones/dressed, stones/faced, stones/ice, stones/kinds

// A world's own stone as its pictures are made, a pixel of one of its sides (as today's rocks': made/pass_painter): its paint times a middling grey, its
// own colour, its moss and its dark skin given where it is seen; its way out, how much light is left, how ready it is for moss.
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: PaintedRock) -> Painting {
  gl_FragCoord = in.at;
  pn = paintsOf[in.side];
  let kind: i32 = i32(pn.which);
  let bed_: vec3f = vec3f(in.v_color.x, dpdx(in.v_color.x), dpdy(in.v_color.x));
  let on_: On_ = On_(in.v_spot, dpdx(in.v_spot), dpdy(in.v_spot), bed_, vec2f(dpdx(in.v_color.z), dpdy(in.v_color.z)), stoneSide_(in.v_side));
  // (What is under its ground is never seen.)
  if (in.v_spot.y < -0.01) {
    discard;
  }
  let n: vec3f = normalize(in.v_out);
  var bent_: vec3f = n;
  let wears_: i32 = faceOf_(kind, 0.37);
  var c: vec3f = vec3f(0.5);
  if (isIced_(kind)) {
    // (Of a middling size; of its own ice, its ground laid on it where it is seen.)
    let r_: f32 = select(0.8, 5.0, icedStands_(kind));
    let own_: vec3f = stoneTold_(kind, 1).xyz;
    let large_: On_ = On_(on_.at * 2.0 * r_, on_.dx * 2.0 * r_, on_.dy * 2.0 * r_, on_.bed, on_.rim, on_.side);
    c = 0.5 * icedStone_(kind, large_, &bent_, own_, r_, max(in.v_spot.y, 0.0) * 2.0 * r_, in.v_color.z, 0.37, pn.u_wide * 2.0 * r_, n.y).xyz / own_;
  } else if (wears_ >= 0) {
    c = stoneDressed_(kind, wears_, on_, &bent_, vec3f(0.5), vec2f(0.0), in.v_color.z, in.v_color.y, 0.37, pn.u_wide, n.y, 0.0, in.v_spot.y);
  }
  return Painting(vec4f(c, 1.0), vec4f(0.5 + 0.5 * dot(n, pn.u_right), 0.5 + 0.5 * dot(n, pn.u_up), 0.5 * in.v_color.y, (rockMoss_ + 0.6) / 2.4));
}
