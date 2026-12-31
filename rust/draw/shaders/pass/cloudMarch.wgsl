//! uses: bound, cloud_field, cloud_lit, cloud_met, clouded, fromHigh, made/air, made/blocks, made/globe

// The clouds near, marched through (docs/rust-weather-plan/07 and 12, weather 5): a quarter of the window's size, each point one ray of its four, another each frame
// (pass/cloudKept.wgsl puts them together). Told of each: its light and what it lets through; how far off its clouds are and how far it went, km.
struct Marched_ { @location(0) light: vec4f, @location(1) far: vec4f }

const STEPS_: i32 = 112;
// How far a ray's lights are looked for towards a sun, km: each step longer than the one before.
const TOWARDS_: array<f32, 5> = array<f32, 5>(0.07, 0.16, 0.36, 0.8, 1.8);

// Sent so much more ahead, or back, than all round (Henyey and Greenstein, all round being 1).
fn ahead_(g: f32, c: f32) -> f32 {
  let d: f32 = 1.0 + g * g - 2.0 * g * c;
  return (1.0 - g * g) / (d * sqrt(d));
}
// How much of a sun's light shows on them, so deep in them from it: what comes straight, brighter towards it, then what has been sent round once and many times, which goes deeper.
fn lightAt_(deep: f32, c: f32) -> f32 {
  let once: f32 = 0.35 * min(ahead_(0.72, c), 9.0) + 0.65 * ahead_(-0.15, c);
  return 0.36 * exp(-deep) * once + 0.32 * exp(-0.28 * deep) * (0.7 + 0.3 * ahead_(0.35, c)) + 0.26 * exp(-0.05 * deep);
}
// The wide of a fine step so far off, km.
fn fine_(s: f32) -> f32 { return clamp(0.013 * s, 0.022, 0.45); }

var<private> eye_: vec3f;
var<private> to_: vec3f;
var<private> R_KM_: f32;
// So far along the ray: how high, km (never one great number taken from another).
fn highAt_(s: f32) -> f32 {
  let e: f32 = clouded_.begins.w * 0.001;
  let r: f32 = R_KM_ + e;
  let up: f32 = dot(fr.u_frame[1], to_);
  let over: f32 = 2.0 * r * up * s + s * s;
  return e + over / (sqrt(max(r * r + over, 0.0)) + r);
}
// How deep it is towards the first sun from there: the masses alone.
fn towardsSun_(at: vec3f, sun: vec3f, dice: f32) -> f32 {
  var deep: f32 = 0.0;
  var far: f32 = 0.0;
  for (var k: i32 = 0; k < 5; k++) {
    let long_: f32 = TOWARDS_[k];
    let q: vec3f = at + sun * (far + long_ * mix(0.3, 0.7, dice));
    far += long_;
    let r: f32 = length(q);
    deep += massAt_(fieldOf_(columnOver_(q / r, r - R_KM_, dice), r - R_KM_)) * long_;
    if (deep * clouded_.thick > 40.0) { break; }
  }
  return deep * clouded_.thick;
}
// The ice high over them, a flat sheet: its light and what it lets through, where the ray meets it.
fn iceAt_(s: f32, towards: f32, dice: f32) -> vec4f {
  let q: vec3f = normalize(eye_ + to_ * s);
  let on: vec3f = fr.u_toMap * q;
  let deep: f32 = columnOver_(on, 0.0, dice).deep.w * 3.6 * clouded_.thick / sqrt(max(abs(dot(q, to_)), 0.08));
  if (deep < 0.004) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  let up: f32 = clouded_.tops.z / world_.R_;
  let mu: f32 = dot(on, fr.u_toMap * fr.u_sunAt);
  let star: vec3f = fr.u_star * (fr.u_eye / 3.1415927);
  var sky: vec3f = star * fr.u_skyShows * skyLightAt(up, mu) + fr.u_night * (fr.u_eye / 3.1415927);
  let sun: vec3f = warm_(star * fr.u_sunShows * sunOnLand(up, mu), evening_(mu, 0.0), towards);
  let others: vec3f = beside_(q, mu, up, &sky);
  let left: f32 = exp(-0.55 * deep);
  return vec4f((1.0 - left) * (sun * (0.42 + 0.16 * min(ahead_(0.6, towards), 9.0)) + 0.6 * others + 0.8 * sky), left);
}
// What the other suns and the moons give there, all round; what they give the sky, added to it.
fn beside_(d: vec3f, mu: f32, up: f32, sky: ptr<function, vec3f>) -> vec3f {
  var sum: vec3f = vec3f(0.0);
  for (var m: i32 = 0; m < 6; m++) {
    if (fr.u_bodyLight[m].w <= 0.0) { break; }
    if (fr.u_bodyLight[m].w < 1.5 && mu >= 0.1) { continue; }
    let its: f32 = dot(d, fr.u_bodyAt[m]);
    if (its <= -0.1 && fr.u_bodyLight[m].w < 1.5) { continue; }
    sum += bodyOn_(m, its, up, sky);
  }
  return sum;
}
// The light a place in them sends to the eye: `f` the cloud there, `on` the way to it in its map's frame, `high` km.
fn sends_(f: Field_, at: vec3f, on: vec3f, high: f32, towards: f32, dice: f32) -> vec3f {
  let up: f32 = max(high, 0.0) / R_KM_;
  let sun: vec3f = fr.u_toMap * fr.u_sunAt;
  let d: vec3f = on * fr.u_toMap;
  let mu: f32 = dot(on, sun);
  let star: vec3f = fr.u_star * (fr.u_eye / 3.1415927);
  var sky: vec3f = star * fr.u_skyShows * skyLightAt(up, mu) + fr.u_night * (fr.u_eye / 3.1415927) + northernOn_(d) * (fr.u_eye / 3.1415927);
  var direct: vec3f = star * fr.u_sunShows * sunOnLand(up, mu);
  mistVeil(high * 1000.0 + fr.u_land.x, &direct, &sky, mu);
  let others: vec3f = beside_(d, mu, up, &sky);
  var light: vec3f = vec3f(0.0);
  if (max(direct.x, max(direct.y, direct.z)) > 0.0) { light = warm_(direct, evening_(mu, 0.0), towards) * lightAt_(towardsSun_(at, sun, dice), towards); }
  // (The sky's: all of it on their heads, less down in them; from under them what the land sends back.)
  let open: f32 = mix(0.38, 1.0, f.up * f.up) * (1.0 - 0.4 * smoothstep(0.0, 0.5, f.into));
  let back: vec3f = FROM_LAND_ * (1.0 - f.up) * (max(mu, 0.0) * direct + sky);
  return light + open * (0.75 * sky + 0.45 * others) + back;
}

