//! uses: suns_told, kinds

// What stands round a dead star, from close (docs/rust-plan/19-the-suns/06-from-close.md, step 5d): a pulsar's two beams in the gas it stirs, its jets and the ring about its
// waist; a magnetar's field, and the flash that goes out along it. All in the star's own radii, from its middle; its light by itself, 1 about white.

// Where a look passes the star: `from_` its nearest point to it, `t` the way on from there; `eye` how far behind that the eye is; `hit` where it meets the ball, if it does.
struct DeadLook_ { from_: vec3f, t: vec3f, eye: f32, hit: f32, px: f32 }

// What is along a straight way out of it both ways, `b`: how far out the look passes it (the other way below nought), how far beside it, on which side, how squarely, how far on.
struct DeadBy_ { u: f32, off: f32, side: f32, square: f32, far: f32 }
fn deadBy_(l: DeadLook_, b: vec3f) -> DeadBy_ {
  let c = dot(l.t, b);
  let s = max(dot(l.from_, b) / max(1.0 - c * c, 1e-3) * c, -l.eye);
  let u = dot(l.from_, b) + s * c;
  let to = l.from_ + l.t * s - b * u;
  let across = cross(l.t, b);
  let square = max(length(across), 1e-3);
  return DeadBy_(u, length(to), dot(to, across) / square, square, select(-1.0, s + l.eye, s < l.hit));
}
// A way turned about another, by so much.
fn deadTurned_(v: vec3f, about: vec3f, by: f32) -> vec3f {
  let on = about * dot(v, about);
  return on + (v - on) * cos(by) + cross(about, v) * sin(by);
}
// Where its matter is that far out: straight from the pole at first; farther out it has been longer on its way, and trails the pole it left as water does a hose that is swung
// (`trails`, radians an octave). About a pole that hardly moves it winds, a little (`winds`, a share of how far out).
struct DeadStream_ { b: vec3f, about: vec3f, opens: f32, long: f32, quick: f32, trails: f32, winds: f32, own: u32 }
fn deadWay_(m: DeadStream_, out_: f32, runs: f32) -> vec3f {
  let a = log2(1.0 + out_ / 300.0);
  if (m.winds <= 0.0) { return deadTurned_(m.b, m.about, m.trails * a); }
  let p = normalize(cross(m.b, vec3f(0.31, 0.87, 0.38)));
  let turn = 2.6 * a - 0.5 * runs;
  return normalize(m.b + (p * cos(turn) + cross(m.b, p) * sin(turn)) * (m.winds * min(a, 1.0)));
}
// Matter thrown out both ways along it, nearly as fast as light: a white-hot core; strands wound about it; streaks, the finer the faster; shock after shock that runs out through
// it, sharp before, its rim swept back, a tail behind; at its end it spreads, breaks up and is gone. `burst`: a magnetar's flash, how far out it is, in octaves, and how strong.
fn deadStream_(l: DeadLook_, m: DeadStream_, cool: vec3f, runs: f32, burst: vec2f) -> vec3f {
  var at = deadBy_(l, m.b);
  // (Where it bends to is where it is met: gone to in turn. Looked at along itself it is straight.)
  let bends = smoothstep(0.05, 0.4, at.square);
  for (var i = 0; i < 3; i++) { at = deadBy_(l, normalize(mix(m.b, deadWay_(m, abs(at.u), runs), bends))); }
  let out_ = abs(at.u);
  if (at.far < 0.0 || out_ >= m.long || out_ < 0.8) { return vec3f(0.0); }
  let end = out_ / m.long;
  let own = 0.3 + m.opens * out_ * (1.0 + 1.3 * end * end);
  let px = l.px * at.far;
  // (Never thinner than a pixel, and then as much dimmer.)
  let wide = max(own, 0.8 * px);
  if (at.off > 4.5 * wide) { return vec3f(0.0); }
  let side = m.own + select(0u, 57u, at.u > 0.0);
  let seed = f32(side) * 1.37;
  let fine = px / wide;
  let a = log2(out_ + 2.0);
  // (It breaks up toward its end, and sways.)
  let worn = smoothstep(0.35, 1.0, end);
  let sways = 0.9 * worn * (sunSoft_(vec3f(2.2 * a - 1.4 * m.quick * runs, 0.5, seed)) - 0.5);
  let y = at.side / wide + sways;
  let x2 = max(at.off * at.off / (wide * wide) + (2.0 * at.side / wide + sways) * sways, 0.0);
  let x = sqrt(x2);
  // Its shocks, one a part of an octave: each its own strength, few of them great.
  let step_ = 0.62;
  var shock = 0.0;
  var rear = 0.0;
  let goes = (a + 5.5 * m.opens * x2 - m.quick * runs) / step_ + seed;
  let k = u32(i32(floor(goes)) + 100000);
  let f = fract(goes);
  let much = sunNumber_(k, side);
  let great = 0.12 + 1.5 * much * much * much;
  let front = 0.62 + 0.3 * sunNumber_(k, side + 1u);
  let behind = (front - f) / (0.18 + 0.3 * sunNumber_(k, side + 2u));
  if (behind > -0.4) {
    // (Sharp on its way, softer toward its rim, or it was a line drawn round it.)
    let sharp = smoothstep(-0.1 - 1.2 * fine - 0.9 * min(x2, 0.2), 0.04, behind);
    // (Its front is a cap, bright all over; what is behind is its hollow shell and the core.)
    rear = great * sharp * exp(-1.6 * max(behind, 0.0));
    shock = great * sharp * exp(-9.0 * max(behind, 0.0));
  }
  // Strands wound about it, before and behind.
  let thin = max(0.1, 0.8 * fine);
  var strands = 0.0;
  for (var i = 0; i < 3; i++) {
    let turn = 3.1 * a - 1.1 * m.quick * runs + 2.0944 * f32(i) + 1.1 * sunNumber_(u32(i), side);
    let reach = 0.34 + 0.3 * sunNumber_(u32(i), side + 5u);
    let d = (y - reach * cos(turn)) / thin;
    strands += exp(-d * d) * (0.62 + 0.38 * sin(turn)) * (0.35 + 1.3 * sunSoft_(vec3f(2.7 * a - 1.7 * m.quick * runs, f32(i) * 3.7, seed)));
  }
  strands *= 0.1 / thin;
  let lines = 1.0 - smoothstep(0.08, 0.3, fine);
  var streaks = 0.45;
  if (lines > 0.0) {
    let n = 0.6 * sunSoft_(vec3f(3.1 * a - 2.6 * m.quick * runs, 7.0 * y, seed)) + 0.4 * sunSoft_(vec3f(4.7 * a - 3.9 * m.quick * runs, 17.0 * y, seed + 7.0));
    streaks = mix(streaks, 2.4 * smoothstep(0.42, 0.85, n), lines);
  }
  let gas = exp(-1.7 * x2);
  let core = exp(-x2 / max(0.012, fine * fine));
  let lumps = mix(1.0, 0.3 + 1.4 * smoothstep(0.15, 0.9, sunSoft_(vec3f(2.1 * a - 1.5 * m.quick * runs, 2.3 * y, seed + 3.0))), worn);
  var hot = core * (1.0 + 3.4 * rear) + shock * exp(-7.0 * x2) * 3.4;
  var body = gas * (0.2 + 0.55 * streaks) + 0.75 * strands * gas + rear * (0.3 + 0.9 * streaks) * exp(-2.2 * x2) + 0.07 * exp(-1.1 * x);
  if (burst.y > 0.0) {
    let since = (burst.x - a - 2.0 * m.opens * x2) / 0.9;
    let its = burst.y * smoothstep(-0.12, 0.05, since) * exp(-max(since, 0.0));
    hot += 4.0 * its * (core + 0.5 * exp(-4.0 * x2));
    body += 2.5 * its * gas;
  }
  // (Bluer than white at its heart, its own color round it, violet as it cools.)
  let color = mix(cool, vec3f(0.62, 0.42, 1.0), 0.65 * worn);
  let left = pow(max(1.0 - end * (1.0 + 0.1 * x2 + 0.3 * worn * max(1.0 - streaks, 0.0)), 0.0), 1.6) * (0.95 + 1.0 / (1.0 + 0.02 * out_)) * smoothstep(4.5, 2.5, x) * min(1.0 / at.square, 2.2) * own / wide * smoothstep(0.85, 1.05, out_) * lumps;
  let all = (color * body + mix(vec3f(1.15, 1.02, 1.0), cool, 0.25) * hot * (1.0 - 0.7 * worn)) * left;
  // (Never more than an eye can bear, where it is met from close.)
  return all / (1.0 + max(all.x, max(all.y, all.z)) / 48.0);
}
// A ring of lit gas about its waist, `r` out and `wide` thick: where the look passes nearest to it, on its near side and its far one, each found by going to it in turn. It is no
// even hoop but a front the wind breaks on: knots that flare and fade where they stand, on a thread that wavers, in a faint mist. `own` its number.
fn deadRing_(l: DeadLook_, north: vec3f, r: f32, wide: f32, runs: f32, own: f32) -> f32 {
  let beside = dot(l.from_, l.from_);
  if (beside > (r + 4.0 * wide) * (r + 4.0 * wide)) { return 0.0; }
  let half_ = sqrt(max(r * r - beside, 0.0));
  let third = normalize(cross(north, vec3f(0.31, 0.87, 0.38)));
  let fourth = cross(north, third);
  var sum = 0.0;
  for (var side = -1.0; side < 2.0; side += 2.0) {
    var s = side * half_;
    var q = vec3f(0.0);
    for (var i = 0; i < 4; i++) {
      let x = l.from_ + l.t * s;
      q = x - north * dot(x, north);
      q *= r / max(length(q), 1e-3);
      s = dot(q, l.t);
    }
    if (s < -l.eye || s > l.hit) { continue; }
    let px = 0.8 * l.px * (s + l.eye);
    let off = l.from_ + l.t * s - q;
    // (It goes round: what comes toward the eye is the brighter.)
    let on = cross(north, q) / r;
    let to = vec2f(dot(q, third), dot(q, fourth)) / r;
    let sways = vec2f(sunSoft_(vec3f(3.3 * to, own + 0.05 * runs)), sunSoft_(vec3f(3.3 * to, own + 9.0 - 0.05 * runs))) - 0.5;
    let d = vec2f(dot(off, q) / r, dot(off, north)) - vec2f(2.6, 1.2) * wide * sways;
    let mist = max(1.1 * wide, px);
    let thread = max(0.3 * wide, px);
    let knots = sunSoft_(vec3f(7.5 * to, own + 0.23 * runs));
    let fine_ = sunSoft_(vec3f(19.0 * to, own - 0.4 * runs));
    let lit = 0.25 + 3.2 * smoothstep(0.52, 0.85, knots) * (0.5 + fine_) + 0.5 * fine_;
    let d2 = dot(d, d);
    let its = 0.4 * exp(-1.4 * d2 / (mist * mist)) * (0.4 + 0.9 * knots) * wide / mist + 0.8 * exp(-1.4 * d2 / (thread * thread)) * lit * 0.3 * wide / thread;
    sum += its * (1.0 - 0.55 * dot(on, l.t)) * min(1.0 / max(length(cross(l.t, on)), 0.05), 1.4);
  }
  // (From within it, it would lie across the star as a beam does: it is faint there.)
  return sum * mix(0.12, 1.0, smoothstep(0.8 * r, 1.7 * r, length(l.from_ - l.t * l.eye)));
}
// A magnetar's field: a dipole's lines, in half planes round the way its poles look, each line as far out as the square of the sine of the angle from its pole; smaller ones
// within greater. `since`, `strong`: its flash, which runs out from line to line.
fn deadField_(l: DeadLook_, pole: vec3f, north: vec3f, runs: f32, since: f32, strong: f32) -> vec3f {
  let p = normalize(north - pole * dot(north, pole));
  let q = cross(pole, p);
  let stands = l.from_ - l.t * l.eye;
  let far_out = length(stands);
  var sum = vec3f(0.0);
  for (var j = 0; j < 5; j++) {
    let a = 0.6283185 * f32(j) + 0.2;
    let over = p * -sin(a) + q * cos(a);
    let out_ = p * cos(a) + q * sin(a);
    let meets = dot(l.t, over);
    // (A sheet of lines the eye passes through is seen by its edge, all of it at once: it fades out and in again, or it would flash.)
    let beside = smoothstep(0.0, 0.22, abs(dot(stands, over)) / far_out);
    if (abs(meets) < 1e-4 || beside <= 0.0) { continue; }
    let s = -dot(l.from_, over) / meets;
    if (s < -l.eye || s > l.hit) { continue; }
    let x = l.from_ + l.t * s;
    let r = length(x);
    let b = dot(x, out_);
    if (r < 1.0 || r > 12000.0 || abs(b) < 1e-3 * r) { continue; }
    let half_ = u32(2 * j) + select(0u, 1u, b < 0.0);
    // (Which line it is nearest to, by how far out each goes, 1.7 times the last; none quite where a rule would have it.)
    let far_ = log(r * r * r / (b * b));
    let u = (far_ - 0.75) / 0.53 - 0.5 * sunNumber_(half_, 3u);
    let k = round(u);
    if (k < 0.0 || k > 16.0) { continue; }
    let grows = length(3.0 * x / (r * r) - 2.0 * out_ / b);
    let off = abs(u - k) * 0.53 / grows;
    // (A round thread, however its sheet is turned to the look: as a drawn line it was a hair where that is nearly edge on.)
    let its = sunNumber_(half_ * 16u + u32(k), 4u);
    let own = (0.016 * r + 0.012) / max(abs(meets), 0.22);
    let wide = max(own, 0.9 * l.px * (s + l.eye) / max(abs(meets), 0.12));
    let high = atan2(dot(x, pole), abs(b));
    let flows = 0.45 + 1.1 * sunSoft_(vec3f(2.6 * high + runs * (0.5 + 0.5 * its) * select(1.0, -1.0, its > 0.5), 1.7 * k, f32(half_) * 1.3));
    let x2 = off / wide;
    // (A line is a bundle of threads that cross, each as bright as it is, in a faint glow.)
    let y = x2 * sign(u - k);
    let thin = max(0.16, 0.8 * l.px * (s + l.eye) / wide);
    var line = 0.1 * exp(-1.6 * x2 * x2) + 0.05 * exp(-0.6 * x2);
    for (var i = 0; i < 3; i++) {
      let z = (y - (0.3 + 0.4 * its) * sin(2.4 * high + 2.0944 * f32(i) + 6.3 * its)) / thin;
      line += 0.16 / thin * exp(-z * z) * (0.25 + 1.2 * sunSoft_(vec3f(5.0 * high + runs * select(1.7, -1.7, its > 0.5), f32(i) * 2.3, f32(half_) + 3.1 * k)));
    }
    line *= own / wide;
    // (Out along it: the small ones first, each brighter from its feet up, then dimming.)
    let t = since - 0.22 * k - 0.35 * cos(high);
    let burst = strong * smoothstep(0.0, 0.7, t) * exp(-max(t - 0.7, 0.0) / 2.6);
    // (A sheet seen all but edge on has its lines run together: faint there, or they are scratches across the rest.)
    let dims = beside * smoothstep(0.04, 0.26, abs(meets)) * (0.35 + 0.75 * its) / (1.0 + 0.16 * k) * smoothstep(0.0, 0.4, r - 1.0) * smoothstep(16.5, 14.0, u);
    sum += line * flows * dims * (0.7 * vec3f(0.5, 0.36, 1.0) + burst * vec3f(3.4, 2.9, 5.0));
  }
  return sum;
}

