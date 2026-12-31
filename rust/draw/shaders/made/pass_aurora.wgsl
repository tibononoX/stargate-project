// Made from the game's shaders by tools/today/modules.mjs, then gone through by its curtains' crossings (the owner's northern lights, 2026-12-25).
//! uses: made/blocks, made/crowns, made/sky

// The northern lights: three curtains round a ring, one behind another. The way of the look is gone along in long steps, and only where it goes through a curtain is that
// one's light worked out, once, at the place it does, times how much of the way is within it (a bell's sum, exact). In steps as wide as a curtain, each with its light, it took
// from a quarter more to twice the time and their feet were shelves, a step each.

var<private> v_at: vec2f;

// Half how thick a curtain is, km.
const WIDE_: f32 = 9.0;

// A place on the way of the look: along the ring, km; towards the pole from its edge, km; how high, km; how much of the ring there is there (brighter on its night side, little
// at noon, where it is cut: the discrete arcs are the night's).
struct Under_ { along: f32, rho: f32, h: f32, side: f32 }
fn under_(d: vec3f, u: f32, east: vec3f) -> Under_ {
  let p: vec3f = fr.u_aurora_eye + d * u;
  let r: f32 = length(p);
  let ov: vec2f = ovalAt(p / r, east);
  let side: f32 = (0.15 + 0.85 * (0.5 + 0.5 * cos(ov.y))) * (1.0 - smoothstep(2.6, 3.1, abs(ov.y)));
  return Under_(ov.y * fr.u_aurora_oval.w * cos(fr.u_aurora_oval.x), (ov.x - fr.u_aurora_oval.x) * fr.u_aurora_oval.w, r - fr.u_aurora_oval.w, side);
}
// How far from the middle of a curtain, km, across the ring: by its widest folds alone where it is far, which has the sign of it.
fn off_(kf: f32, n: Under_) -> f32 {
  let t: f32 = fr.u_aurora_time.x;
  let act: f32 = fr.u_aurora_state.x;
  let r0: f32 = select(select(360.0, 150.0, kf == 1.0), 0.0, kf == 0.0) + 40.0 * sin(t * 0.0025 + kf * 2.0);
  let sweep: f32 = (300.0 + 250.0 * act) * sin(n.along / 1100.0 + t * 0.003 + kf * 2.4 + fr.u_aurora_state.w);
  let far: f32 = n.rho - r0 - sweep;
  if (abs(far) > 560.0) {
    return far;
  }
  return n.rho - r0 - path(n.along, kf, act, t, fr.u_aurora_time.y, fr.u_aurora_state.y);
}
// What a curtain gives there, a km; `rayed`: with its rays, blurred over so many km of the ring, else the glow round it.
fn gives_(kf: f32, n: Under_, rayed: bool, blur: f32) -> vec3f {
  let t: f32 = fr.u_aurora_time.x;
  let f: f32 = fr.u_aurora_time.y;
  let act: f32 = fr.u_aurora_state.x;
  let dance: f32 = fr.u_aurora_state.y;
  let k_: f32 = fr.u_aurora_heights.w;
  let top: f32 = fr.u_aurora_heights.z;
  let along: f32 = n.along;
  // (Its green per km along a curtain at its brightest: kilorayleighs over its green's thickness, its rays' mean.)
  let greenThick: f32 = (45.0 + 65.0 * act) * k_;
  let redThick: f32 = (65.0 + 110.0 + 170.0 * act) * k_;
  var above: f32 = n.h - 100.0 * k_;
  if (rayed) {
    above -= (9.0 * sin(along / 70.0 + f * 0.02 + kf * 3.0) + 7.0 * turb(along / 30.0 + f * 0.06 + kf * 5.0)) * k_;
  }
  let feet: f32 = smoothstep(-4.0 * k_, 2.5 * k_, above);
  let ceiling: f32 = 1.0 - smoothstep(top - 80.0 * k_, top + 60.0 * k_, n.h);
  if (feet * ceiling <= 0.0) {
    return vec3f(0.0);
  }
  // (Each part per km of its own column: the green's over its thickness, the red's, the pink border's; how much of each the lines say: u_aurora_main, u_aurora_top, u_aurora_low.)
  let green: f32 = exp(-max(0.0, above) / greenThick) / greenThick;
  let red: f32 = smoothstep(130.0 * k_, 240.0 * k_, n.h) * exp(-max(0.0, n.h - 250.0 * k_) / ((110.0 + 170.0 * act) * k_)) * (0.25 + 0.75 * act) / (0.625 * redThick);
  let fringe: f32 = exp(-max(0.0, above) / (7.0 * k_)) * smoothstep(0.3, 0.8, act) / (7.0 * k_);
  let emit: vec3f = (fr.u_aurora_main * green + fr.u_aurora_top * red + fr.u_aurora_low * fringe) * (feet * ceiling * n.side / (1.0 + 0.6 * kf));
  var stretch: f32 = 0.3 + 1.0 * vnoise(along / 380.0 - f * 0.012 + kf * 11.0);
  if (!rayed) {
    return emit * stretch;
  }
  let rayRun: f32 = f * (0.4 + 0.6 * act);
  let ray: f32 = along + above * (0.05 + 0.04 * dance) * turb(along / 400.0 + f * 0.015 + kf * 23.0);
  var rays: f32 = 0.3 + 0.7 * smoothstep(0.2, 0.9, mix(vnoise(ray / 9.0 + rayRun * 0.3 + kf * 13.0), 0.5, smoothstep(5.0, 16.0, blur)) * 0.65 + mix(vnoise(ray / 3.2 - rayRun * 0.7 + kf * 7.0), 0.5, smoothstep(1.8, 5.6, blur)) * 0.35);
  // (Cubed by hand: by the card's own rounding the noise falls a hair under nought here and there, where a power is no number at all: the curtain had holes in stripes, a ladder's.)
  let bright: f32 = vnoise(ray / 34.0 - rayRun * 0.06 + kf * 5.0);
  rays *= 1.0 + 1.4 * bright * bright * bright;
  let cell: f32 = along / 160.0 + kf * 31.0;
  let id0: f32 = floor(cell);
  let blend: f32 = smoothstep(0.25, 0.75, fract(cell));
  let on0: f32 = smoothstep(-0.7, 0.7, sin(6.2832 * t / (5.0 + 10.0 * hash(id0 * 1.7)) + 6.2832 * hash(id0 * 3.1)));
  let on1: f32 = smoothstep(-0.7, 0.7, sin(6.2832 * t / (5.0 + 10.0 * hash((id0 + 1.0) * 1.7)) + 6.2832 * hash((id0 + 1.0) * 3.1)));
  stretch *= mix(1.0, 0.3 + 0.9 * mix(on0, on1, blend), smoothstep(0.35, 0.7, act) * (1.0 - dance) * 0.55);
  return emit * (stretch * rays);
}
// A bell's sum from its middle on (the error function: Winitzki's, within 0.0004).
fn bell_(x: f32) -> f32 {
  let s: f32 = x * x;
  return sign(x) * sqrt(1.0 - exp(-s * (1.2732395 + 0.147 * s) / (1.0 + 0.147 * s)));
}
// The light of a curtain between two places of the way so near that it is taken as straight between them, `a` and `b` off its middle there: its bell's sum, with what it gives
// at the middle of that sum, so that where the steps end is not seen; its rays blurred by as much of the ring as the way goes along within it.
fn through_(kf: f32, d: vec3f, from_: f32, to: f32, a: f32, b: f32, east: vec3f, ringward: f32) -> vec3f {
  let long_: f32 = to - from_;
  let n: Under_ = under_(d, 0.5 * (from_ + to), east);
  // (Across it, not across the ring: it lies aslant there.)
  let slope: f32 = (off_(kf, Under_(n.along + 2.0, n.rho, n.h, n.side)) - off_(kf, n)) * 0.5;
  let wide: f32 = WIDE_ * sqrt(1.0 + slope * slope);
  let x: vec2f = vec2f(a, b) / wide;
  let runs: f32 = x.y - x.x;
  if (abs(runs) < 0.05) {
    let m: f32 = 0.5 * (x.x + x.y);
    return gives_(kf, n, true, ringward) * (exp(-m * m) * long_);
  }
  let sum: f32 = 0.8862269 * (bell_(x.y) - bell_(x.x)) / runs;
  if (sum < 1e-4) {
    return vec3f(0.0);
  }
  let at: f32 = clamp((0.5 * (exp(-x.x * x.x) - exp(-x.y * x.y)) / (runs * sum) - x.x) / runs, 0.0, 1.0);
  return gives_(kf, under_(d, from_ + at * long_, east), true, ringward * min(1.0, 1.5 / abs(runs))) * (sum * long_);
}

