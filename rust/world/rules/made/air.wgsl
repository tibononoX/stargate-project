// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, lattice, made/blocks

fn mistAlong(off: f32, rise: f32) -> vec2f {
  if (fr.u_mist.x + fr.u_mist.z <= 0.0) {
    return vec2f(0.0);
  }
  let high: vec2f = vec2f(fr.u_mist.y, fr.u_mist.w);
  let k: vec2f = clamp(rise / high, vec2f(-8.0), vec2f(30.0));
  let thick: vec2f = mix(high * (1.0 - exp(-k)) / max(abs(rise), 1e-3) * sign(rise), vec2f(1.0), step(abs(k), vec2f(1e-3)));
  return vec2f(fr.u_mist.x, fr.u_mist.z) * thick * off;
}

fn mistVeil(high: f32, direct: ptr<function, vec3f>, ambient: ptr<function, vec3f>, sine: f32) {
  if (fr.u_mist.x + fr.u_mist.z <= 0.0) {
    return;
  }
  let hh: vec2f = vec2f(fr.u_mist.y, fr.u_mist.w);
  let tau: vec2f = vec2f(fr.u_mist.x, fr.u_mist.z) * hh * exp(clamp(-(high - fr.u_mistEye) / hh, vec2f(-30.0), vec2f(8.0))) / max(sine, 0.05);
  let lost: vec2f = 1.0 - exp(-tau);
  let down: vec2f = 1.0 - tau * vec2f(0.15, 0.3) / (2.0 + tau * vec2f(0.15, 0.3));
  let gone: vec3f = (*direct) * max(sine, 0.0);
  *direct *= (1.0 - lost.x) * (1.0 - lost.y);
  *ambient += gone * (lost.x * down.x + (1.0 - lost.x) * lost.y * down.y * vec3f(0.97, 0.85, 0.6));
}

fn skyLightAt(high: f32, sun: f32) -> vec3f {
  let at: vec2f = vec2f(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / max(fr.u_airs.z, 1e-9), 0.0, 1.0)));
  return look_u_skyLight((at * vec2f(63.0, 15.0) + 0.5) / vec2f(64.0, 16.0), 0.0).xyz;
}