// All of it that way: what is added to the look, beside its disc's mean light over a disc so wide (`rs`, as `sunDisc_`'s).
fn sunDead_(k: i32, t: vec3f, way: vec3f, rs: f32, px: f32) -> vec3f {
  let much = suns_.sun[k].beam.w;
  if (much <= 0.0) { return vec3f(0.0); }
  let told_ = suns_.sun[k].turns;
  // (Nothing of it is farther out than twelve thousand radii.)
  let along = dot(t, way);
  let from_ = (t * along - way) * told_.x;
  let beside = dot(from_, from_);
  if (beside > 1.7e8 || (along < 0.0 && told_.x > 1.3e4)) { return vec3f(0.0); }
  let eye = along * told_.x;
  let l = DeadLook_(from_, t, eye, select(1e9, -sqrt(max(1.0 - beside, 0.0)), beside < 1.0 && along > 0.0), px);
  let beam = suns_.sun[k].beam.xyz;
  let north = suns_.sun[k].north.xyz;
  let runs = suns_.sun[k].close.x * 20.0;
  var light = vec3f(0.0);
  // (Its flash goes out along them too.)
  let burst = vec2f(1.0 + 4.5 * told_.z, 1.6 * told_.w * exp(-0.35 * told_.z));
  if (told_.y > 0.0) { light += select(1.8, 1.0, told_.y > 0.5) * told_.y * deadStream_(l, DeadStream_(beam, north, 0.06, 12500.0, 1.5, 0.2, 0.0, 11u), select(vec3f(0.55, 0.45, 1.0), vec3f(0.36, 0.66, 1.0), told_.y > 0.5), runs, burst); }
  if (told_.y > 0.5) {
    light += 0.8 * deadStream_(l, DeadStream_(north, north, 0.024, 9500.0, 1.9, 0.0, 0.02, 23u), vec3f(0.5, 0.62, 1.0), runs, vec2f(0.0));
    // (Wisps leave the one and join the other, at half the speed of light in truth.)
    var rings = 0.6 * deadRing_(l, north, 3600.0, 170.0, runs, 3.0) + 0.55 * deadRing_(l, north, 2000.0, 80.0, 1.6 * runs, 31.0);
    for (var i = 0; i < 2; i++) {
      let part = 0.11 * runs + 0.5 * f32(i);
      let goes = fract(part);
      rings += 0.4 * sin(3.1415927 * goes) * deadRing_(l, north, mix(2050.0, 3500.0, goes), 60.0 + 60.0 * goes, runs, 50.0 + 17.0 * (floor(part) % 40.0) + 7.0 * f32(i));
    }
    light += vec3f(0.6, 0.72, 1.0) * rings;
  } else {
    light += deadField_(l, beam, north, 0.25 * runs, told_.z, told_.w);
  }
  // (So hot that it burns a little past its edge.)
  if (l.hit > 1e8 && beside < 9.0) { light += vec3f(0.34, 0.5, 1.0) * 0.6 * exp(-(max(sqrt(beside), 1.0) - 1.0) / 0.07); }
  return light * much * rs * rs;
}
