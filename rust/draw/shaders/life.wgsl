//! uses: suns_told, kinds, close, suns

// A sun's life, from close (docs/rust-plan/19-the-suns/08-a-suns-life.md): over its boiling ground its restless regions, the fans of threads that stand in them, the small
// eruptions all over it, its dark filaments. All in real time (`SunFace.pace`): what is wide hardly stirs, what is small is quick.

// How many lives a cell of 2^-`m` radii has had: the Sun's cells of 1,000 km live eight minutes, a smaller one less by the power two thirds of its width, none under four seconds.
fn sunLives_(k: i32, m: i32) -> f32 {
  let pace = suns_.sun[k].pace;
  return pace.x * min(pace.y * exp2(0.6666667 * f32(m)), 0.25);
}
// The `i`th of its restless regions, or the place of its flare: where, two of its own numbers, how wide (`SunTold::settled`). Its arches stand there too (`sunArches_`).
struct SunPlace_ { up: vec3f, a: vec3f, b: vec3f, reach: f32 }
fn sunPlace_(k: i32, i: i32) -> SunPlace_ {
  let own = u32(suns_.sun[k].prime.w);
  let a = sunThree_(vec3u(u32(i + 1), own, 5u));
  let b = sunThree_(vec3u(u32(i + 1), own, 6u));
  if (i < 0) { return SunPlace_(normalize(suns_.sun[k].flare.xyz), a, b, 0.1); }
  return SunPlace_(suns_.sun[k].places[i].xyz, a, b, suns_.sun[k].places[i].w);
}

// Its regions there, all in one go: how much of one it is in, 0 to 1, ragged; how much of the dark about one; how much of a filament.
fn sunRestless_(k: i32, n: vec3f, fine: f32) -> vec3f {
  var core = 0.0;
  var moat = 0.0;
  var dark = 0.0;
  var ragged = 9.0;
  for (var i = 0; i < i32(suns_.sun[k].close.y); i++) {
    let off = n - suns_.sun[k].places[i].xyz;
    let off_ = dot(off, off);
    if (off_ > 0.46) { continue; } // passed by
    let at = sunPlace_(k, i);
    let wide = at.reach;
    dark = max(dark, sunFilament_(k, i, at, n, fine));
    let near = off_ / (wide * wide);
    if (near > 9.0) { continue; } // passed by
    if (ragged > 8.0) { ragged = 1.1 * sunStirs_(sunOwn_(k, n) * 13.0 + 5.1) + 0.5 * sunStirs_(sunOwn_(k, n) * 41.0 - 8.3); }
    // (Longer along its belt than across it, as its spots draw it out.)
    let up_ = dot(off, suns_.sun[k].north.xyz);
    let d = sqrt(near + 1.2 * up_ * up_ / (wide * wide)) + ragged;
    core = max(core, (0.6 + 0.4 * at.b.z) * (1.0 - smoothstep(0.25, 1.15, d)));
    // (Gone before it is looked for no more: its ragged edge reaches further than that in places, and was cut along a ring.)
    moat = max(moat, smoothstep(0.8, 1.35, d) * (1.0 - smoothstep(1.5, 2.6, d)) * (1.0 - smoothstep(5.0, 9.0, near)));
  }
  return vec3f(core, moat * (1.0 - core), dark);
}

