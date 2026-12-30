//! uses: suns_told, kinds, close, suns

// A sun's life, from close (docs/rust-plan/19-the-suns/08-a-suns-life.md): over its boiling ground its restless regions, the fans of threads that stand in them, the small
// eruptions all over it, its dark filaments. All of it far quicker than in truth (`SunFace.pace`), so that one sees it move from wherever one is: a liberty.

// How many lives a cell of 2^-`m` radii has had: the widest patches one sees live some ten seconds, a smaller one less, by the fourth root of its width, none under seven.
fn sunLives_(k: i32, m: i32) -> f32 {
  let pace = suns_.sun[k].pace;
  return pace.x * min(pace.y * exp2(0.25 * f32(m)), 0.15);
}
// The `i`th of its restless regions: where, one of its own numbers, how wide (`SunTold::settled`). Its arches stand there too (`sunArches_`).
struct SunPlace_ { up: vec3f, b: vec3f, reach: f32 }
fn sunPlace_(k: i32, i: i32) -> SunPlace_ {
  let own = u32(suns_.sun[k].prime.w);
  let b = sunThree_(vec3u(u32(i + 1), own, 6u));
  return SunPlace_(suns_.sun[k].places[i].xyz, b, suns_.sun[k].places[i].w);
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
  let lit = smoothstep(0.0, 0.12, part) * pow(1.0 - part, 1.3) * (0.75 + 0.25 * sin(22.0 * part + 6.0 * h.z) * sin(13.0 * part));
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
// All of them there: on the Sun some hundred and fifty at once on a face, from 0.008 of its radius; campfires from nearer; sparks from low over it.
fn sunSmall_(k: i32, at: SunAt_, n: vec3f, mu: f32, fine: f32, grain: f32, stir: f32) -> f32 {
  let own = u32(suns_.sun[k].prime.w);
  // (Gathered in places, few in others.)
  let more = (0.35 + 0.65 * suns_.sun[k].pace.w) * max(0.25, 1.0 + 3.0 * sunStirs_(sunOwn_(k, n) * 5.0 - 3.3)) + 1.2 * stir;
  return sunBursts_(k, at, n, mu, fine, grain, 3, 0.4 * more, 24.0, own + 4u) + sunBursts_(k, at, n, mu, fine, grain, 4, 0.7 * more, 17.0, own) + 0.85 * sunBursts_(k, at, n, mu, fine, grain, 7, 0.3 * more, 11.0, own + 1u)
    + 0.7 * sunBursts_(k, at, n, mu, fine, grain, 10, 0.18 * more, 7.0, own + 2u) + 0.6 * sunBursts_(k, at, n, mu, fine, grain, 13, 0.12 * more, 5.0, own + 3u);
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

// A flare from close, over its ground's light `c` there: as on the real one two torn ribbons, white hot, that part along the line its arches stand over, a lace of fire between them, and
// the ground lit up round it; all of the star's own fire, no patch laid over it (the owner, 2026-12-29).
fn sunBurns_(k: i32, n: vec3f, c: vec3f, fine: f32) -> vec3f {
  let patch_ = suns_.sun[k].flare;
  let w = patch_.w;
  let p = (n - patch_.xyz) / w;
  let far2 = dot(p, p);
  // (Few pixels wide it is one spark, with a soft glow, no disc.)
  let e = fine / w;
  let told = 1.0 - smoothstep(0.1, 0.25, e);
  let s2 = far2 / max(1.0, 9.0 * e * e);
  if (far2 > 6.0 && s2 > 6.0) { return c; } // passed by
  let spark = c + (1.0 - told) * suns_.sun[k].disc.xyz * vec3f(1.0, 0.86, 0.72) * (4.0 * exp(-7.0 * s2) + 0.6 * exp(-1.6 * s2)) * (1.0 - smoothstep(4.0, 6.0, s2));
  if (told <= 0.0) { return spark; }
  let along = suns_.sun[k].flares[1].xyz;
  let side = cross(patch_.xyz, along);
  let runs = suns_.sun[k].pace.x;
  // (Torn by its ground's own stirring, each size in its own time; those finer than a pixel are not told apart.)
  let q = sunOwn_(k, n) / w;
  let a = sunStirs_(q * 1.7 + vec3f(0.11, -0.09, 0.1) * runs);
  let b = sunStirs_(q * 4.9 - vec3f(0.17, 0.2, -0.15) * runs + 7.1) * (1.0 - smoothstep(0.04, 0.12, e));
  let d = sunStirs_(q * 14.0 + vec3f(0.3, -0.26, 0.28) * runs - 3.7) * (1.0 - smoothstep(0.015, 0.04, e));
  let u = dot(p, along);
  let v = dot(p, side) + 0.75 * a + 0.32 * b + 0.12 * d;
  let ends = 1.0 - smoothstep(0.55, 1.5, abs(u + 0.5 * b));
  let knots = max(0.0, 0.55 + 1.5 * b + 1.3 * d);
  let off = (abs(v) - 0.34) / 0.1;
  let ribbon = exp(-off * off) * ends * (0.35 + 1.3 * knots);
  let lace = (1.0 - smoothstep(0.2, 0.75, abs(v))) * ends * knots * knots;
  let lit = exp(-1.7 * far2) * (1.0 - smoothstep(4.0, 6.0, far2));
  let heat = 1.5 * ribbon + 0.5 * lace + 0.3 * lit;
  let tone = mix(vec3f(1.0, 0.66, 0.42), vec3f(1.0, 0.97, 0.95), smoothstep(0.25, 1.4, heat));
  return spark + told * (1.6 * c * lit + suns_.sun[k].disc.xyz * tone * (3.2 * ribbon + 1.1 * lace + 0.25 * lit) + min(0.05 * suns_.sun[k].burns.xyz, vec3f(2.0)) * ribbon * ribbon);
}

// Their gas, `heat` 0 to 1: of the tone its hot ground has, white where it is hottest.
fn sunFanned_(heat: f32) -> vec3f { let h = min(heat, 1.0); return vec3f(1.0, 0.62 + 0.38 * h, 0.4 + 0.6 * h); }
// Its thin outer gas, that shines on past its edge, over the place `stands` there, `q` radii from its middle: measured on the real one, a dozen times as bright here as there. A thin
// bright line at the very edge; over that it falls by half in 0.01 to 0.07 of a radius, by how stirred its ground is there, next to nothing at its poles; soft plumes in it, each of its
// own length and leaning its own way; and the last of it a deep red, paler on a paler star. Before its disc too, the more the nearer its edge: so no dark rim is left.
fn sunAura_(k: i32, t: vec3f, way: vec3f, stands: vec3f, ahead: f32, q: f32, mu: f32, fine: f32) -> vec3f {
  let up_ = max(0.0, q - 1.0);
  if (up_ > 0.4) { return vec3f(0.0); }
  let own = suns_.sun[k].prime.w;
  let at = sunOwn_(k, stands);
  var stirred = clamp(0.4 + 1.3 * (sunSoft_(at * 2.9 + own) - 0.5), 0.0, 1.0) * (1.0 - 0.7 * smoothstep(0.7, 0.95, abs(at.z)));
  // (Tallest about a restless region.)
  for (var i = 0; i < i32(suns_.sun[k].close.y); i++) {
    let place = suns_.sun[k].places[i];
    let off = stands - place.xyz;
    stirred += (1.0 - stirred) * 0.9 * exp(-dot(off, off) / (4.5 * place.w * place.w));
  }
  var tall = 0.02 + 0.055 * stirred * stirred;
  // (So much of it as the look goes through, from where the eye is.)
  let through = select(1.0 / (1.0 - ahead * 5.6), 1.0 + tanh(4.0 * ahead), ahead > 0.0);
  let much = 0.75 * (0.6 + 0.6 * suns_.sun[k].pace.w) * through;
  let line = 0.5 * exp(-up_ / max(0.007, 1.2 * fine)) * (1.0 - smoothstep(0.0, 0.16, mu));
  let near_ = mix(vec3f(1.0, 0.86, 0.74), vec3f(1.0, 0.64, 0.4), suns_.sun[k].high.w);
  if (q < 1.0) {
    return near_ * much * ((0.55 + 0.5 * stirred) * 0.5 * (1.0 - smoothstep(0.0, 0.6, mu)) / (1.0 + mu * sqrt(1.5708 / tall)) + line);
  }
  let aside = sunOwn_(k, normalize(cross(t, way) + vec3f(1e-7, 0.0, 0.0)));
  let from_ = at + aside * (1.6 * sunStirs_(at * 3.4 + own + 9.0) * up_);
  // (Three widths of them; those finer than a pixel are not told apart.)
  let wide_ = sunStirs_(from_ * 15.0 - own + suns_.sun[k].pace.x * vec3f(0.05, 0.06, -0.05));
  // (They stream outward.)
  let goes = suns_.sun[k].pace.x * suns_.sun[k].pace.z - 0.7 * up_;
  let mid = sunStirs_(from_ * 47.0 + 5.3 - goes * vec3f(19.0, -23.0, 17.0)) * (1.0 - smoothstep(0.15, 0.5, fine * 47.0));
  let small = sunStirs_(from_ * 140.0 - 8.1 - goes * vec3f(-25.0, 22.0, 28.0)) * (1.0 - smoothstep(0.15, 0.5, fine * 140.0));
  tall *= max(0.6, 1.0 + 0.8 * wide_);
  let plumes = max(0.3, 1.0 + smoothstep(0.0, 0.08, up_) * (0.5 * wide_ + 0.6 * mid + 0.4 * small));
  let light = (0.55 + 0.5 * stirred) * exp(-up_ / tall) * plumes + line + (0.05 + 0.08 * stirred) * exp(-up_ / 0.11) * (0.5 + 0.5 * plumes);
  return mix(near_, mix(vec3f(1.0, 0.64, 0.42), vec3f(1.0, 0.33, 0.1), suns_.sun[k].high.w), smoothstep(0.0, 0.2, up_)) * much * light * (1.0 - smoothstep(0.1, 0.4, up_));
}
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
    let by = max(0.0, dot(to, to) - nearest * nearest) / (ball * ball);
    if (by > 1.0) { continue; } // passed by
    // (Nor of one behind its ground.)
    if (nearest - ball > hit) { continue; } // passed by
    // (A haze of gas hangs over it: so its edge is brightest and tallest where a region stands there.)
    let hangs = 1.6 * reach;
    let there = 0.5 * (tanh(1.5 * (hit - nearest) / hangs) + tanh(1.5 * dot(to, t) / hangs));
    let before_ = mix(0.3, 0.05, smoothstep(0.0, 0.35, far_ * dot(t, way) - hit));
    light += select(0.45, before_, hit < 1e8) * (0.4 + 0.6 * suns_.sun[k].pace.w) * max(0.0, there) * exp(-2.0 * ball * sqrt(by) / hangs) * pow(max(0.0, 1.0 - by), 3.0) * mix(vec3f(1.0, 0.8, 0.64), vec3f(1.0, 0.56, 0.3), suns_.sun[k].high.w);
    for (var j = 0; j < 7; j++) {
      // (Its foot; the way its plane looks, turned any way: it leans out from its region's middle.)
      let stands = suns_.sun[k].fans[14 * i + 2 * j];
      let tall = stands.w;
      if (tall <= 0.0) { continue; }
      let up = stands.xyz;
      // (A round glow where it stands, whichever way it is looked at.)
      let from_ = up + way * far_;
      let near = from_ - t * dot(from_, t);
      let foot = dot(near, near) / (0.012 * reach * reach + fine * fine);
      if (foot < 12.0) { light += 0.9 * exp(-foot) * smoothstep(0.0, 0.1, -dot(from_, up)) * (0.45 + 0.9 * sunThree_(vec3u(u32(i), own + u32(j), 72u)).y) * sunFanned_(0.9); }
      let leans = suns_.sun[k].fans[14 * i + 2 * j + 1];
      let over = leans.xyz;
      let dip = dot(t, over);
      if (abs(dip) < 2e-3) { continue; }
      let l = dot(up + way * far_, over) / dip;
      if (l <= 0.0 || l >= hit) { continue; }
      let p = t * l - way * far_ - up;
      // (Gone before it is passed by: its widest, faint, reached past that and was cut along a ring.)
      let from_place = t * l - to;
      let within = 1.0 - smoothstep(0.6, 1.0, dot(from_place, from_place) / (ball * ball));
      if (within <= 0.0) { continue; }
      let y = (length(up + p) - 1.0) / tall;
      if (y < -0.02 || y > 1.3) { continue; }
      let y_ = max(y, 0.0);
      let x = dot(p, normalize(cross(over, up))) / tall - leans.w * y_ * (0.3 + y_);
      let open = 0.012 + mix(0.35, 1.0, sunThree_(vec3u(u32(i), own + u32(j), 71u)).x) * pow(y_, 1.1);
      let c = x / open;
      if (abs(c) > 1.25) { continue; }
      // (Threads of three widths, each brighter and dimmer along it; those finer than a pixel are not told apart.)
      let whose = own + u32(i * 8 + j) + 300u;
      let thin = fine / (tall * open);
      let flows = runs / tall;
      let wide_ = sunLumps_(vec2f(3.2 * c + 20.0, 1.1 * y - 0.6 * flows + 50.0), whose);
      let mid = mix(sunLumps_(vec2f(11.0 * c + 60.0, 1.7 * y - 0.9 * flows + 70.0), whose + 1u), 0.5, smoothstep(0.02, 0.09, thin));
      let small = mix(sunLumps_(vec2f(31.0 * c + 90.0, 2.6 * y - 1.3 * flows + 90.0), whose + 2u), 0.5, smoothstep(0.008, 0.03, thin));
      let threads = (0.15 + 1.2 * wide_ * wide_) * (0.2 + 1.7 * mid * mid) * (0.35 + 1.5 * small * small);
      let edge = 1.0 - smoothstep(0.35, 1.25, abs(c));
      let high = exp(-2.7 * y_) * (1.0 - smoothstep(0.75, 1.3, y_)) * smoothstep(0.0, 0.05, y);
      let its = 5.0 * within * threads * edge * high * (0.45 + 0.9 * sunThree_(vec3u(u32(i), own + u32(j), 72u)).y) * min(0.55 / abs(dip), 1.4);
      light += its * sunFanned_(0.2 + 0.6 * exp(-4.0 * y_) + 0.3 * mid);
    }
  }
  return light;
}
