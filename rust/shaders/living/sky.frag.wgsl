// The sky (glSky360.ts).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: sky.wgsl.

var<private> gl_FragCoord: vec4f;

var<private> v_at: vec2f;

var<private> o: vec4f;

// How much of a disc of angular radius a one of radius b hides, their middles apart (radians): heavens.ts covered.
fn discCover(a: f32, b: f32, apart: f32) -> f32 {
  if (apart >= a + b) {
    return 0.0;
  }
  if (apart <= abs(b - a)) {
    return select((b * b) / ((a * a)), 1.0, b >= a);
  }
  let x: f32 = ((apart * apart + a * a - b * b)) / ((2.0 * apart));
  let y: f32 = apart - x;
  let lens: f32 = a * a * acos(clamp(x / a, -1.0, 1.0)) - x * sqrt(max(0.0, a * a - x * x)) + b * b * acos(clamp(y / b, -1.0, 1.0)) - y * sqrt(max(0.0, b * b - y * y));
  return clamp(lens / ((3.1415927 * a * a)), 0.0, 1.0);
}

// Its air's glow along a way passing so far from its middle (its radii) outside it, its layer met along it: a few steps along it.
fn nearGlowPast(rho: f32) -> vec3f {
  let top: f32 = 1.0 + fr.u_nearGlowAt.x + 3.0 * fr.u_nearGlowAt.y;
  if (rho >= top) {
    return vec3f(0.0);
  }
  let half_: f32 = sqrt(top * top - rho * rho);
  var sum: f32 = 0.0;
  for (var k: i32 = 0; k < 12; k++) {
    let s: f32 = half_ * ((((f32(k) + 0.5)) / 6.0 - 1.0));
    let h: f32 = sqrt(rho * rho + s * s) - 1.0 - fr.u_nearGlowAt.x;
    sum += exp(-h * h / ((fr.u_nearGlowAt.y * fr.u_nearGlowAt.y)));
  }
  return fr.u_nearGlow * sum * half_ / 6.0;
}

fn dithered(c: vec3f) -> vec3f {
  let n: vec3f = fract(52.9829189 * fract(gl_FragCoord.x * vec3f(0.06711056, 0.00583715, 0.04113713) + gl_FragCoord.y * vec3f(0.00583715, 0.06711056, 0.07193321)));
  return c + ((n - 0.5)) / 255.0;
}

// The way the sunlight comes to its air: how many times its air straight up it crosses (x), the share of it lit from the top down (y), where its shadow ends (z).
fn planetSunWay(a0: vec4f, e: f32) -> vec3f {
  let chap: f32 = sqrt(1.5707963 / a0.w);
  if (e >= 0.0) {
    return vec3f(min(chap, 1.0 / max(e, 1e-3)), 1.0, 0.0);
  }
  let high: f32 = ((inverseSqrt(max(1.0 - e * e, 1e-6)) - 1.0)) / a0.w;
  return vec3f(chap * ((2.0 - exp(-high))), exp(-high), high);
}

fn planetScattered(a0: vec4f, a1: vec4f, a2: vec4f, c: f32) -> vec3f {
  let g: f32 = a1.w;
  return ((a0.xyz * 0.0596831 * ((1.0 + c * c)) + a1.xyz * 0.0795775 * ((1.0 - g * g)) / pow(max(1.0 + g * g - 2.0 * g * c, 1e-6), 1.5))) / max(a2.xyz, vec3f(1e-6));
}

fn planetFaceAir(a0: vec4f, a1: vec4f, a2: vec4f, e: f32, m: f32, c: f32) -> vec3f {
  let w: vec3f = planetSunWay(a0, e);
  let t: vec3f = max(a2.xyz, vec3f(1e-6));
  let m1: vec3f = w.x * ((a2.xyz - a1.w * a1.xyz)) / t;
  return planetScattered(a0, a1, a2, c) * m / ((m + m1)) * ((1.0 - exp(-t * w.y * ((m + m1)))));
}

fn planetLimbAir(a0: vec4f, a1: vec4f, a2: vec4f, e: f32, z: f32, column: f32, c: f32) -> vec3f {
  let w: vec3f = planetSunWay(a0, e);
  let lit: f32 = select(exp(-max(0.0, w.z - z)), 1.0, e >= 0.0);
  return planetScattered(a0, a1, a2, c) * lit * exp(-(a2.xyz - a1.w * a1.xyz) * w.x * exp(-max(w.z, z))) * ((1.0 - exp(-a2.xyz * column)));
}

fn planetThrough(a0: vec4f, a1: vec4f, a2: vec4f, m: f32) -> vec3f {
  return exp(-max(a2.xyz - a0.xyz - a1.xyz, vec3f(0.0)) * m) * 2.0 / ((2.0 + ((a0.xyz + ((1.0 - a1.w)) * a1.xyz)) * m));
}

fn planetFace(a0: vec4f, a1: vec4f, a2: vec4f, deck: f32, ground: vec3f, mu: f32, mu0: f32, c: f32) -> vec3f {
  let lit: f32 = max(mu0, 0.0);
  if (a0.w < 0.0) {
    return ground * lit / 3.1415927;
  }
  if (a0.w == 0.0) {
    return ground * lit / ((lit + max(mu, 1e-3))) / 12.566371;
  }
  let chap: f32 = sqrt(1.5707963 / a0.w);
  let m: f32 = min(chap, 1.0 / max(mu, 1e-3));
  let under: vec3f = a2.w * ((deck + ((1.0 - deck)) * ((1.0 - deck)) * ground / ((1.0 - deck * ground)))) + ((1.0 - a2.w)) * ground;
  let scatters: vec3f = a0.xyz + ((1.0 - a1.w)) * a1.xyz;
  let back: vec3f = scatters / ((2.0 + scatters));
  return under * lit / 3.1415927 * planetThrough(a0, a1, a2, min(chap, 1.0 / max(lit, 1e-3))) * planetThrough(a0, a1, a2, m) / ((1.0 - back * under)) + planetFaceAir(a0, a1, a2, mu0, m, c);
}

fn planetLimb(a0: vec4f, a1: vec4f, a2: vec4f, q: f32, e: f32, c: f32) -> vec3f {
  let z: f32 = ((q - 1.0)) / a0.w;
  return planetLimbAir(a0, a1, a2, e, z, 2.0 * sqrt(1.5707963 / a0.w) * exp(-z), c) * ((1.0 - smoothstep(7.0, 9.0, z)));
}