// The filament by the `i`th of them, 0 to 1: cooler gas held over its ground, seen dark against it: long, a little bent, feathered along one side.
fn sunFilament_(k: i32, i: i32, at: SunPlace_, n: vec3f, fine: f32) -> f32 {
  let own = u32(suns_.sun[k].prime.w);
  let a = sunThree_(vec3u(u32(i), own, 61u));
  let b = sunThree_(vec3u(u32(i), own, 62u));
  if (a.x > 0.9) { return 0.0; }
  // (It lies past a region's dark, on one side or the other.)
  let east = normalize(cross(suns_.sun[k].north.xyz, at.up) + vec3f(1e-5, 0.0, 0.0));
  let up = normalize(at.up + east * (at.reach + 0.1 + 0.14 * a.y) * select(-1.0, 1.0, a.z > 0.5) + suns_.sun[k].north.xyz * 0.24 * (b.x - 0.5));
  let long = mix(0.09, 0.24, b.y);
  let off = n - up;
  if (dot(off, off) > 1.4 * long * long) { return 0.0; }
  let lies = 2.4 * (b.z - 0.5);
  let e_ = normalize(cross(suns_.sun[k].north.xyz, up) + vec3f(1e-5, 0.0, 0.0));
  let along = e_ * cos(lies) + cross(up, e_) * sin(lies);
  let x = dot(off, along) / long;
  if (abs(x) >= 1.0) { return 0.0; }
  var y = dot(off, cross(up, along)) / long;
  y -= 0.3 * (a.y - 0.5) * (x * x - 0.4) + 0.05 * (sunLumps_(vec2f(4.0 * x + 9.0, 3.0), own + u32(i)) - 0.5);
  let ends = 1.0 - smoothstep(0.45, 1.0, abs(x));
  // (Its body, thick and thin; its barbs, aslant.)
  let thick = 0.042 * (0.35 + 1.3 * sunLumps_(vec2f(9.0 * x + 40.0, 7.0), own + u32(i))) * ends + 1e-4;
  let soft = max(0.6 * thick, 1.5 * fine / long);
  let body = 1.0 - smoothstep(thick - soft, thick + soft, abs(y));
  let barb = smoothstep(0.55, 0.8, sunLumps_(vec2f(38.0 * (x + 0.8 * y) + 90.0, 14.0 * y + 20.0), own + u32(i))) * smoothstep(0.0, 0.02, y) * (1.0 - smoothstep(0.03, 0.16, y));
  return ends * max(body * (0.65 + 0.35 * sunLumps_(vec2f(26.0 * x + 70.0, 60.0 * y + 40.0), own)), 0.6 * barb);
}

// Small eruptions, one size of them: in some of the cells of 2^-`m` radii that its ground goes through one stands for a while, a bright head on its ground and a short plume that
// leans over it; gone, another somewhere else. So many of the cells have one (`many`); they last so long in their middle, s. Each keeps to its own cell, so that this one alone is
// looked at; two rooms of cells, the one laid half a cell beside the other, leave no place bare.
fn sunBursts_(k: i32, at: SunAt_, n: vec3f, mu: f32, fine: f32, grain: f32, m: i32, many: f32, lasts: f32, own: u32) -> f32 {
  let wide = 1.0 / (fine * exp2(f32(m)));
  let shows = smoothstep(14.0, 60.0, wide) * (1.0 - smoothstep(3500.0, 7000.0, wide));
  if (shows <= 0.0) { return 0.0; }
  let out_ = sunOwn_(k, n);
  let thin = 1.5 / wide;
  return shows * (sunBurst_(k, sunCell_(at.u, at.off, u32(m), vec3f(0.0)), out_, at.look, mu, thin, grain, many, lasts, own)
    + sunBurst_(k, sunCell_(at.u, at.off, u32(m), vec3f(0.5, 0.37, 0.61)), out_, at.look, mu, thin, grain, many, lasts, own + 40u));
}
fn sunBurst_(k: i32, cell: SunCell_, out_: vec3f, eye: vec3f, mu: f32, thin: f32, grain: f32, many: f32, lasts: f32, own: u32) -> f32 {
  let whose = vec3u(cell.i + 1073741824) + vec3u(0u, 0u, own * 8192u);
  let h = sunThree_(whose);
  let life = lasts * exp2(3.0 * h.x - 1.5);
  let goes = suns_.sun[k].pace.x / life + 31.0 * h.y;
  let turn = floor(goes);
  let r = sunThree_(whose + vec3u(u32(turn) * 97u + 13u, 7u, 3u));
  // (How many there are changes from place to place: one comes and goes by degrees with it, or it was cut across.)
  let there = smoothstep(0.0, 0.14, many * 1.2 - r.x);
  if (there <= 0.0) { return 0.0; }
  let q = sunThree_(whose + vec3u(u32(turn) * 53u + 29u, 11u, 5u));
  let to = cell.f - (0.34 + 0.32 * vec3f(r.yz, q.x));
  let deep = dot(to, out_);
  if (abs(deep) > 0.45) { return 0.0; }
  let off = to - out_ * deep;
  // (Many small ones, few great. It flares up, then dies down, never steady.)
  let size = mix(0.07, 0.26, q.y * q.y * q.y);
  let part = goes - turn;
  let lit = smoothstep(0.0, 0.12, part) * pow(1.0 - part, 1.3) * (0.75 + 0.25 * sin(40.0 * part + 6.0 * h.z) * sin(23.0 * part));
  // (Its plume: up and to one side, laid where the look meets the ground behind it.)
  let a_ = 6.2831853 * q.z;
  let e_ = normalize(cross(out_, vec3f(0.31, 0.87, 0.38)));
  let lean = e_ * cos(a_) + cross(out_, e_) * sin(a_);
  let look = eye - out_ * dot(eye, out_);
  var to_ = 0.55 * lean + look * (0.8 / max(mu, 0.3));
  let long = min(size * (1.6 + 2.6 * r.y), 0.46) * min(1.0, 1.3 / length(to_));
  let x = dot(off, to_) / dot(to_, to_) / long;
  let y = length(off - to_ * x * long);
  let foot = size * 0.42 + thin;
  // (Torn, and knotted within, as its ground is: smooth, they were balls out of focus.)
  let head = max(0.0, 0.55 + 4.0 * grain) * exp(-dot(off, off) / (foot * foot) * clamp(1.0 - 5.0 * grain, 0.35, 3.0)) * min(1.0, size * size / (thin * thin));
  var plume = 0.0;
  if (x > -0.1 && x < 1.1) {
    let open = size * (0.3 + 1.1 * max(x, 0.0)) + thin;
    let across = y / open * sign(dot(cross(to_, off), out_));
    let threads = 0.25 + 1.5 * sunLumps_(vec2f(5.0 * across + 40.0, 1.5 * x - 0.02 * goes + 9.0), whose.x ^ whose.z);
    plume = 0.6 * threads * exp(-2.0 * across * across) * smoothstep(-0.1, 0.05, x) * (1.0 - smoothstep(0.15, 1.05, x));
  }
  // (Fading where its cell ends: cut there, it had an edge.)
  let sides = min(cell.f, 1.0 - cell.f);
  let within = there * (1.0 - smoothstep(0.25, 0.45, abs(deep))) * smoothstep(0.0, 0.14, min(sides.x, min(sides.y, sides.z)));
  return within * (0.7 + 1.9 * r.z * r.z) * lit * (1.5 * head + plume);
}
// All of them there: on the Sun some hundred and fifty at once on a face, from 0.008 of its radius, half of them gone in eighteen minutes; campfires from nearer; sparks from low over it.
fn sunSmall_(k: i32, at: SunAt_, n: vec3f, mu: f32, fine: f32, grain: f32, stir: f32) -> f32 {
  let own = u32(suns_.sun[k].prime.w);
  // (Gathered in places, few in others.)
  let more = (0.35 + 0.65 * suns_.sun[k].pace.w) * max(0.25, 1.0 + 3.0 * sunStirs_(sunOwn_(k, n) * 5.0 - 3.3)) + 1.2 * stir;
  return sunBursts_(k, at, n, mu, fine, grain, 3, 0.4 * more, 2000.0, own + 4u) + sunBursts_(k, at, n, mu, fine, grain, 4, 0.7 * more, 1000.0, own) + 0.85 * sunBursts_(k, at, n, mu, fine, grain, 7, 0.3 * more, 260.0, own + 1u)
    + 0.7 * sunBursts_(k, at, n, mu, fine, grain, 10, 0.18 * more, 60.0, own + 2u) + 0.6 * sunBursts_(k, at, n, mu, fine, grain, 13, 0.12 * more, 14.0, own + 3u);
}

