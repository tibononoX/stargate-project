// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, trip

fn main_() {
  var c: vec3f = vec3f(0.0);
  var a: f32 = 0.0;
  if (trp.u_pictured > 0.0) {
    let was: vec3f = wasAt(v_uv, 0.0);
    let spill: f32 = dot(wasAt(v_uv, 5.5), vec3f(0.3, 0.5, 0.2));
    let lum: f32 = dot(was, vec3f(0.3, 0.5, 0.2));
    // Too much light: its brights white, a cyan glow round them, its darks a slate blue.
    let hot: vec3f = 1.0 - exp(-(0.20 + 2.3 * lum * lum + 0.9 * lum + 1.5 * spill * spill + 0.5 * spill) * vec3f(0.55, 1.15, 1.75));
    c = hot;
    // How far it has broken up here: what is ahead goes first.
    let gone: f32 = smoothstep(0.0, 1.0, 2.1 * trp.u_smear - 1.1 * (1.0 - v_uv.x) + 0.16 * (spill - 0.5));
    if (gone > 0.0) {
      // (The lines a little aslant, closing in ahead, the more so as the eye turns that way and leaves them to its left.)
      let at: vec2f = vec2f(v_uv.x + trp.u_slid, 0.6 + (v_uv.y - 0.6) * (1.0 + (0.10 + 0.9 * trp.u_slid) * (v_uv.x + 0.4)));
      // (As long all over the view, longer and longer: were they longer here than there, their ends would draw lines across.)
      let long_: f32 = mix(0.014, 0.13, trp.u_smear * trp.u_smear);
      let fine: vec2f = dashAt(at, 470.0, long_, 1.4);
      let wide: vec2f = dashAt(at, 270.0, 1.7 * long_, 0.9);
      // What they are the light of: the picture drawn out behind them.
      var sum: vec3f = vec3f(0.0);
      for (var k: i32 = 0; k < 6; k++) {
        sum += wasAt(vec2f(at.x - gone * (0.02 + 0.30 * (f32(k) + fine.y) / 6.0), at.y), 3.0 + 1.5 * gone);
      }
      let from_: f32 = dot(sum / 6.0, vec3f(0.3, 0.5, 0.2));
      var drawn: vec3f = 1.0 - exp(-(0.20 + 1.1 * from_ + 1.3 * from_ * from_) * mix(vec3f(0.42, 0.95, 1.55), vec3f(0.16, 0.52, 1.10), gone));
      let glints: f32 = fine.x * 1.5 + wide.x * 0.9;
      drawn *= 0.80 + 0.20 * fine.y;
      drawn += glints * (0.16 + 1.0 * from_) * vec3f(0.55, 0.92, 1.0);
      c = mix(c, drawn, gone);
    }
    a = trp.u_pictured;
    // (It goes as light does: its whites through cyan and blue to the dark, over the tunnel it uncovers.)
    c = 1.0 - pow(1.0 - min(c, vec3f(0.985)), vec3f(a * a));
  }
  o = mix(vec4f(c, a), vec4f(1.0), trp.u_white);
}

var<private> o: vec4f;
