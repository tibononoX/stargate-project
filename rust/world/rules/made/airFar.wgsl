// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, lattice, lowSun, made/blocks, made/globe

fn airTo(way: vec3f, off: f32, high: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  let round_: f32 = atan2(way.z, way.x) / 6.2831853;
  let k: f32 = 0.5 + 63.0 * clamp((log2(off) - fr.u_farAir.x) / (fr.u_farAir.y - fr.u_farAir.x), 0.0, 1.0);
  let h: f32 = clamp((high - -3000.0) / 800.0, 0.0, 18.999);
  let h0: f32 = floor(h);
  let at0: vec2f = vec2f(round_, (h0 * 64.0 + k) / 1280.0);
  let at1: vec2f = at0 + vec2f(0.0, 64.0 / 1280.0);
  *light = fr.u_farAir.z * mix(look_u_farAirs(at0, 0).xyz, look_u_farAirs(at1, 0).xyz, h - h0);
  *through = mix(look_u_farAirs(at0, 1).xyz, look_u_farAirs(at1, 1).xyz, h - h0);
}

// How much of the star's own light, scattered once, each step of `airLight` has, where the land shades the air: laid by `landInAir_` (falls/airs) for the far air's
// picture and the far trees' dots, with the new light (docs/rust-plan/15-the-new-light, L4a); all of it for whoever lays none.
var<private> airShaded_: bool = false;
var<private> airOpens_: array<f32, 16>;
// Where a step of so many ends, from 0 to 1 of the way.
fn stepEnds_(i: i32, steps: i32, lean: f32) -> f32 {
  let u: f32 = (f32(i) + 1.0) / f32(steps);
  // (Never pow(0.0, k): Direct3D's may give NaN, which its min() turns white. The last step ends at t1 exactly.)
  let p: f32 = pow(max(select(1.0 - u, u, lean >= 0.0), 1e-6), abs(lean));
  return select(select(1.0 - p, p, lean >= 0.0), 1.0, i == steps - 1);
}

// `airLight` with the sun low, all of it by four wavelengths.
fn airLow_(o: vec3f, d: vec3f, t0: f32, t1: f32, steps: i32, lean: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  let its: LowAir_ = lowAir_(d);
  var thr: vec4f = vec4f(1.0);
  var sum: vec4f = vec4f(0.0);
  var before: f32 = 0.0;
  for (var i: i32 = 0; i < steps + fr.u_zero; i++) {
    let to: f32 = stepEnds_(i, steps, lean);
    let dt: f32 = (to - before) * (t1 - t0);
    let at: vec3f = o + d * (t0 + 0.5 * (before + to) * (t1 - t0));
    before = to;
    let n: vec4f = placedDensities(at, length(at) - 1.0);
    let gone: vec4f = lowTakes_(its, n) * dt;
    var opens: f32 = 1.0;
    if (airShaded_) {
      opens = airOpens_[i];
    }
    sum += thr * lowSends_(its, at, d, n, opens) * lowWithin_(gone) * dt;
    thr *= exp(-gone);
  }
  *through = clamp(rimColour_(thr), vec3f(0.0), vec3f(1.0));
  let wide: f32 = 0.8862269 * fr.u_glowAt.y;
  let inGlow: f32 = inBall(o, d, t0, t1, 1.0 + fr.u_glowAt.x + wide) - inBall(o, d, t0, t1, 1.0 + fr.u_glowAt.x - wide);
  *light = fr.u_star * rimColour_(sum) + fr.u_airglow * inGlow * select(vec3f(1.0), *through, length(o) < 1.0 + fr.u_glowAt.x);
}