fn main_() {
  let seen: vec3f = normalize(fr.u_way * vec3f(v_at, 1.0));
  let d: vec3f = normalize(fr.u_frame * vec3f(seen.x, seen.y, -seen.z));
  let R: f32 = fr.u_aurora_oval.w;
  let act: f32 = fr.u_aurora_state.x;
  let k_: f32 = fr.u_aurora_heights.w;
  let top: f32 = fr.u_aurora_heights.z;
  // The layer between its floor and over its tops, less what lies past the ground.
  let outer: vec2f = ball(fr.u_aurora_eye, d, R + top + 80.0 * k_);
  if (outer.x > outer.y || outer.y <= 0.0) {
    discard;
  }
  let inner: vec2f = ball(fr.u_aurora_eye, d, R + fr.u_aurora_heights.x);
  let ground: vec2f = ball(fr.u_aurora_eye, d, R);
  var s1: vec2f = vec2f(max(outer.x, 0.0), outer.y);
  var s2: vec2f = vec2f(1.0, -1.0);
  if (inner.x <= inner.y && inner.y > s1.x) {
    if (inner.x > s1.x) {
      s2 = select(vec2f(inner.y, s1.y), vec2f(1.0, -1.0), ground.x <= ground.y && ground.x > 0.0);
      s1 = vec2f(s1.x, inner.x);
    } else {
      // (The eye under its floor: from where the way leaves it; nothing if it meets the ground first.)
      s1 = select(vec2f(inner.y, s1.y), vec2f(1.0, -1.0), ground.x <= ground.y && ground.y > 0.0 && ground.x < inner.y && ground.x > 0.0);
    }
  }
  // Where along them it comes near its ovals at all (a coarse look: so few of the ways that cross the layer pass by them).
  let east: vec3f = cross(fr.u_aurora_pole, fr.u_aurora_night);
  let reach: f32 = (700.0 + 300.0 * act) / R;
  var from_: f32 = 1e9;
  var to: f32 = -1e9;
  for (var j: i32 = 0; j < 2; j++) {
    let s: vec2f = select(s2, s1, j == 0);
    if (s.x >= s.y) {
      continue;
    }
    for (var i: i32 = 0; i <= 16; i++) {
      let t: f32 = mix(s.x, s.y, f32(i) / 16.0);
      let lat: f32 = ovalAt(normalize(fr.u_aurora_eye + d * t), east).x;
      if (lat > fr.u_aurora_oval.x - reach && lat < fr.u_aurora_oval.y + reach) {
        let half_: f32 = (s.y - s.x) / 16.0;
        from_ = min(from_, max(s.x, t - half_));
        to = max(to, min(s.y, t + half_));
      }
    }
  }
  if (to <= from_) {
    discard;
  }
  let span: f32 = min(to - from_, 5000.0);
  let steps: i32 = min(clamp(i32(span / 30.0) + 8, 8, 56), fr.u_aurora_steps);
  let whole: f32 = span / f32(steps);
  var light: vec3f = vec3f(0.0);
  var n0: Under_ = under_(d, from_, east);
  var was: vec3f = vec3f(off_(0.0, n0), off_(1.0, n0), off_(2.0, n0));
  for (var i: i32 = 1; i <= steps; i++) {
    let u1: f32 = from_ + f32(i) * whole;
    let u0: f32 = u1 - whole;
    let n1: Under_ = under_(d, u1, east);
    let now: vec3f = vec3f(off_(0.0, n1), off_(1.0, n1), off_(2.0, n1));
    if (n0.side + n1.side > 0.0) {
      for (var k: i32 = 0; k < 3; k++) {
        let kf: f32 = f32(k);
        let a: f32 = was[k];
        let b: f32 = now[k];
        // (The glow round it, wide and faint: by the step's middle.)
        let mid: f32 = (a + b) / 264.0;
        let glow: f32 = 0.006 * exp(-mid * mid);
        if (glow > 0.0003) {
          light += gives_(kf, Under_(0.5 * (n0.along + n1.along), 0.0, 0.5 * (n0.h + n1.h), 0.5 * (n0.side + n1.side)), false, 0.0) * (glow * whole);
        }
        if (a * b > 0.0 && min(abs(a), abs(b)) > 0.9 * whole + 60.0) {
          continue;
        }
        // (It may be gone through here: by thirds, its folds in it.)
        var from3: f32 = u0;
        var a3: f32 = a;
        for (var j: i32 = 1; j <= 3; j++) {
          var to3: f32 = u1;
          var b3: f32 = b;
          if (j < 3) {
            to3 = u0 + whole * f32(j) / 3.0;
            b3 = off_(kf, under_(d, to3, east));
          }
          if (a3 * b3 <= 0.0 || min(abs(a3), abs(b3)) < 7.0 * WIDE_) {
            light += through_(kf, d, from3, to3, a3, b3, east, abs(n1.along - n0.along) / 3.0);
          }
          from3 = to3;
          a3 = b3;
        }
      }
    }
    n0 = n1;
    was = now;
  }
  // (Its green along a curtain's field at its brightest is u_aurora_state.z kilorayleighs: its rays' mean, 0.65, and its stretches', 0.8, taken out.)
  light *= fr.u_aurora_state.z / (0.65 * 0.8);
  if (max(light.x, max(light.y, light.z)) <= 0.0) {
    discard;
  }
  o = vec4f(light, 1.0);
}

var<private> o: vec4f;

fn vnoise(x: f32) -> f32 {
  let i: f32 = floor(x);
  let f: f32 = fract(x);
  let u: f32 = f * f * (3.0 - 2.0 * f);
  return mix(hash(i + fr.u_aurora_state.w), hash(i + 1.0 + fr.u_aurora_state.w), u);
}