// What of all that is on its ground: how much brighter it is there, over `mottled`, its own hot patches; and how much of its light the dark things leave.
fn sunAlive_(k: i32, at: SunAt_, n: vec3f, mu: f32, fine: f32, mottled: f32) -> vec2f {
  let restless = sunRestless_(k, n, fine);
  let core = restless.x;
  // (A lace of hot knots, its own patches made far stronger.)
  let knots = max(0.0, mottled + 0.05);
  let more = core * (0.5 + 34.0 * knots * knots) + sunSmall_(k, at, n, mu, fine, mottled, core);
  let left = (1.0 + 2.4 * sunStirs_(sunOwn_(k, n) * 2.6 + 17.0)) * (1.0 - 0.32 * restless.y) * (1.0 - 0.7 * restless.z * (1.0 - core));
  return vec2f(more, left);
}

// Their gas, `heat` 0 to 1: of the tone its hot ground has, white where it is hottest.
fn sunFanned_(heat: f32) -> vec3f { let h = min(heat, 1.0); return vec3f(1.0, 0.62 + 0.38 * h, 0.4 + 0.6 * h); }
// The fans that stand in its regions: from a bright foot fine threads open upward and thin out, gas going up them at its own speed. Beside its disc's mean light.
fn sunFans_(k: i32, t: vec3f, way: vec3f, far_: f32, hit: f32, fine: f32) -> vec3f {
  var light = vec3f(0.0);
  let own = u32(suns_.sun[k].prime.w);
  let runs = suns_.sun[k].pace.x * suns_.sun[k].pace.z;
  for (var i = 0; i < i32(suns_.sun[k].close.y); i++) {
    let reach = suns_.sun[k].places[i].w;
    // (Told apart from afar: no look that passes well by it.)
    let to = suns_.sun[k].places[i].xyz * (1.0 + reach) + way * far_;
    let nearest = max(dot(to, t), 0.0);
    let ball = 3.9 * reach + 0.02;
    if (dot(to, to) - nearest * nearest > ball * ball) { continue; } // passed by
    // (Nor of one behind its ground.)
    if (nearest - ball > hit) { continue; } // passed by
    let place = sunPlace_(k, i);
    let e_ = normalize(cross(place.up, vec3f(0.31, 0.87, 0.38)));
    for (var j = 0u; j < 7u; j++) {
      let a = sunThree_(vec3u(u32(i), own + j, 71u));
      let b = sunThree_(vec3u(u32(i), own + j, 72u));
      if (a.x > 0.85) { continue; }
      let round_ = 6.2831853 * a.y;
      let aside = e_ * cos(round_) + cross(place.up, e_) * sin(round_);
      let up = normalize(place.up + aside * reach * (0.35 + 0.6 * a.z));
      // (Its plane, turned any way; it leans out from its region's middle.)
      // (Its foot, a round glow where it stands, whichever way it is looked at.)
      let from_ = up + way * far_;
      let near = from_ - t * dot(from_, t);
      let foot = dot(near, near) / (0.012 * reach * reach + fine * fine);
      var glow = 0.0;
      if (foot < 12.0) { glow = exp(-foot) * smoothstep(0.0, 0.1, -dot(from_, up)); }
      light += 0.9 * glow * (0.45 + 0.9 * b.y) * sunFanned_(0.9);
      let lies = 3.1415927 * b.x;
      let f_ = normalize(cross(up, vec3f(0.31, 0.87, 0.38)));
      let along = f_ * cos(lies) + cross(up, f_) * sin(lies);
      let over = normalize(cross(up, along) + up * 0.5 * (b.y - 0.5));
      let dip = dot(t, over);
      if (abs(dip) < 2e-3) { continue; }
      let l = dot(up + way * far_, over) / dip;
      if (l <= 0.0 || l >= hit) { continue; }
      let p = t * l - way * far_ - up;
      // (Gone before it is passed by: its widest, faint, reached past that and was cut along a ring.)
      let from_place = t * l - to;
      let within = 1.0 - smoothstep(0.6, 1.0, dot(from_place, from_place) / (ball * ball));
      if (within <= 0.0) { continue; }
      let tall = reach * mix(1.1, 3.0, b.z * b.z);
      let y = (length(up + p) - 1.0) / tall;
      if (y < -0.02 || y > 1.3) { continue; }
      let y_ = max(y, 0.0);
      let x = dot(p, along) / tall - 0.8 * dot(aside, along) * y_ * (0.3 + y_);
      let open = 0.012 + mix(0.35, 1.0, a.x) * pow(y_, 1.1);
      let c = x / open;
      if (abs(c) > 1.25) { continue; }
      // (Threads of three widths, each brighter and dimmer along it; those finer than a pixel are not told apart.)
      let whose = own + u32(i) * 8u + j + 300u;
      let thin = fine / (tall * open);
      let flows = runs / tall;
      let wide_ = sunLumps_(vec2f(3.2 * c + 20.0, 1.1 * y - 0.6 * flows + 50.0), whose);
      let mid = mix(sunLumps_(vec2f(11.0 * c + 60.0, 1.7 * y - 0.9 * flows + 70.0), whose + 1u), 0.5, smoothstep(0.02, 0.09, thin));
      let small = mix(sunLumps_(vec2f(31.0 * c + 90.0, 2.6 * y - 1.3 * flows + 90.0), whose + 2u), 0.5, smoothstep(0.008, 0.03, thin));
      let threads = (0.15 + 1.2 * wide_ * wide_) * (0.2 + 1.7 * mid * mid) * (0.35 + 1.5 * small * small);
      let edge = 1.0 - smoothstep(0.35, 1.25, abs(c));
      let high = exp(-2.7 * y_) * (1.0 - smoothstep(0.75, 1.3, y_)) * smoothstep(0.0, 0.05, y);
      let its = 5.0 * within * threads * edge * high * (0.45 + 0.9 * b.y) * min(0.55 / abs(dip), 1.4);
      light += its * sunFanned_(0.2 + 0.6 * exp(-4.0 * y_) + 0.3 * mid);
    }
  }
  return light;
}