// A way turned by a turn (neighbours.ts turned).
fn planetTurned(q: vec4f, v: vec3f) -> vec3f {
  return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

// Which face of a cube a way is on and where (globeMap.ts wayFace, the graphics card's own order): s, t, face.
fn cubeAt(d: vec3f) -> vec3f {
  let a: vec3f = abs(d);
  if (a.x >= a.y && a.x >= a.z) {
    return select(vec3f(d.z / a.x, -d.y / a.x, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 1.0), vec3f(-d.z / a.x, -d.y / a.x, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 0.0), d.x > 0.0);
  }
  if (a.y >= a.z) {
    return select(vec3f(d.x / a.y, -d.z / a.y, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 3.0), vec3f(d.x / a.y, d.z / a.y, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 2.0), d.y > 0.0);
  }
  return select(vec3f(-d.x / a.z, -d.y / a.z, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 5.0), vec3f(d.x / a.z, -d.y / a.z, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 4.0), d.z > 0.0);
}

fn asSeen(x_in: vec3f) -> vec3f {
  var x = x_in;
  x = max(x, vec3f(0.0));
  let cd: f32 = select(1e9, dot(x, vec3f(0.2126, 0.7152, 0.0722)) * fr.u_adapted.y, fr.u_adapted.y > 0.0);
  // (None at all from 10^0.5 cd/m² up, where the cones see alone: no logarithm worked out a pixel by day.)
  if (cd < 3.1623) {
    let rods: f32 = 0.85 * ((1.0 - smoothstep(-2.5, 0.5, log(max(cd, 1e-9)) * 0.4342945)));
    // (What the rods see of it, blue-green the most, as a blue-grey.)
    x = mix(x, dot(x, vec3f(0.02, 0.55, 0.43)) * vec3f(0.75, 1.02, 1.55), rods);
  }
  let m: f32 = max(x.x, max(x.y, x.z));
  let kept: vec3f = x * ((((1.0 - exp(-m))) / max(m, 1e-6)));
  // (What is very bright, the sun and the moon, its aureole, goes white as it does in the eye.)
  let t: vec3f = clamp(mix(kept, 1.0 - exp(-x), 0.25 + 0.6 * smoothstep(2.0, 14.0, m)), vec3f(0.0), vec3f(1.0));
  // (Made for the screen as it takes it, sRGB (IEC 61966-2-1), by its usual fit of three roots, within 0.007 of it: the light itself is linear, the
  // screen's numbers are not; shown as they were, every colour came out darker and more saturated than it is (docs/real-sky-plan/05 phase 2).)
  let s1: vec3f = sqrt(t);
  let s2: vec3f = sqrt(s1);
  return clamp(0.662002687 * s1 + 0.68412206 * s2 - 0.323583601 * sqrt(s2) - 0.022541147 * t, vec3f(0.0), vec3f(1.0));
}

fn glareAt(d: vec3f) -> vec3f {
  let off: f32 = max(0.3, degrees(acos(clamp(dot(d, fr.u_glareWay), -1.0, 1.0))));
  var g: vec3f = fr.u_glare.xyz * fr.u_glare.w * ((10.0 / ((off * off * off)) + 0.6 / ((off * off))));
  // (Its other suns' too, each as bright as it is.)
  for (var i: i32 = 0; i < 2; i++) {
    if (i >= fr.u_sunCount) {
      break;
    }
    let o: f32 = max(0.3, degrees(acos(clamp(dot(d, fr.u_suns[i].xyz), -1.0, 1.0))));
    g += fr.u_sunsGlare[i].xyz * ((10.0 / ((o * o * o)) + 0.6 / ((o * o))));
  }
  return g;
}

fn skyAt(d: vec3f) -> vec2f {
  let e: f32 = asin(clamp(d.y, -1.0, 1.0)) / 1.5707963;
  return vec2f(atan2(d.x, d.z) / 6.2831853 + 0.5, 0.5 + 0.5 * sign(e) * sqrt(abs(e)));
}

fn skyAlong(d: vec3f) -> vec3f {
  let c: vec3f = look_u_skyView(skyAt(d), 0.0).xyz;
  var t1_: vec3f;
  if (fr.u_skyHdr.x > 0.5) {
    t1_ = asSeen(fr.u_skyHdr.y * c);
  } else {
    t1_ = c;
  }
  return t1_;
}

fn mistAlong(off: f32, rise: f32) -> vec2f {
  if (fr.u_mist.x + fr.u_mist.z <= 0.0) {
    return vec2f(0.0);
  }
  let high: vec2f = vec2f(fr.u_mist.y, fr.u_mist.w);
  let k: vec2f = clamp(rise / high, vec2f(-8.0), vec2f(30.0));
  let thick: vec2f = mix(high * ((1.0 - exp(-k))) / max(abs(rise), 1e-3) * sign(rise), vec2f(1.0), step(abs(k), vec2f(1e-3)));
  return vec2f(fr.u_mist.x, fr.u_mist.z) * thick * off;
}

// What the giant's air swallows straight up, by colour, all of it; and what its haze scatters of it.
fn giantTakes() -> vec3f {
  return fr.u_giantAir.y * ((fr.u_giantAir.z * vec3f(0.25, 0.5, f32(1)) + ((1.0 - fr.u_giantAir.z)) * 0.60)) + fr.u_giantAbsorb;
}

fn giantHaze() -> vec3f {
  return fr.u_giantAir.y * ((1.0 - fr.u_giantAir.z)) * 0.60 * fr.u_giantHaze;
}

// The sunlight reaching its air at p (its radii, from its middle), hp scale heights up, through what is over it (its haze's forward-scattered light going
// on), and how much of its air there is lit: under the sun's horizon only what rises above its shadow, the light grazing through its air, reddened: its
// terminator soft, a band of sunsets along it.
fn giantSunAt(p: vec3f, hp: f32, lit: ptr<function, f32>) -> vec3f {
  let h: f32 = fr.u_giantAir.x;
  let chap: f32 = sqrt(1.5707963 / h);
  let e: f32 = dot(normalize(p), fr.u_sunway);
  let take: vec3f = giantTakes() - giantHaze() * fr.u_giantAir.w;
  if (e >= 0.0) {
    *lit = 1.0;
    return exp(-take * exp(-hp) * min(chap, 1.0 / max(e, 1e-3)));
  }
  let high: f32 = ((inverseSqrt(max(1.0 - e * e, 1e-6)) - 1.0)) / h;
  *lit = exp(-max(0.0, high - hp));
  return exp(-take * 2.0 * chap * exp(-max(high, hp)));
}

// The light its air sends the eye along d, met at p hp scale heights up, column times its air straight up on the way: its gas's blue (Rayleigh's) and
// its haze's own colour, mostly forward (Henyey and Greenstein's), once scattered; and what it lets through of what is behind (its forward light going on).
fn giantAirAt(p: vec3f, hp: f32, column: f32, d: vec3f, through_: ptr<function, vec3f>) -> vec3f {
  let takes: vec3f = giantTakes();
  let haze: vec3f = giantHaze();
  *through_ = exp(-(takes - haze * fr.u_giantAir.w) * column);
  var lit: f32;
  let sun: vec3f = giantSunAt(p, hp, &lit);
  let c: f32 = dot(fr.u_sunway, d);
  let g: f32 = fr.u_giantAir.w;
  let scatter: vec3f = fr.u_giantAir.y * fr.u_giantAir.z * vec3f(0.25, 0.5, f32(1)) * 0.0596831 * ((1.0 + c * c)) + haze * 0.0795775 * ((1.0 - g * g)) / pow(1.0 + g * g - 2.0 * g * c, 1.5);
  return fr.u_sun.xyz * sun * lit * scatter / max(takes, vec3f(1e-6)) * ((1.0 - exp(-takes * column)));
}

// How dense its rings are rho of its radii from its middle, and how bright the ringlet there is.
fn ringAt(rho: f32) -> vec2f {
  if (rho < fr.u_rings.x || rho > fr.u_rings.y) {
    return vec2f(0.0, 1.0);
  }
  let x: f32 = ((rho - fr.u_rings.x)) / max(fr.u_rings.y - fr.u_rings.x, 1e-6);
  var o_: vec2f = vec2f(0.0, 1.0);
  for (var i: i32 = 0; i < 10; i++) {
    if (f32(i) >= fr.u_rings.z) {
      break;
    }
    let l: vec4f = fr.u_ringlets[i];
    let inside: f32 = smoothstep(l.x - 0.003, l.x + 0.003, x) * ((1.0 - smoothstep(l.y - 0.003, l.y + 0.003, x)));
    if (inside * l.z > o_.x) {
      o_ = vec2f(inside * l.z, l.w);
    }
  }
  return o_;
}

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
  let t: vec4f = look_u_through(((at * vec2f(255.0, 63.0) + 0.5)) / vec2f(256.0, 64.0), 0.0);
  return t.w * exp(-t.xyz);
}

