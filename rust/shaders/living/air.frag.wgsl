// The air between the eye and the land, for which the land's colours read it (airTable.ts AIR_FAR_FS).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: air.wgsl.

var<private> gl_FragCoord: vec4f;

var<private> o: vec4f;

// How thick the gas, the dust, the haze and the ozone are so high up (radii; under the gate's ground, thicker).
fn densities(high: f32) -> vec4f {
  let h: f32 = max(high, -0.0006);
  return vec4f(exp(-h / fr.u_airs.x), exp(-h / fr.u_airs.y), exp(-h / fr.u_airs2.x), max(0.0, 1.0 - abs(h - fr.u_airs2.y) / fr.u_airs2.z));
}

fn takesAt(n: vec4f) -> vec3f {
  return fr.u_gasTakes * n.x + fr.u_dustTakes * n.y + fr.u_hazeTakes * n.z + fr.u_ozoneTakes * n.w;
}

// How much of the sun's light is left so high up, at that height of it (its sine): its table holds the air's optical depth and how much of its disc shows.
fn sunThrough(high: f32, sun: f32) -> vec3f {
  // (An airless world's top 0: every height its ground's.)
  let at: vec2f = vec2f(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / max(fr.u_airs.z, 1e-9), 0.0, 1.0)));
  let t: vec4f = look_u_through((at * vec2f(255.0, 63.0) + 0.5) / vec2f(256.0, 64.0), 0.0);
  return t.w * exp(-t.xyz);
}

// The light scattered many times there, per unit of scattering; without its table, a little, as it was.
fn manyTimes(high: f32, sun: f32) -> vec3f {
  if (fr.u_manyOn < 0.5) {
    return 0.0035 * smoothstep(-0.16, 0.25, sun) * vec3f(0.7, 0.85, 1.0);
  }
  let at: vec2f = vec2f(0.5 + 0.5 * sun, clamp(high / fr.u_airs.z, 0.0, 1.0));
  return look_u_manyTimes((at * 31.0 + 0.5) / 32.0, 0.0).xyz;
}

fn phaseR(c: f32) -> f32 {
  return 0.0596831 * (1.0 + c * c);
}

fn phaseCS(g: vec3f, c: f32) -> vec3f {
  let g2: vec3f = g * g;
  return 0.1193662 * (1.0 - g2) * (1.0 + c * c) / ((2.0 + g2) * pow(max(vec3f(1e-4), 1.0 + g2 - 2.0 * g * c), vec3f(1.5)));
}

// (1 - exp(-x)) / x, as x goes to nothing too.
fn within(x: vec3f) -> vec3f {
  return mix(1.0 - 0.5 * x, (1.0 - exp(-x)) / max(x, vec3f(1e-6)), step(vec3f(1e-3), x));
}

// How long the way o + d t, from t0 to t1, is inside the ball of radius r round the planet's middle.
fn inBall(o: vec3f, d: vec3f, t0: f32, t1: f32, r: f32) -> f32 {
  let b: f32 = dot(o, d);
  let s: f32 = b * b - dot(o, o) + r * r;
  if (s <= 0.0) {
    return 0.0;
  }
  let q: f32 = sqrt(s);
  return max(0.0, min(t1, -b + q) - max(t0, -b - q));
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

// Where a way from the eye comes to a ball round the planet's middle (high: over the ground): the nearer and the farther; none: x > y.
fn meets(up: vec3f, d: vec3f, high: f32) -> vec2f {
  let r: f32 = 1.0 + fr.u_globe.y;
  let b: f32 = r * dot(up, d);
  let c: f32 = (fr.u_globe.y - high) * (r + 1.0 + high);
  var s: f32 = b * b - c;
  if (s < 0.0) {
    return vec2f(1.0, -1.0);
  }
  s = sqrt(s);
  // (Never two near numbers taken from one another.)
  let q: f32 = select(-b + s, -b - s, b > 0.0);
  return select(vec2f(c / q, q), vec2f(q, c / q), b > 0.0);
}

fn main_() {
  let p: vec2i = vec2i(gl_FragCoord.xy);
  let lets: bool = p.y >= 1280;
  let row: i32 = select(p.y, p.y - 1280, lets);
  let round_: f32 = (f32(p.x) + 0.5) / 96.0 * 6.2831853;
  let off: f32 = exp2(mix(fr.u_farAir.x, fr.u_farAir.y, f32(row % 64) / 63.0));
  let high: f32 = -3000.0 + 800.0 * f32(row / 64);
  // (The way to a point so far and so high, by the triangle of it, the eye and the planet's middle; one too near to be so low: straight down.)
  let y: f32 = fr.u_globe.y * world_.R_;
  var down: f32 = ((high - y) * (2.0 * world_.R_ + high + y) - off * off) / (2.0 * (world_.R_ + y) * off);
  down = clamp(down, -1.0, 1.0);
  let level: f32 = sqrt(max(0.0, 1.0 - down * down));
  let to: vec3f = fr.u_frame * vec3f(level * cos(round_), down, level * sin(round_));
  var through: vec3f;
  var light: vec3f;
  let into: f32 = max(0.0, meets(fr.u_frame[1], to, fr.u_airs.z).x);
  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, 8, select(-1.7, 1.7, fr.u_globe.y < fr.u_airs.z), &through, &light);
  o = vec4f(select(fr.u_farAir.z * light, through, lets), 1.0);
}

struct In {
  @builtin(position) at: vec4f,

}

struct Out {
  @location(0) o: vec4f,
}

@fragment
fn fs(in: In) -> Out {
  gl_FragCoord = in.at;
  main_();
  return Out(o);
}
