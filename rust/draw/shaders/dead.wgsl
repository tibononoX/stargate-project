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
// A cone of lit gas both ways along `b`, as wide as `opens` times how far out it is, `long` in all; a thin bright line in its middle, clumps that go out along it.
fn deadCone_(l: DeadLook_, b: vec3f, opens: f32, long: f32, runs: f32) -> f32 {
  let at = deadBy_(l, b);
  let out_ = abs(at.u);
  if (at.far < 0.0 || out_ >= long) { return 0.0; }
  let own = 0.35 + opens * out_;
  // (Never thinner than a pixel, and then as much dimmer.)
  let wide = max(own, 0.8 * l.px * at.far);
  let x = at.off / wide;
  if (x > 2.6) { return 0.0; }
  let along = 2.2 * log2(out_ + 3.0);
  let clump = 0.55 + 0.9 * sunSoft_(vec3f(along - runs, 1.3 * at.side / wide, select(3.5, 9.5, at.u > 0.0)));
  let fine_ = 0.8 + 0.4 * sunSoft_(vec3f(3.7 * along - 2.6 * runs, 3.0 * at.side / wide, select(5.5, 1.5, at.u > 0.0)));
  let left = 1.0 - out_ / long;
  return (0.62 * exp(-1.5 * x * x) + 0.6 * exp(-22.0 * x * x)) * clump * fine_ * pow(left, 1.6) * (0.55 + 1.2 / (1.0 + 0.04 * out_)) * min(1.0 / at.square, 2.5) * own / wide * smoothstep(0.7, 1.6, out_);
}
// A ring of lit gas about its waist, `r` out and `wide` thick: where the look passes nearest to it, on its near side and its far one, each found by going to it in turn.
fn deadRing_(l: DeadLook_, north: vec3f, r: f32, wide: f32, runs: f32) -> f32 {
  let beside = dot(l.from_, l.from_);
  if (beside > (r + 3.0 * wide) * (r + 3.0 * wide)) { return 0.0; }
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
    let shown = max(wide, 0.8 * l.px * (s + l.eye));
    let x = length(l.from_ + l.t * s - q) / shown;
    // (It goes round: what comes toward the eye is the brighter. And it is no even hoop.)
    let on = cross(north, q) / r;
    let to = vec2f(dot(q, third), dot(q, fourth)) / r;
    let turned = vec2f(to.x * cos(0.12 * runs) + to.y * sin(0.12 * runs), to.y * cos(0.12 * runs) - to.x * sin(0.12 * runs));
    let clump = 0.35 + 1.0 * sunSoft_(vec3f(2.3 * turned, 0.013 * r)) + 0.35 * sunSoft_(vec3f(7.0 * turned, 0.007 * r));
    sum += exp(-1.4 * x * x) * clump * (1.0 - 0.55 * dot(on, l.t)) * min(1.0 / max(length(cross(l.t, on)), 0.05), 1.4) * wide / shown;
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
    let own = (0.014 * r + 0.012) / max(abs(meets), 0.22);
    let wide = max(own, 0.9 * l.px * (s + l.eye) / max(abs(meets), 0.12));
    let its = sunNumber_(half_ * 16u + u32(k), 4u);
    let high = atan2(dot(x, pole), abs(b));
    let flows = 0.45 + 1.1 * sunSoft_(vec3f(2.6 * high + runs * (0.5 + 0.5 * its) * select(1.0, -1.0, its > 0.5), 1.7 * k, f32(half_) * 1.3));
    let x2 = off / wide;
    let line = exp(-1.6 * x2 * x2) * own / wide + 0.05 * exp(-0.3 * x2);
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
  if (told_.y > 0.0) { light += vec3f(0.5, 0.74, 1.0) * told_.y * deadCone_(l, beam, 0.055, 12000.0, 0.9 * runs); }
  if (told_.y > 0.5) {
    light += vec3f(0.62, 0.7, 1.0) * 0.5 * deadCone_(l, north, 0.016, 6000.0, 0.55 * runs);
    light += vec3f(0.6, 0.72, 1.0) * (0.34 * deadRing_(l, north, 3600.0, 170.0, runs) + 0.2 * deadRing_(l, north, 2250.0, 95.0, 1.6 * runs));
  } else {
    light += deadField_(l, beam, north, 0.25 * runs, told_.z, told_.w);
  }
  return light * much * rs * rs;
}