// The air from o (its place, from the planet's middle) the way d, between t0 and t1 (radii): what it lets through, and the light it sends to the eye (the star's
// light scattered, the moon's, its own glow: linear). lean: its steps closer together towards t0 (over 1), towards t1 (under -1), or even (1).
fn airLight(o: vec3f, d: vec3f, t0: f32, t1: f32, steps: i32, lean: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  // (The sun low: by four wavelengths, `lowSun`; by day as it was; between the two by degrees.)
  let low_: f32 = lowShare_(o, d, t0, t1);
  if (low_ > 0.0) {
    airLow_(o, d, t0, t1, steps, lean, through, light);
    if (low_ >= 1.0) {
      return;
    }
  }
  let c: f32 = dot(d, fr.u_sunAt);
  let gasPhase: vec3f = vec3f(phaseR(c));
  let dustPhase: vec3f = phaseCS(fr.u_dustG, c);
  let hazePhase: vec3f = phaseCS(vec3f(fr.u_airs2.w), c);
  // (Each other body's phases along this way, once: as many as are there.)
  var gasPhaseM: array<vec3f, 6>;
  var dustPhaseM: array<vec3f, 6>;
  var hazePhaseM: array<vec3f, 6>;
  // (Those the star does not drown all along it: between two points of a way it stands no lower than at the lower of them.)
  let from_: vec3f = o + d * t0;
  let end_: vec3f = o + d * t1;
  let least_: f32 = leastLit_(min(dot(from_, fr.u_sunAt) / length(from_), dot(end_, fr.u_sunAt) / length(end_)));
  let under_: f32 = underAll_();
  var moons: i32 = 0;
  if (moons == 0 && fr.u_bodyLight[0].w > 0.0 && litOf_(0) > least_) {
    let cm: f32 = dot(d, fr.u_bodyAt[0]);
    gasPhaseM[0] = vec3f(phaseR(cm));
    dustPhaseM[0] = phaseCS(fr.u_dustG, cm);
    hazePhaseM[0] = phaseCS(vec3f(fr.u_airs2.w), cm);
    moons = 1;
  }
if (moons == 1 && fr.u_bodyLight[1].w > 0.0 && litOf_(1) > least_) {
    let cm: f32 = dot(d, fr.u_bodyAt[1]);
    gasPhaseM[1] = vec3f(phaseR(cm));
    dustPhaseM[1] = phaseCS(fr.u_dustG, cm);
    hazePhaseM[1] = phaseCS(vec3f(fr.u_airs2.w), cm);
    moons = 2;
  }
if (moons == 2 && fr.u_bodyLight[2].w > 0.0 && litOf_(2) > least_) {
    let cm: f32 = dot(d, fr.u_bodyAt[2]);
    gasPhaseM[2] = vec3f(phaseR(cm));
    dustPhaseM[2] = phaseCS(fr.u_dustG, cm);
    hazePhaseM[2] = phaseCS(vec3f(fr.u_airs2.w), cm);
    moons = 3;
  }
if (moons == 3 && fr.u_bodyLight[3].w > 0.0 && litOf_(3) > least_) {
    let cm: f32 = dot(d, fr.u_bodyAt[3]);
    gasPhaseM[3] = vec3f(phaseR(cm));
    dustPhaseM[3] = phaseCS(fr.u_dustG, cm);
    hazePhaseM[3] = phaseCS(vec3f(fr.u_airs2.w), cm);
    moons = 4;
  }
if (moons == 4 && fr.u_bodyLight[4].w > 0.0 && litOf_(4) > least_) {
    let cm: f32 = dot(d, fr.u_bodyAt[4]);
    gasPhaseM[4] = vec3f(phaseR(cm));
    dustPhaseM[4] = phaseCS(fr.u_dustG, cm);
    hazePhaseM[4] = phaseCS(vec3f(fr.u_airs2.w), cm);
    moons = 5;
  }
if (moons == 5 && fr.u_bodyLight[5].w > 0.0 && litOf_(5) > least_) {
    let cm: f32 = dot(d, fr.u_bodyAt[5]);
    gasPhaseM[5] = vec3f(phaseR(cm));
    dustPhaseM[5] = phaseCS(fr.u_dustG, cm);
    hazePhaseM[5] = phaseCS(vec3f(fr.u_airs2.w), cm);
    moons = 6;
  }
  var thr: vec3f = vec3f(1.0);
  var sum: vec3f = vec3f(0.0);
  var before: f32 = 0.0;
  for (var i: i32 = 0; i < steps + fr.u_zero; i++) {
    let to: f32 = stepEnds_(i, steps, lean);
    let dt: f32 = (to - before) * (t1 - t0);
    let at: vec3f = o + d * (t0 + 0.5 * (before + to) * (t1 - t0));
    before = to;
    let r: f32 = length(at);
    let high: f32 = r - 1.0;
    let n: vec4f = placedDensities(at, high);
    let sg: vec3f = fr.u_gasScatters * n.x;
    let sd: vec3f = fr.u_dustScatters * n.y;
    let sh: vec3f = fr.u_hazeScatters * n.z;
    let scatter: vec3f = sg + sd + sh;
    let ext: vec3f = takesAt(n);
    let w: vec3f = within(ext * dt) * dt;
    let h0: f32 = max(high, 0.0);
    let sun: f32 = dot(at, fr.u_sunAt) / r;
    var once: vec3f = sunThrough(h0, sun) * (sg * gasPhase + sd * dustPhase + sh * hazePhase);
    if (airShaded_) {
      once *= airOpens_[i];
    }
    var S: vec3f = once + manyTimes(h0, sun) * scatter;
    let leastHere_: f32 = leastLit_(sun);
    if (0 < moons && litOf_(0) > leastHere_) {
      let mu: f32 = dot(at, fr.u_bodyAt[0]) / r;
      if (mu > under_ || fr.u_bodyLight[0].w > 1.5) {
        S += fr.u_bodyLight[0].xyz * (sunThrough(h0, mu) * (sg * gasPhaseM[0] + sd * dustPhaseM[0] + sh * hazePhaseM[0]) + manyTimes(h0, mu) * scatter);
      }
    }
if (1 < moons && litOf_(1) > leastHere_) {
      let mu: f32 = dot(at, fr.u_bodyAt[1]) / r;
      if (mu > under_ || fr.u_bodyLight[1].w > 1.5) {
        S += fr.u_bodyLight[1].xyz * (sunThrough(h0, mu) * (sg * gasPhaseM[1] + sd * dustPhaseM[1] + sh * hazePhaseM[1]) + manyTimes(h0, mu) * scatter);
      }
    }
if (2 < moons && litOf_(2) > leastHere_) {
      let mu: f32 = dot(at, fr.u_bodyAt[2]) / r;
      if (mu > under_ || fr.u_bodyLight[2].w > 1.5) {
        S += fr.u_bodyLight[2].xyz * (sunThrough(h0, mu) * (sg * gasPhaseM[2] + sd * dustPhaseM[2] + sh * hazePhaseM[2]) + manyTimes(h0, mu) * scatter);
      }
    }
if (3 < moons && litOf_(3) > leastHere_) {
      let mu: f32 = dot(at, fr.u_bodyAt[3]) / r;
      if (mu > under_ || fr.u_bodyLight[3].w > 1.5) {
        S += fr.u_bodyLight[3].xyz * (sunThrough(h0, mu) * (sg * gasPhaseM[3] + sd * dustPhaseM[3] + sh * hazePhaseM[3]) + manyTimes(h0, mu) * scatter);
      }
    }
if (4 < moons && litOf_(4) > leastHere_) {
      let mu: f32 = dot(at, fr.u_bodyAt[4]) / r;
      if (mu > under_ || fr.u_bodyLight[4].w > 1.5) {
        S += fr.u_bodyLight[4].xyz * (sunThrough(h0, mu) * (sg * gasPhaseM[4] + sd * dustPhaseM[4] + sh * hazePhaseM[4]) + manyTimes(h0, mu) * scatter);
      }
    }
if (5 < moons && litOf_(5) > leastHere_) {
      let mu: f32 = dot(at, fr.u_bodyAt[5]) / r;
      if (mu > under_ || fr.u_bodyLight[5].w > 1.5) {
        S += fr.u_bodyLight[5].xyz * (sunThrough(h0, mu) * (sg * gasPhaseM[5] + sd * dustPhaseM[5] + sh * hazePhaseM[5]) + manyTimes(h0, mu) * scatter);
      }
    }
    sum += thr * S * w;
    thr *= exp(-ext * dt);
  }
  // The air's own glow: a thin shell as bright as its layer is in all (its half width times the root of pi), as long as the way is in it, never sampled
  // (its steps made rings of it); seen through the air under it from below it, through none from above.
  let wide: f32 = 0.8862269 * fr.u_glowAt.y;
  let inGlow: f32 = inBall(o, d, t0, t1, 1.0 + fr.u_glowAt.x + wide) - inBall(o, d, t0, t1, 1.0 + fr.u_glowAt.x - wide);
  let sent: vec3f = fr.u_star * sum + fr.u_airglow * inGlow * select(vec3f(1.0), thr, length(o) < 1.0 + fr.u_glowAt.x);
  *through = mix(thr, *through, low_);
  *light = mix(sent, *light, low_);
}
