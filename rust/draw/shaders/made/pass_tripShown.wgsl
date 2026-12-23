// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, trip

fn main_() {
  var e: vec3f = lookHere_u_wall(v_uv).xyz + 0.10 * look_u_wall(v_uv, 3.0).xyz + 0.12 * look_u_wall(v_uv, 5.0).xyz;
  // (The light at the end floods all of it: more light, not a white laid over it, so that it goes by cyan.)
  e = e * trp.u_gain * (1.0 + 1.6 * trp.u_flood) + trp.u_flood * (0.35 + dot(look_u_wall(v_uv, 6.0).xyz, vec3f(0.2, 0.4, 0.4)) * trp.u_gain) * mix(vec3f(0.30, 0.85, 1.10), vec3f(0.42, 0.70, 1.10), trp.u_open);
  let c: vec3f = 1.0 - exp(-(e + vec3f(0.0, 0.016, 0.010)));
  // (Its darkest slopes without steps.)
  o = vec4f(c + (hash_tripShown(gl_FragCoord.xy) - 0.5) / 255.0, 1.0);
}

var<private> o: vec4f;