@fragment
fn pixels(@builtin(position) px: vec4f, @location(0) window: vec2f) -> Marched_ {
  // (Which of its four rays: a pixel of the window's own, the first of its four.)
  let turn: vec2i = vec2i(i32(clouded_.march.z) & 1, i32(clouded_.march.z) >> 1u);
  let at: vec2i = 4 * vec2i(px.xy) + 2 * turn;
  let deep: f32 = textureLoad(u_onceDepth, min(at, vec2i(textureDimensions(u_onceDepth)) - 1), 0);
  let w: Way_ = wayAt_(window + (0.5 * vec2f(turn) - 0.375) * vec2f(dpdx(window).x, dpdy(window).y), deep);
  R_KM_ = world_.R_ * 0.001;
  eye_ = w.o * R_KM_;
  to_ = w.to;
  let dice: f32 = fract(52.9829189 * fract(dot(vec2f(at), vec2f(0.06711056, 0.00583715))) + clouded_.march.w);
  let reach: f32 = clouded_.march.y;
  let ends: f32 = min(w.land * R_KM_, 60000.0);
  // (From the lowest any stands to the highest.)
  let lowest: f32 = 0.15;
  let highest: f32 = max(clouded_.tops.w, clouded_.tops.z) * 0.001 + 0.4;
  let e: f32 = clouded_.begins.w * 0.001;
  let head: vec2f = meetsFrom_(w.eye, w.up, w.to, highest / R_KM_) * R_KM_;
  let foot: vec2f = meetsFrom_(w.eye, w.up, w.to, lowest / R_KM_) * R_KM_;
  var s: f32 = 0.0;
  var end: f32 = min(ends, reach);
  if (e > highest) {
    if (head.x > head.y || head.x < 0.0) { end = -1.0; }
    s = head.x;
  } else {
    end = min(end, head.y);
    if (e < lowest) { s = max(foot.y, 0.0); }
  }
  let towards: f32 = dot(to_, fr.u_sunAt);
  let ice: vec2f = meetsFrom_(w.eye, w.up, w.to, clouded_.tops.z / world_.R_) * R_KM_;
  var iced: f32 = select(ice.x, ice.y, e * 1000.0 < clouded_.tops.z);
  if (ice.x > ice.y || iced <= 0.0 || iced >= min(ends, reach)) { iced = 1e9; }
  var light: vec3f = vec3f(0.0);
  var left: f32 = 1.0;
  var far: vec2f = vec2f(0.0);
  s += dice * fine_(s);
  for (var k: i32 = 0; k < STEPS_ + fr.u_zero; k++) {
    if (s >= iced) {
      let its: vec4f = iceAt_(iced, towards, dice);
      let fades: f32 = 1.0 - smoothstep(0.75 * reach, reach, iced);
      light += left * fades * its.xyz;
      let took: f32 = left * fades * (1.0 - its.w);
      far += took * vec2f(iced, 1.0);
      left -= took;
      iced = 1e9;
    }
    if (s >= end || left < 0.01) { break; }
    let q: vec3f = eye_ + to_ * s;
    let on: vec3f = fr.u_toMap * (q / length(q));
    let high: f32 = highAt_(s);
    let f: Field_ = fieldOf_(columnOver_(on, high, dice), high);
    let rough: f32 = f.heaps + f.torn;
    let step_: f32 = fine_(s);
    if (f.into < -rough) {
      s += clamp(0.8 * (-f.into - rough), step_, 0.2 * s + 1.0);
      continue;
    }
    let p: vec3f = on * (R_KM_ + high);
    let thick: f32 = thickAt_(f, p, 1.5 * w.pixel * s / R_KM_) * clouded_.thick * (1.0 - smoothstep(0.75 * reach, reach, s));
    if (thick > 0.02) {
      let took: f32 = left * (1.0 - exp(-thick * step_));
      light += took * sends_(f, p, on, high, towards, dice);
      far += took * vec2f(s, 1.0);
      left -= took;
    }
    s += step_;
  }
  if (iced < 1e8 && left > 0.01) {
    let its: vec4f = iceAt_(iced, towards, dice);
    let took: f32 = left * (1.0 - smoothstep(0.75 * reach, reach, iced)) * (1.0 - its.w);
    light += left * (1.0 - smoothstep(0.75 * reach, reach, iced)) * its.xyz;
    far += took * vec2f(iced, 1.0);
    left -= took;
  }
  // (A ray all but filled is full: what is left of it would show the land as a faint picture on a white cloud.)
  let full: f32 = min((1.0 - left) / 0.985, 1.0);
  return Marched_(vec4f(light * full / max(1.0 - left, 1e-4), 1.0 - full), vec4f(select(0.0, far.x / max(far.y, 1e-6), far.y > 1e-4), ends, 0.0, 0.0));
}
