// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, lattice, made/blocks, made/globe

fn airTo(way: vec3f, off: f32, high: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  let round_: f32 = atan2(way.z, way.x) / 6.2831853;
  let k: f32 = 0.5 + 63.0 * clamp((log2(off) - fr.u_farAir.x) / (fr.u_farAir.y - fr.u_farAir.x), 0.0, 1.0);
  let h: f32 = clamp((high - -3000.0) / 800.0, 0.0, 18.999);
  let h0: f32 = floor(h);
  let at0: vec2f = vec2f(round_, (h0 * 64.0 + k) / 2560.0);
  let at1: vec2f = at0 + vec2f(0.0, 64.0 / 2560.0);
  *light = fr.u_farAir.z * mix(look_u_farAirs(at0, 0.0).xyz, look_u_farAirs(at1, 0.0).xyz, h - h0);
  *through = mix(look_u_farAirs(at0 + vec2f(0.0, 0.5), 0.0).xyz, look_u_farAirs(at1 + vec2f(0.0, 0.5), 0.0).xyz, h - h0);
}

// The air from o (its place, from the planet's middle) the way d, between t0 and t1 (radii): what it lets through, and the light it sends to the eye (the star's
// light scattered, the moon's, its own glow: linear). lean: its steps closer together towards t0 (over 1), towards t1 (under -1), or even (1).
fn airLight(o: vec3f, d: vec3f, t0: f32, t1: f32, steps: i32, lean: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  let c: f32 = dot(d, fr.u_sunAt);
  let gasPhase: vec3f = vec3f(phaseR(c));
  let dustPhase: vec3f = phaseCS(fr.u_dustG, c);
  let hazePhase: vec3f = phaseCS(vec3f(fr.u_airs2.w), c);
  // (Each other body's phases along this way, once: as many as are there.)
  var gasPhaseM: array<vec3f, 6>;
  var dustPhaseM: array<vec3f, 6>;
  var hazePhaseM: array<vec3f, 6>;
  var moons: i32 = 0;
  for (var m: i32 = 0; m < 6; m++) {
    if (fr.u_bodyLight[m].w <= 0.0) {
      break;
    }
    let cm: f32 = dot(d, fr.u_bodyAt[m]);
    gasPhaseM[m] = vec3f(phaseR(cm));
    dustPhaseM[m] = phaseCS(fr.u_dustG, cm);
    hazePhaseM[m] = phaseCS(vec3f(fr.u_airs2.w), cm);
    moons = m + 1;
  }
  var thr: vec3f = vec3f(1.0);
  var sum: vec3f = vec3f(0.0);
  var before: f32 = 0.0;
  let k: f32 = abs(lean);
  for (var i: i32 = 0; i < steps + fr.u_zero; i++) {
    let u: f32 = (f32(i) + 1.0) / f32(steps);
    // (Never pow(0.0, k): Direct3D's may give NaN, which its min() turns white. The last step ends at t1 exactly.)
    let p: f32 = pow(max(select(1.0 - u, u, lean >= 0.0), 1e-6), k);
    let to: f32 = select(select(1.0 - p, p, lean >= 0.0), 1.0, i == steps - 1);
    let dt: f32 = (to - before) * (t1 - t0);
    let at: vec3f = o + d * (t0 + 0.5 * (before + to) * (t1 - t0));
    before = to;
    let r: f32 = length(at);
    let high: f32 = r - 1.0;
    let n: vec4f = densities(high);
    let sg: vec3f = fr.u_gasScatters * n.x;
    let sd: vec3f = fr.u_dustScatters * n.y;
    let sh: vec3f = fr.u_hazeScatters * n.z;
    let scatter: vec3f = sg + sd + sh;
    let ext: vec3f = takesAt(n);
    let w: vec3f = within(ext * dt) * dt;
    let h0: f32 = max(high, 0.0);
    let sun: f32 = dot(at, fr.u_sunAt) / r;
    var S: vec3f = sunThrough(h0, sun) * (sg * gasPhase + sd * dustPhase + sh * hazePhase) + manyTimes(h0, sun) * scatter;
    for (var m: i32 = 0; m < 6; m++) {
      if (m >= moons) {
        break;
      }
      let mu: f32 = dot(at, fr.u_bodyAt[m]) / r;
      S += fr.u_bodyLight[m].xyz * (sunThrough(h0, mu) * (sg * gasPhaseM[m] + sd * dustPhaseM[m] + sh * hazePhaseM[m]) + manyTimes(h0, mu) * scatter);
    }
    sum += thr * S * w;
    thr *= exp(-ext * dt);
  }
  *through = thr;
  // The air's own glow: a thin shell as bright as its layer is in all (its half width times the root of pi), as long as the way is in it, never sampled
  // (its steps made rings of it); seen through the air under it from below it, through none from above.
  let wide: f32 = 0.8862269 * fr.u_glowAt.y;
  let inGlow: f32 = inBall(o, d, t0, t1, 1.0 + fr.u_glowAt.x + wide) - inBall(o, d, t0, t1, 1.0 + fr.u_glowAt.x - wide);
  *light = fr.u_star * sum + fr.u_airglow * inGlow * select(vec3f(1.0), thr, length(o) < 1.0 + fr.u_glowAt.x);
}
