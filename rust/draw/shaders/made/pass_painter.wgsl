// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, made/inputs, made/painted, made/strewn, painted

fn main_() {
  // (What is under its ground is never seen.)
  let cut_: f32 = rockCut(v_color.x, v_spot);
  if (v_spot.y < -0.01) {
    discard;
  }
  let n: vec3f = normalize(v_out);
  let own: bool = v_color.x >= 0.0;
  let which: i32 = i32(-v_color.x - 0.5);
  let left: f32 = select(1.0, mix(0.55, 1.08, smoothstep(0.0, 0.55, v_spot.y)), pn.u_bush > 0.5);
  if (pn.u_rocky > 0.5) {
    var bent_: vec3f = n;
    o = vec4f(rockPaint_painter(v_spot, &bent_, (v_color.x - -3.0) / 0.4, vec3f(0.5), vec3f(0.0), vec4f(0.0, 0.0, 0.0, v_color.z), v_color.y, 0.37, pn.u_wide, n.y, 0.0, v_spot.y, cut_), 1.0);
    o1 = vec4f(0.5 + 0.5 * dot(n, pn.u_right), 0.5 + 0.5 * dot(n, pn.u_up), 0.5 * v_color.y, (rockMoss_ + 0.6) / 2.4);
    return;
  }
  o = vec4f(select(vec3f(0.0), v_color, own), 1.0);
  o1 = vec4f(0.5 + 0.5 * dot(n, pn.u_right), 0.5 + 0.5 * dot(n, pn.u_up), select(0.0, 0.5 * left * v_color.y, !own && which == pn.u_pair.x), select(0.0, 0.5 * left * v_color.y, !own && which == pn.u_pair.y));
}

var<private> o: vec4f;
