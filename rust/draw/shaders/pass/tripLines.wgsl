//! uses: bound, trip, made/flora

// One's last view, the place behind the water, as the tunnel takes one (the owner, 2026-12-25, by a clip of "The Ark of Truth"): it and whoever is in it
// drawn out into fine level lines, what is ahead first, each keeping the colour of the picture it came from; then the dark between them, till the last
// are gone over the tunnel they uncover. No flash. (After `tripPicture`, today's, bleached by a flash: made/pass_tripPicture.wgsl.) And the white at the
// trip's end.
var<private> gl_FragCoord: vec4f;

@fragment
fn pixels(in: TripWhole) -> @location(0) vec4f {
  gl_FragCoord = in.at;
  v_uv = in.v_uv;
  var c = vec3f(0.0);
  var a = 0.0;
  if (trp.u_pictured > 0.0) {
    let was = wasAt(v_uv, 0.0);
    let bright = dot(wasAt(v_uv, 5.0), vec3f(0.3, 0.5, 0.2));
    c = was;
    a = trp.u_pictured;
    // How far it has broken up here: what is ahead goes first.
    let gone = smoothstep(0.0, 1.0, 2.1 * trp.u_smear - 1.1 * (1.0 - v_uv.x) + 0.16 * (bright - 0.5) * min(1.0, 4.0 * trp.u_smear));
    if (gone > 0.0) {
      // (The lines a little aslant, closing in ahead, the more so as the eye turns that way and leaves them to its left.)
      let at = vec2f(v_uv.x + trp.u_slid, 0.6 + (v_uv.y - 0.6) * (1.0 + (0.10 + 0.9 * trp.u_slid) * (v_uv.x + 0.4)));
      let long_ = mix(0.02, 0.20, trp.u_smear * trp.u_smear);
      let fine = dashAt(at, 560.0, long_, 1.5);
      let wide = dashAt(at, 300.0, 1.7 * long_, 1.0);
      // The picture drawn out along them, each line by a length of its own.
      var sum = vec3f(0.0);
      for (var k = 0; k < 8; k++) {
        sum += wasAt(vec2f(at.x - gone * (0.10 + 0.55 * fine.y) * trp.u_smear * (f32(k) + 0.5 * fine.y) / 8.0, at.y), 0.6 + 1.6 * gone);
      }
      var drawn = sum / 8.0;
      let light = dot(drawn, vec3f(0.3, 0.5, 0.2));
      drawn = drawn * mix(vec3f(1.0), vec3f(0.42, 0.74, 0.93), gone) * mix(1.0, 0.66 + 0.40 * fine.y, gone);
      drawn += gone * (1.3 * fine.x + 0.8 * wide.x) * (0.12 + 0.7 * light) * vec3f(0.62, 0.93, 1.0);
      c = mix(was, drawn, gone);
      // (The dark comes between them: each line goes in its own time.)
      a *= smoothstep(0.0, 0.30, 1.30 * trp.u_pictured - fine.y);
    }
    c = min(c, vec3f(0.985)) * a;
  }
  o = mix(vec4f(c, a), vec4f(1.0), trp.u_white);
  return o;
}
var<private> o: vec4f;