// The light scattered many times there, per unit of scattering; without its table, a little, as it was.
fn manyTimes(high: f32, sun: f32) -> vec3f {
  if (fr.u_manyOn < 0.5) {
    return 0.0035 * smoothstep(-0.16, 0.25, sun) * vec3f(0.7, 0.85, 1.0);
  }
  let at: vec2f = vec2f(0.5 + 0.5 * sun, clamp(high / fr.u_airs.z, 0.0, 1.0));
  return look_u_manyTimes(((at * 31.0 + 0.5)) / 32.0, 0.0).xyz;
}

fn phaseR(c: f32) -> f32 {
  return 0.0596831 * ((1.0 + c * c));
}

fn phaseCS(g: vec3f, c: f32) -> vec3f {
  let g2: vec3f = g * g;
  return 0.1193662 * ((1.0 - g2)) * ((1.0 + c * c)) / ((((2.0 + g2)) * pow(max(vec3f(1e-4), 1.0 + g2 - 2.0 * g * c), vec3f(1.5))));
}

// (1 - exp(-x)) / x, as x goes to nothing too.
fn within(x: vec3f) -> vec3f {
  return mix(1.0 - 0.5 * x, ((1.0 - exp(-x))) / max(x, vec3f(1e-6)), step(vec3f(1e-3), x));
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
    let u: f32 = ((f32(i) + 1.0)) / f32(steps);
    // (Never pow(0.0, k): Direct3D's may give NaN, which its min() turns white. The last step ends at t1 exactly.)
    let p: f32 = pow(max(select(1.0 - u, u, lean >= 0.0), 1e-6), k);
    let to: f32 = select(select(1.0 - p, p, lean >= 0.0), 1.0, i == steps - 1);
    let dt: f32 = ((to - before)) * ((t1 - t0));
    let at: vec3f = o + d * ((t0 + 0.5 * ((before + to)) * ((t1 - t0))));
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
    var S: vec3f = sunThrough(h0, sun) * ((sg * gasPhase + sd * dustPhase + sh * hazePhase)) + manyTimes(h0, sun) * scatter;
    for (var m: i32 = 0; m < 6; m++) {
      if (m >= moons) {
        break;
      }
      let mu: f32 = dot(at, fr.u_bodyAt[m]) / r;
      S += fr.u_bodyLight[m].xyz * ((sunThrough(h0, mu) * ((sg * gasPhaseM[m] + sd * dustPhaseM[m] + sh * hazePhaseM[m])) + manyTimes(h0, mu) * scatter));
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

fn throughAir(c: vec3f, through: vec3f, shines: vec3f) -> vec3f {
  return 1.0 - ((1.0 - min(c * through, vec3f(1.0)))) * ((1.0 - shines));
}

// Where a way from the eye comes to a ball round the planet's middle (high: over the ground): the nearer and the farther; none: x > y.
fn meets(up: vec3f, d: vec3f, high: f32) -> vec2f {
  let r: f32 = 1.0 + fr.u_globe.y;
  let b: f32 = r * dot(up, d);
  let c: f32 = ((fr.u_globe.y - high)) * ((r + 1.0 + high));
  var s: f32 = b * b - c;
  if (s < 0.0) {
    return vec2f(1.0, -1.0);
  }
  s = sqrt(s);
  // (Never two near numbers taken from one another.)
  let q: f32 = select(-b + s, -b - s, b > 0.0);
  return select(vec2f(c / q, q), vec2f(q, c / q), b > 0.0);
}

fn one3(i: vec3i, n: i32) -> f32 {
  var h: u32 = ((((u32(i.x) * 374761393u)) ^ ((u32(i.y) * 668265263u))) ^ ((u32(i.z) * 2246822519u))) ^ ((u32(n) * 1274126177u));
  h = ((h ^ ((h >> 13u)))) * 1103515245u;
  return f32(h ^ ((h >> 16u))) / 4294967296.0;
}

// (p counted from a whole cell of its lattice, c: worked out so from a place near by, p stays small, exact however far the lattice goes.)
fn same3In(c: vec3i, p: vec3f, n: i32) -> f32 {
  // (One floor for the cell and the place in it: the card's fract() and floor() could disagree on a point all but on a cell's edge, and the noise
  // jumped a whole cell there: the map read 110 km aside, the owner's spikes, 2026-12-10.)
  let cell: vec3f = floor(p);
  let i: vec3i = c + vec3i(cell);
  var f: vec3f = p - cell;
  f = f * f * ((3.0 - 2.0 * f));
  var a: vec4f = vec4f(one3(i, n), one3(i + vec3i(1, 0, 0), n), one3(i + vec3i(0, 1, 0), n), one3(i + vec3i(1, 1, 0), n));
  let b: vec4f = vec4f(one3(i + vec3i(0, 0, 1), n), one3(i + vec3i(1, 0, 1), n), one3(i + vec3i(0, 1, 1), n), one3(i + vec3i(1, 1, 1), n));
  a = mix(a, b, f.z);
  return mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y);
}

fn same3(p: vec3f, n: i32) -> f32 {
  return same3In(vec3i(0), p, n);
}

// Turned as little as takes the way a to the way b.
fn carried(v: vec3f, a: vec3f, b: vec3f) -> vec3f {
  return v - ((a + b)) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v);
}

