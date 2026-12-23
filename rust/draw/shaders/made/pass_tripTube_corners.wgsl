// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, made/inputs, trip

fn main_() {
  // (Nothing of it past its end, closed there.)
  let on: f32 = -3.0 + 26.7 * (exp(0.0075 * a_at.x) - 1.0);
  let far: f32 = min(on, trp.u_left);
  let i: f32 = numberAt(far);
  let turn: f32 = a_at.y * 6.28318530718;
  v_round = vec2f(cos(turn), sin(turn));
  v_out = normalize(ringAt_tripTube(i, 1) * v_round.x + ringAt_tripTube(i, 2) * v_round.y);
  v_end = clamp((on - trp.u_left) / 1.5, 0.0, 1.0);
  let skin: vec3f = v_out + trp.u_across * (dot(v_out, trp.u_across) * (trp.u_flat.x - 1.0)) + trp.u_upright * (dot(v_out, trp.u_upright) * (trp.u_flat.y - 1.0));
  v_rel = ringAt_tripTube(i, 0) + skin * trp.u_shell * (1.0 - v_end);
  v_far = far;
  gl_Position = laid_tripTube(seenAt(v_rel));
}

var<private> a_at: vec2f;