// All of the planet and its air the way d (as the planet has it), over what is behind it; px: how much of the way a pixel is.
fn globeOver(behind: vec3f, d: vec3f, px: f32) -> vec3f {
  let up: vec3f = fr.u_frame[1];
  let o: vec3f = up * ((1.0 + fr.u_globe.y));
  var air: vec2f = meets(up, d, fr.u_airs.z);
  if (air.x > air.y || air.y <= 0.0) {
    return behind;
  }
  air.x = max(air.x, 0.0);
  let land: vec2f = meets(up, d, world_.globeUnder_);
  let hits: bool = land.x <= land.y && land.x > 0.0;
  var through: vec3f;
  var light: vec3f;
  let inside: bool = length(o) - 1.0 < fr.u_airs.z;
  if (hits) {
    airLight(o, d, air.x, land.x, 16, select(-1.7, 1.7, inside), &through, &light);
  } else {
    // (Along the limb, closer steps on each side of where the way passes nearest the ground, where its air is thickest: no rings.)
    let mid: f32 = clamp(-dot(o, d), air.x, air.y);
    if (mid - air.x < 1e-7) {
      airLight(o, d, air.x, air.y, 16, 1.7, &through, &light);
    } else {
      var far: vec3f;
      var more: vec3f;
      airLight(o, d, air.x, mid, 12, -1.7, &through, &light);
      airLight(o, d, mid, air.y, 12, 1.7, &far, &more);
      light += through * more;
      through *= far;
    }
  }
  through = mix(vec3f(dot(through, vec3f(0.2126, 0.7152, 0.0722))), through, 0.25);
  return throughAir(behind, through, asSeen(fr.u_globe.z * light));
}

fn hash_2(p_in: vec3f) -> f32 {
  var p = p_in;
  p = fract(p * 0.1031);
  p += dot(p, p.zyx + 31.32);
  return fract(((p.x + p.y)) * p.z);
}

fn starsAt(s: vec3f, px: f32) -> vec3f {
  let a: vec3f = abs(s);
  var f: vec3f;
  var face: f32;
  if (a.x >= a.y && a.x >= a.z) {
    f = vec3f(s.y, s.z, a.x);
    face = select(1.0, 0.0, s.x > 0.0);
  } else if (a.y >= a.z) {
    f = vec3f(s.z, s.x, a.y);
    face = select(3.0, 2.0, s.y > 0.0);
  } else {
    f = vec3f(s.x, s.y, a.z);
    face = select(5.0, 4.0, s.z > 0.0);
  }
  let g: vec2f = ((atan(f.xy / f.z) * 1.2732395 * 0.5 + 0.5)) * 180.0;
  let cell: vec2f = floor(g);
  var at: vec2f;
  var m: f32;
  var t: f32;
  if (fr.u_starsMapped > 0.5) {
    let c: vec4f = fetch_u_starCells(vec2i(i32(face) * 180 + i32(cell.x), i32(cell.y)), 0);
    if (c.w == 0.0) {
      return vec3f(0.0);
    }
    at = cell + 0.2 + 0.6 * c.xy;
    m = -2.0 + c.z * 9.5;
    t = ((c.w * 255.0 - 1.0)) / 254.0;
  } else {
    let key: vec3f = vec3f(cell, face * 17.0 + 3.0);
    if (hash_2(key + 0.37) > 0.0916) {
      return vec3f(0.0);
    }
    at = cell + 0.2 + 0.6 * vec2f(hash_2(key + 1.7), hash_2(key + 2.9));
    m = max(-1.5, 7.5 + log(max(hash_2(key + 4.1), 1e-7)) / ((0.42 * 2.3025851)));
    t = hash_2(key + 5.3);
  }
  let r: f32 = length(g - at) * 0.0087266;
  let sigma: f32 = 0.6 * px;
  // (Their colours as faint as the eye sees them: white, a little blue or orange.)
  var hue: vec3f = mix(vec3f(0.8, 0.88, 1.0), mix(vec3f(1.0), vec3f(1.0, 0.88, 0.74), smoothstep(0.55, 1.0, t)), smoothstep(0.0, 0.45, t));
  hue /= dot(hue, vec3f(0.2126, 0.7152, 0.0722));
  return hue * fr.u_starLight * exp2(-0.4 * 3.3219281 * m) * exp(-r * r / ((2.0 * sigma * sigma))) / ((6.2831853 * sigma * sigma));
}

// The Milky Way: a band of the faint stars along a great circle among them, some 20.5 magnitudes a square arcsecond at its brightest, lanes of dust along it.
// The galaxies as smudges, each leaning as its disc does: its light falling off from its middle over its disc, its bulge's; an irregular one lumpy.
fn galaxiesAt(s: vec3f) -> vec3f {
  var sum: vec3f = vec3f(0.0);
  for (var i: i32 = 0; i < 8; i++) {
    if (i >= fr.u_galaxyCount) {
      break;
    }
    let g: vec4f = fr.u_galaxies[i];
    let along: f32 = dot(s, g.xyz);
    if (along < cos(min(3.0 * g.w, 1.5))) {
      continue;
    }
    let o: vec3f = s - g.xyz * along;
    let n: vec3f = fr.u_galaxyAxes[i].xyz;
    let c: vec3f = cross(g.xyz, n);
    let major: vec3f = select(normalize(cross(g.xyz, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(g.x) < 0.9))), normalize(c), length(c) > 1e-4);
    let minor: vec3f = cross(g.xyz, major);
    let q: f32 = max(abs(dot(n, g.xyz)), 0.1);
    let x: f32 = dot(o, major) / g.w;
    let y: f32 = dot(o, minor) / ((g.w * q));
    let r: f32 = sqrt(x * x + y * y);
    let lumps: f32 = mix(1.0, 0.55 + 0.9 * same3(vec3f(x * 4.0, y * 4.0, f32(i) * 7.0), 94), fr.u_galaxyLight[i].w);
    sum += fr.u_galaxyLight[i].xyz * ((exp(-r / 0.35) + fr.u_galaxyAxes[i].w * exp(-r * r / 0.0049))) * lumps;
  }
  return sum * fr.u_starLight;
}

fn milkyAt(s: vec3f) -> vec3f {
  // (The galaxy's own light along the way from where the system lies, its dust's lanes and clouds in it, by colour (galaxyStars.ts milkyFrom): as
  // bright from the Earth's place at its brightest as the band was; a fine grain of its star clouds over it.)
  if (fr.u_starsMapped > 0.5) {
    let g: vec3f = s * fr.u_galaxyTurn;
    let lon: f32 = atan2(g.y, g.x);
    let lat: f32 = asin(clamp(g.z, -1.0, 1.0));
    let t: vec2f = vec2f(clamp(((lon / 6.2831853 + 0.5)) * 128.0, 0.5, 128.5), 180.0 + clamp(((lat / 3.1415927 + 0.5)) * 64.0, 0.5, 63.5));
    let c: vec4f = lookHere_u_starCells(t / vec2f(1080.0, 244.0));
    if (c.w == 0.0) {
      return vec3f(0.0);
    }
    let grain: f32 = 0.85 + 0.3 * same3(g * 9.0, 92);
    return c.xyz / max(dot(c.xyz, vec3f(0.2126, 0.7152, 0.0722)), 1e-3) * exp2(-14.0 + c.w * 22.0) * fr.u_starLight * 300.0 * grain;
  }
  let lat: f32 = asin(clamp(dot(s, normalize(vec3f(0.32, 0.86, 0.4))), -1.0, 1.0));
  let band: f32 = exp(-lat * lat / 0.045) + 0.25 * exp(-lat * lat / 0.4);
  if (band < 0.01) {
    return vec3f(0.0);
  }
  let lanes: f32 = 1.0 - 0.6 * smoothstep(0.45, 0.75, same3(s * 7.0, 91)) * exp(-lat * lat / 0.01);
  let clumps: f32 = 0.55 + 0.45 * same3(s * 3.0, 92) + 0.25 * same3(s * 13.0, 93);
  return vec3f(1.0, 0.96, 0.9) * fr.u_starLight * 5.4e-9 / 1.8e-11 * band * lanes * clumps;
}

fn main_() {
  let d: vec3f = normalize(fr.u_way * vec3f(v_at, 1.0));
  let up: vec3f = vec3f(d.x, max(d.y, 0.0), d.z);
  // (As the planet has it: the stars and the moons stay where they are as the eye goes round it.)
  let way: vec3f = fr.u_frame * vec3f(d.x, d.y, -d.z);
  let px: f32 = max(length(fwidth(d)), 1e-5);
  // What shines beyond the air (docs/REAL_SKY_PLAN.md phase 4), its light per steradian as a share of the star's own at the planet: the stars and the Milky Way,
  // still among the bodies (the planet turns under them), behind the sun and the moons; the sun; the moons in front.
  var beyond: vec3f = vec3f(0.0);
  if (fr.u_stars > 0.0) {
    let s: vec3f = normalize(fr.u_starTurn * way);
    beyond = fr.u_stars * ((starsAt(s, px) + milkyAt(s) + galaxiesAt(s)));
  }
  // Its system's other planets (docs/real-sky-plan/08 phases 1 to 3), each where it is, as bright as its own world and its phase make it: a point as a star is
  // while its disc is under a pixel or two, a ball lit by its sun from where it is once bigger, its light laid over the face it shows and round its limb by
  // its air (planetAir.ts), its ground on it; hiding the stars behind it; one before its sun hiding it where they meet (planetOver). A way far from every
  // planet and its air costs a test each.
  var planetOver: f32 = 0.0;
  for (var i: i32 = 0; i < 17; i++) {
    if (i >= fr.u_planetCount) {
      break;
    }
    let p_: vec4f = fr.u_planets[i];
    let along_: f32 = dot(way, p_.xyz);
    let t_: vec3f = way - p_.xyz * along_;
    let off_: f32 = length(t_);
    let r_: f32 = p_.w;
    if (along_ <= 0.0 || off_ > r_ * fr.u_planetLight[i].w + 4.0 * px) {
      continue;
    }
    let light_: vec3f = fr.u_sun.xyz * fr.u_planetLight[i].xyz;
    // (Smaller than a pixel or two: as a star's point, all its light over the eye's spread; bigger, its disc, the same light on the whole.)
    let sigma_: f32 = 0.6 * px;
    let point_: vec3f = light_ * exp(-off_ * off_ / ((2.0 * sigma_ * sigma_))) / ((6.2831853 * sigma_ * sigma_));
    let shown_: f32 = smoothstep(0.75 * px, 2.0 * px, r_);
    // (A ball as wide as it looks, its sum exact however near: a moon filling the view as round as it is, docs/real-sky-plan/11 phase 1. Its radius's
    // sine over its middle's distance, its way's off the middle's sine against it.)
    let sr_: f32 = sin(r_);
    let q_: f32 = off_ / max(sr_, 1e-9);
    let disc_: f32 = ((1.0 - smoothstep(1.0 - 1.5 * px / max(r_, 1e-9), 1.0, q_))) * shown_;
    let n_: vec3f = normalize(way * ((along_ - sr_ * sqrt(max(0.0, 1.0 - q_ * q_)))) - p_.xyz);
    var face_: vec3f = vec3f(0.0);
    var limb_: vec3f = vec3f(0.0);
    if (shown_ > 0.0) {
      let a0_: vec4f = fetch_u_planetAirs(vec2i(0, i), 0);
      let a1_: vec4f = fetch_u_planetAirs(vec2i(1, i), 0);
      let a2_: vec4f = fetch_u_planetAirs(vec2i(2, i), 0);
      let a3_: vec4f = fetch_u_planetAirs(vec2i(3, i), 0);
      let a4_: vec4f = fetch_u_planetAirs(vec2i(4, i), 0);
      let a5_: vec4f = fetch_u_planetAirs(vec2i(5, i), 0);
      // (All its light over its disc and round it as its air lays it, by its phase: its whole, a share of each place's.)
      let whole_: vec3f = light_ / ((3.1415927 * r_ * r_ * max(a4_.xyz, vec3f(1e-12))));
      let s_: vec3f = fr.u_planetSun[i].xyz;
      let c_: f32 = dot(s_, way);
      if (disc_ > 0.0) {
        // (Its ground there once baked, else its mean: read as fine as a pixel covers of it.)
        var g_: vec3f = a3_.xyz;
        // (In the sun as much as its ground there is turned to it: its relief, close.)
        var lit_: f32 = 1.0;
        if (a4_.w >= 0.0 || a5_.w > 0.5) {
          let at_: vec3f = cubeAt(planetTurned(fr.u_planetTurn[i], n_));
          let lod_: f32 = log2(max(1.0, px * 128.0 / ((2.0 * r_ * sqrt(max(1.0 - q_ * q_, 0.01))))));
          if (a5_.w > 0.5) {
            let fine_: f32 = log2(max(1.0, px * 512.0 / ((2.0 * r_ * sqrt(max(1.0 - q_ * q_, 0.01))))));
            let f_: vec4f = look_u_planetNear(at_, fine_);
            g_ = f_.xyz;
            // (Its slopes as steep as they are (never steeper from space: TERRAIN_RULES section 9), from its heights a texel apart at the pixel's own
            // scale, as the sun lights them: Lambert's, over what level ground there would have.)
            if (i == fr.u_near && fr.u_nearClose.x > 0.0) {
              let m_: vec3f = normalize(planetTurned(fr.u_planetTurn[i], n_));
              let sm_: vec3f = planetTurned(fr.u_planetTurn[i], s_);
              let e1_: vec3f = normalize(cross(m_, select(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), abs(m_.y) < 0.9)));
              let e2_: vec3f = cross(m_, e1_);
              let step_: f32 = 1.5707963 / 512.0 * exp2(max(fine_, 0.0));
              let h1_: f32 = look_u_planetNear(cubeAt(normalize(m_ + step_ * e1_)), fine_).w;
              let h2_: f32 = look_u_planetNear(cubeAt(normalize(m_ + step_ * e2_)), fine_).w;
              let nr_: vec3f = normalize(m_ - fr.u_nearClose.x * ((((h1_ - f_.w)) * e1_ + ((h2_ - f_.w)) * e2_)) / step_);
              let level_: f32 = dot(m_, sm_);
              if (level_ > 0.0) {
                lit_ = clamp(max(0.0, dot(nr_, sm_)) / max(level_, 0.02), 0.0, 3.0);
              }
            }
          } else {
            g_ = look_u_planetGrounds(vec3f(at_.xy, a4_.w * 6.0 + at_.z), lod_).xyz;
          }
        }
        let mu_: f32 = clamp(-dot(n_, way), 0.0, 1.0);
        // (Its moons' shadows on it, close: how much of the sun each hides from there.)
        var shade_: f32 = 0.0;
        if (i == fr.u_near) {
          for (var k: i32 = 0; k < 6; k++) {
            if (f32(k) >= fr.u_nearClose.z) {
              break;
            }
            let v_: vec3f = fr.u_nearMoons[k].xyz - n_;
            let t: f32 = dot(v_, s_);
            if (t <= 0.0) {
              continue;
            }
            let far_: f32 = length(v_);
            shade_ = max(shade_, discCover(fr.u_nearClose.y, asin(min(0.9999, fr.u_nearMoons[k].w / far_)), atan2(length(v_ - s_ * t), t)));
          }
        }
        face_ = whole_ * planetFace(a0_, a1_, a2_, a3_.w, g_ * lit_, mu_, dot(n_, s_), c_) * ((1.0 - shade_));
        // (And the planet's own light on it, lit from where the eye nearly is: its dark side's glow, as the moons' planetshine; its light per light on it.)
        face_ += fr.u_sun.xyz * a5_.xyz * planetFace(a0_, a1_, a2_, a3_.w, g_, mu_, mu_, -1.0);
        // (Close: its moons' light on it, each from where it is (its night side lit as the Moon lights the Earth's); its air's own glow, through its layer.)
        if (i == fr.u_near) {
          for (var k: i32 = 0; k < 6; k++) {
            if (f32(k) >= fr.u_nearClose.z) {
              break;
            }
            let w_: vec3f = normalize(fr.u_nearMoons[k].xyz);
            face_ += fr.u_sun.xyz * fr.u_nearMoonLight[k] * planetFace(a0_, a1_, a2_, a3_.w, g_, mu_, dot(n_, w_), dot(w_, way));
          }
          face_ += fr.u_nearGlow * fr.u_nearGlowAt.y * 1.7724539 / max(mu_, 0.05);
        }
      }
      // (Its air round its limb: what a way grazing it meets, lit as it is there.)
      if (a0_.w > 0.0 && q_ > 1.0 - 2.0 * px / r_) {
        limb_ = whole_ * planetLimb(a0_, a1_, a2_, max(q_, 1.0), dot(t_ / max(off_, 1e-12), s_), c_);
      }
      // (Close, its air's glow along its limb: the band seen edge on from space.)
      if (i == fr.u_near && a0_.w > 0.0 && q_ > 1.0 - 2.0 * px / r_) {
        limb_ += nearGlowPast(max(1.0, off_ / sin(r_)));
      }
    }
    beyond = beyond * ((1.0 - disc_)) + point_ * ((1.0 - shown_)) + face_ * disc_ + limb_ * ((1.0 - disc_)) * shown_;
    if (fr.u_planetSun[i].w > 0.5) {
      planetOver = max(planetOver, disc_);
    }
  }
  // How much a moon's disc covers there: what is behind it (the stars, the sun) hidden; the moons' own light.
  var cover: f32 = 0.0;
  var moons: vec3f = vec3f(0.0);
  var moonsOld: vec4f = vec4f(0.0);
  // The giant it goes round: its clouds lit by the sun as a Lambert ball's, its bands by latitude, its storm, its rings' shadow and the planet's on it; its
  // rings round it in its equator's plane, lit or seen from their dark side, its shadow on them, hidden behind it; hiding what is beyond, the moons before it.
  if (fr.u_giant.w > 0.0) {
    let m: vec3f = fr.u_giant.xyz;
    let r: f32 = fr.u_giant.w;
    let along: f32 = dot(d, m);
    let q: f32 = length(((d - m * along)) / r);
    var hit: f32 = 1e9;
    let airy: bool = fr.u_giantAir.y > 0.0;
    let chap: f32 = sqrt(1.5707963 / max(fr.u_giantAir.x, 1e-6));
    var disc: f32 = 0.0;
    if (q < 1.05 && along > 0.0) {
      hit = along - r * sqrt(max(0.0, 1.0 - q * q));
      let n: vec3f = normalize(d * hit - m);
      let north: vec3f = fr.u_giantAxis;
      let lat: f32 = dot(n, north);
      let prime: vec3f = normalize(fr.u_giantMeridian - north * dot(fr.u_giantMeridian, north));
      let lon: f32 = atan2(dot(n, cross(north, prime)), dot(n, prime));
      var albedo: vec3f = fr.u_bands[0].yzw;
      for (var i: i32 = 1; i < 12; i++) {
        if (i >= fr.u_bandCount) {
          break;
        }
        albedo = mix(albedo, fr.u_bands[i].yzw, smoothstep(fr.u_bands[i].x + 0.01, fr.u_bands[i].x - 0.01, lat));
      }
      if (fr.u_spot.z > 0.0) {
        let t1_: f32 = lon - fr.u_spot.y + 3.1415927;
        let dl: f32 = (t1_ - 6.2831853 * floor(t1_ / 6.2831853)) - 3.1415927;
        let e: f32 = length(vec2f(dl / fr.u_spot.z, ((lat - fr.u_spot.x)) / fr.u_spot.w));
        albedo = mix(albedo, fr.u_spotAlbedo, 0.85 * ((1.0 - smoothstep(0.75, 1.0, e))));
      }
      let facing: f32 = dot(n, fr.u_sunway);
      var lit: f32 = max(0.0, facing);
      // (Its rings' shadow on it: the way to the sun through their plane.)
      let s: f32 = dot(fr.u_sunway, north);
      if (fr.u_rings.y > 0.0 && lit > 0.0 && abs(s) > 1e-4) {
        let t: f32 = -lat / s;
        if (t > 0.0) {
          lit *= 1.0 - ringAt(length(n + fr.u_sunway * t)).x;
        }
      }
      // (The planet's shadow on it where the planet is before the sun from there: a dark spot crossing it, soft as the sun is wide.)
      let p: vec3f = m + n * r;
      let tp: f32 = dot(fr.u_giantHome.xyz - p, fr.u_sunway);
      if (tp > 0.0) {
        lit *= smoothstep(fr.u_giantHome.w - fr.u_seen.x * tp, fr.u_giantHome.w + fr.u_seen.x * tp, length(p + fr.u_sunway * tp - fr.u_giantHome.xyz));
      }
      disc = 1.0 - smoothstep(1.0 - 1.5 * px / r, 1.0, q);
      // (Its clouds seen through its air, the sunlight down to them through it too; its air's own light over them: thicker towards its limb, its bands veiled
      // in its haze there; past its terminator its high haze still lit a while.)
      var through_: vec3f = vec3f(1.0);
      var air: vec3f = vec3f(0.0);
      var down: vec3f = vec3f(1.0);
      if (airy) {
        var lit_: f32;
        air = giantAirAt(n, 0.0, min(chap, 1.0 / max(dot(n, -d), 1e-3)), d, &through_);
        down = giantSunAt(n, 0.0, &lit_);
        if (tp > 0.0) {
          air *= smoothstep(fr.u_giantHome.w - fr.u_seen.x * tp, fr.u_giantHome.w + fr.u_seen.x * tp, length(p + fr.u_sunway * tp - fr.u_giantHome.xyz));
        }
      }
      moons = ((fr.u_sun.xyz * albedo / 3.1415927 * lit * down * through_ + air)) * disc;
      cover = disc;
      let old: f32 = smoothstep(-0.03, 0.06, facing);
      moonsOld = vec4f(albedo * mix(1.0, old, fr.u_globe.x), disc * mix(old * fr.u_moonShows, 1.0, fr.u_globe.x));
    }
    // (Its air round its limb, a scale height and more over its clouds: what a way grazing it meets, lit as it is there (lib/limbAir.ts's rim in three
    // dimensions): lit from behind, an arc bright on the sun's side; from the front, a faint blue edge; none where its air is in its shadow.)
    if (airy && along > 0.0 && q > 1.0 - 2.0 * px / r && q < 1.0 + 9.0 * fr.u_giantAir.x) {
      let qq: f32 = max(q, 1.0);
      let p: vec3f = normalize(d * along - m) * qq;
      let z: f32 = ((qq - 1.0)) / fr.u_giantAir.x;
      var th: vec3f;
      moons += giantAirAt(p, z, 2.0 * chap * exp(-z), d, &th) * ((1.0 - smoothstep(7.0, 9.0, z))) * ((1.0 - disc));
    }
    // (Its rings: where the way meets its equator's plane, before it or beside it, not behind it; never near the eye: seen edge on from its equator, a line.)
    let dn: f32 = dot(d, fr.u_giantAxis);
    if (fr.u_rings.y > 0.0 && abs(dn) > 1e-5) {
      let t: f32 = dot(m, fr.u_giantAxis) / dn;
      var t2_: vec2f;
      if (t > 0.2 && t < hit) {
        t2_ = ringAt(length(d * t - m) / r);
      } else {
        t2_ = vec2f(0.0);
      }
      let ring: vec2f = t2_;
      if (ring.x > 0.0) {
        let mu0: f32 = abs(dot(fr.u_sunway, fr.u_giantAxis));
        // (Lit from the side one sees, as dust is (Lommel and Seeliger's); from the other, a little of the light through them; the giant's shadow on them.)
        let side: f32 = select(0.15, 1.0, sign(dot(fr.u_sunway, fr.u_giantAxis)) == sign(-dn));
        let h: vec3f = d * t;
        let tg: f32 = dot(m - h, fr.u_sunway);
        let shade: f32 = select(1.0, smoothstep(r * 0.98, r * 1.02, length(h + fr.u_sunway * tg - m)), tg > 0.0);
        let own: vec3f = fr.u_sun.xyz * fr.u_ringAlbedo * ring.y / 3.1415927 * 2.0 * mu0 / max(mu0 + abs(dn), 1e-4) * side * shade;
        moons = mix(moons, own, ring.x);
        cover = 1.0 - ((1.0 - cover)) * ((1.0 - ring.x));
        moonsOld = vec4f(mix(moonsOld.xyz, fr.u_ringAlbedo * ring.y, ring.x), 1.0 - ((1.0 - moonsOld.w)) * ((1.0 - ring.x * mix(fr.u_moonShows, 1.0, fr.u_globe.x))));
      }
    }
  }
  // The moons, each lit by the sun from where it is.
  for (var i: i32 = 0; i < 4; i++) {
    if (i >= fr.u_moonCount) {
      break;
    }
    let m: vec3f = fr.u_moons[i].xyz;
    let r: f32 = fr.u_moons[i].w;
    let along: f32 = dot(d, m);
    let off: vec3f = ((d - m * along)) / r;
    let q: f32 = length(off);
    if (q > 1.05 || along < 0.0) {
      continue;
    }
    // (A ball, seen from as near as one likes.)
    let n: vec3f = normalize(((d * ((along - r * sqrt(max(0.0, 1.0 - q * q)))) - m)) / r);
    let facing: f32 = dot(n, fr.u_sunway);
    var disc: f32 = 1.0 - smoothstep(1.0 - 1.5 * px / r, 1.0, q);
    var ground: vec3f = fr.u_tints[i].xyz;
    if (fr.u_globe.x > 0.0) {
      // Its plains and its craters, the same side of it always to the planet.
      let face: vec3f = carried(fr.u_frame * vec3f(n.x, n.y, -n.z), normalize(fr.u_frame * vec3f(m.x, m.y, -m.z)), vec3f(0.0, 1.0, 0.0)) + f32(i) * 9.0;
      let fine: f32 = px / r;
      let plains: f32 = smoothstep(0.42, 0.6, 0.65 * same3(face * 2.3, 61) + 0.35 * same3(face * 5.7, 62));
      var bumps: f32 = 0.0;
      var k: f32 = 6.0;
      for (var j: i32 = 0; j < 5; j++) {
        bumps += ((abs(2.0 * same3(face * k, 63 + j) - 1.0) - 0.5)) * ((1.0 - smoothstep(0.2, 0.7, fine * k)));
        k *= 2.4;
      }
      ground *= mix(1.0, mix(0.72, 1.0, plains) * ((1.0 + 0.16 * bumps)), fr.u_globe.x);
    }
    // Its light: the sun's on its dust (Lommel and Seeliger's: a moon's face as bright to its rim as it is full), as much of the sun as reaches it; in its world's
    // shadow, the red of all its sunsets at once, dim (none without air).
    var lit: f32 = max(0.0, facing) * 2.0 / ((max(0.0, facing) + max(0.05, -dot(n, d))));
    // (Its light on the whole as the Moon's is by its phase (heavens.ts moonPhase over dustPhase): its rough dust's shadows darken it away from full, a
    // quarter to 0.09 of its full where Lommel and Seeliger's alone had 0.38. Its phase angle: between the sun from it and the eye from it.)
    let phase_: f32 = clamp(acos(clamp(-dot(fr.u_sunway, m), -1.0, 1.0)), 1e-3, 3.1405927);
    let deg_: f32 = phase_ * 57.29578;
    let dust_: f32 = 1.0 - sin(0.5 * phase_) * tan(0.5 * phase_) * log(1.0 / tan(0.25 * phase_));
    lit *= pow(10.0, -0.4 * ((fr.u_laws[i].xy.x * deg_ + fr.u_laws[i].xy.y * deg_ * deg_ * deg_ * deg_))) / max(dust_, 1e-4);
    // (And the planet's light on all the face the eye sees (planetshine: earthshine on our Moon), its dark side's glow: lit from where the eye nearly is,
    // its face as bright to its rim, at its brightest by its phase law.)
    let own: vec3f = ground * fr.u_tints[i].w / 3.1415927 * ((fr.u_sun.xyz * ((lit * fr.u_moonLit[i] + fr.u_umbra * ((1.0 - fr.u_moonLit[i])) * smoothstep(-0.2, 0.3, facing + 0.3) * 1e-3)) + fr.u_shine[i]));
    moons = mix(moons, own, disc);
    cover = 1.0 - ((1.0 - cover)) * ((1.0 - disc));
    // (Without the sky's light as it is (an old card): as it was drawn, its dark side the sky's by day.)
    let old: f32 = smoothstep(-0.03, 0.06, facing) * fr.u_moonLit[i];
    let there: f32 = disc * mix(old * fr.u_moonShows, 1.0, fr.u_globe.x);
    moonsOld = vec4f(mix(moonsOld.xyz, ground * mix(1.0, old, fr.u_globe.x), there), 1.0 - ((1.0 - moonsOld.w)) * ((1.0 - there)));
  }
  beyond *= 1.0 - cover;
  // The sun: its disc darker to its rim (limb darkening: Hestroffer and Magnan's), as bright as all its light over it; raised and flattened near the horizon by the
  // air's refraction (Bennett's, as much as the air bends light: u_refract), hidden by a moon before it.
  if (fr.u_sun.w > 0.0) {
    let e: f32 = degrees(asin(clamp(d.y, -1.0, 1.0)));
    let lifted: f32 = fr.u_refract * 0.0166667 / tan(radians(max(e, -1.0) + 7.31 / ((max(e, -1.0) + 4.4))));
    let t: vec3f = normalize(vec3f(d.x, 0.0, d.z) * cos(radians(e - lifted)) / max(1e-6, length(d.xz)) + vec3f(0.0, sin(radians(e - lifted)), 0.0));
    let off: f32 = acos(clamp(dot(t, fr.u_sunway), -1.0, 1.0));
    let rs: f32 = fr.u_seen.x;
    // (Its other suns, each as bright as all its light over its disc, a point one over a pixel: one before the sun hides it where they meet, one behind it
    // is hidden.)
    let sunDisc: f32 = 1.0 - smoothstep(rs - px, rs + px, off);
    var before: f32 = 0.0;
    for (var i: i32 = 0; i < 2; i++) {
      if (i >= fr.u_sunCount) {
        break;
      }
      let rs2: f32 = max(fr.u_suns[i].w, 0.7 * px);
      let off2: f32 = acos(clamp(dot(t, fr.u_suns[i].xyz), -1.0, 1.0));
      if (off2 < rs2 + 2.0 * px) {
        let mu2: f32 = sqrt(max(0.0, 1.0 - min(1.0, off2 / rs2) * ((off2 / rs2))));
        let dim2: vec3f = pow(vec3f(max(mu2, 1e-3)), vec3f(0.397, 0.503, 0.652)) * ((vec3f(0.397, 0.503, 0.652) + 2.0)) * 0.5;
        let disc2: f32 = 1.0 - smoothstep(rs2 - px, rs2 + px, off2);
        beyond += fr.u_sun.xyz * fr.u_sunsLight[i].xyz * dim2 * disc2 * select(1.0, 1.0 - sunDisc, fr.u_sunsLight[i].w > 0.5) * ((1.0 - cover)) / ((3.1415927 * rs2 * rs2));
        if (fr.u_sunsLight[i].w < 0.5) {
          before = max(before, disc2);
        }
      }
    }
    if (off < rs + 2.0 * px) {
      let mu: f32 = sqrt(max(0.0, 1.0 - min(1.0, off / rs) * ((off / rs))));
      let dim: vec3f = pow(vec3f(max(mu, 1e-3)), vec3f(0.397, 0.503, 0.652)) * ((vec3f(0.397, 0.503, 0.652) + 2.0)) * 0.5;
      beyond += fr.u_sun.xyz * fr.u_sun.w * dim * sunDisc * ((1.0 - cover)) * ((1.0 - before)) * ((1.0 - planetOver)) / ((3.1415927 * rs * rs));
    }
  }
  // (And the aurora, in front of them all, over the air: seen through it as they are, before the eye's curve; from above its floor, laid over all below.)
  var t3_: vec3f;
  if (fr.u_auroraOn.x > 0.0) {
    t3_ = look_u_aurora(v_at * 0.5 + 0.5, 0.0).xyz * fr.u_auroraOn.x;
  } else {
    t3_ = vec3f(0.0);
  }
  let aurora: vec3f = t3_;
  beyond += moons + aurora * ((1.0 - fr.u_auroraOn.y));
  let glare: vec3f = glareAt(d);
  // Seen through all of the air that way (as much as the sun's light comes down that way: the same air), with the sky's own light, as the eye takes them.
  var c: vec3f;
  // (Far out, where the planet is a disc among the others, nothing of its air round the eye: its own air is on its disc, space.ts HOME_DISC.)
  var t4_: vec3f;
  if (fr.u_globe.y < 199.0) {
    t4_ = sunThrough(max(0.0, fr.u_globe.y), d.y);
  } else {
    t4_ = vec3f(1.0);
  }
  let through: vec3f = t4_;
  // (Through the weather's fog and dust that way, up to where they thin out, their light with them: glsl.ts airAt, as the land.)
  let mist_: vec2f = mistAlong(1.0, 0.0) * vec2f(fr.u_mist.y, fr.u_mist.w) / max(d.y, 0.004);
  let veiled_: f32 = exp(-mist_.x - mist_.y);
  let mistLight_: vec3f = ((fr.u_mistFog * mist_.x + fr.u_mistDust * mist_.y)) / max(mist_.x + mist_.y, 1e-7) * ((1.0 - veiled_));
  if (fr.u_skyHdr.x > 0.5) {
    c = asSeen(((fr.u_skyHdr.y * look_u_skyView(skyAt(normalize(up)), 0.0).xyz + fr.u_globe.z * through * beyond)) * veiled_ + mistLight_);
  } else {
    // (An old card: the sky as the eye sees it already, the bodies as they were drawn over it.)
    var body: vec4f = vec4f(asSeen(fr.u_globe.z * ((beyond - moons))), 0.0);
    body = vec4f(mix(body.xyz, moonsOld.xyz, moonsOld.w), moonsOld.w);
    c = throughAir(body.xyz, mix(vec3f(dot(through, vec3f(0.2126, 0.7152, 0.0722))), through, 0.25), skyAlong(normalize(up)));
    c = mix(c, asSeen(mistLight_ / max(1.0 - veiled_, 1e-4)), 1.0 - veiled_);
  }
  // (No clouds in Play in 3D for now: the 2D game's, drawn into two pictures ahead and behind, taken out, the owner's request, 2026-12-11.)
  // (Its ball from space, till it is drawn as its system's other planets are, far out: space.ts HOME_DISC.)
  if (fr.u_globe.x > 0.0 && fr.u_globe.y < 199.0) {
    c = mix(c, globeOver(asSeen(fr.u_globe.z * beyond), normalize(way), px), fr.u_globe.x);
  }
  if (fr.u_auroraOn.y > 0.5) {
    c = 1.0 - ((1.0 - min(c, vec3f(1.0)))) * ((1.0 - asSeen(fr.u_globe.z * aurora)));
  }
  // The sun's glare in the eye, over all.
  c = 1.0 - ((1.0 - min(c, vec3f(1.0)))) * ((1.0 - asSeen(glare)));
  o = vec4f(dithered(c), 1.0);
}

struct In {
  @builtin(position) at: vec4f,
  @location(0) v_at: vec2f,
}

struct Out {
  @location(0) o: vec4f,
}

@fragment
fn fs(in: In) -> Out {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  main_();
  return Out(o);
}
