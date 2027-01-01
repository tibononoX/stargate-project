//! uses: bound, cloud_field, cloud_lit, cloud_met, clouded, fromHigh, made/air, made/blocks, made/globe

// The clouds near, marched through (docs/rust-weather-plan/07 and 12, weather 5): a quarter of the window's size, each point one ray of its four, another each frame
// (pass/cloudKept.wgsl puts them together). Told of each: its light and what it lets through; how far off its clouds are and how far it went, km.
struct Marched_ { @location(0) light: vec4f, @location(1) far: vec4f }

const STEPS_: i32 = 96;
// How far a ray's lights are looked for towards a sun, km: each step longer than the one before.
const TOWARDS_: array<f32, 7> = array<f32, 7>(0.07, 0.16, 0.36, 0.8, 1.8, 4.5, 11.0);

// Sent so much more ahead, or back, than all round (Henyey and Greenstein, all round being 1).
fn ahead_(g: f32, c: f32) -> f32 {
  let d: f32 = 1.0 + g * g - 2.0 * g * c;
  return (1.0 - g * g) / (d * sqrt(d));
}
// How much of a sun's light shows on them, so deep in them from it: what comes straight, brighter towards it, then what has been sent round once and many times, which goes deeper.
fn lightAt_(deep: f32, c: f32) -> f32 {
  let once: f32 = 0.35 * min(ahead_(0.72, c), 9.0) + 0.65 * ahead_(-0.15, c);
  return 0.34 * exp(-deep) * once + 0.27 * exp(-0.28 * deep) * (0.7 + 0.3 * ahead_(0.35, c)) + 0.22 / (1.0 + 0.11 * deep);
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
// How deep it is towards the first sun from there: near by, the heaps; farther, the masses alone. (Always at the middle of its steps: moved by the ray's dice it was the most of the noise.)
fn towardsSun_(at: vec3f, sun: vec3f, px: f32) -> f32 {
  var deep: f32 = 0.0;
  var far: f32 = 0.0;
  let highest: f32 = max(clouded_.tops.w, clouded_.tops.z) * 0.001 + 0.4;
  for (var k: i32 = 0; k < 7; k++) {
    let long_: f32 = TOWARDS_[k];
    let q: vec3f = at + sun * (far + 0.5 * long_);
    far += long_;
    let r: f32 = length(q);
    // (Over them all: a high sun's way ends soon, a low one's goes through the storms some 18 km off.)
    if (r - R_KM_ > highest) { break; }
    let f: Field_ = fieldOf_(columnOver_(q / r, r - R_KM_, false), r - R_KM_);
    // (So far off, storms alone: a small cloud met there is not as wide as the step is long, and every low one was dark at sunset.)
    if (k > 4 && f.swells <= 0.0) { continue; }
    if (k < 3) { deep += heapAt_(f, q, max(px, 0.3 * long_), long_) * long_; } else { deep += massAt_(f, long_) * long_; }
    if (deep * clouded_.thick > 90.0) { break; }
  }
  return deep * clouded_.thick;
}
// The ice high over them, a layer so deep, km: where the ray goes into it and where out, as far as it goes (none: the second is not the greater).
const ICE_: f32 = 1.5;
fn iceOn_(w: Way_, e: f32, end: f32) -> vec2f {
  let low: f32 = clouded_.tops.z * 0.001 - 0.5 * ICE_;
  let foot: vec2f = meetsFrom_(w.eye, w.up, w.to, low / R_KM_) * R_KM_;
  let head: vec2f = meetsFrom_(w.eye, w.up, w.to, (low + ICE_) / R_KM_) * R_KM_;
  if (e < low) { return vec2f(foot.y, min(head.y, end)); }
  if (head.x > head.y) { return vec2f(1.0, 0.0); }
  let falls: bool = foot.x <= foot.y && foot.x > 0.0;
  return vec2f(max(head.x, 0.0), min(select(head.y, foot.x, falls), end));
}
// What the ice sends (all of it, were it whole) and, whole, lets through along the ray; how far of it is taken, to where it goes, how long that is, km.
var<private> ice_: vec4f;
var<private> iceDone_: f32;
var<private> iceEnd_: f32;
var<private> iceLong_: f32;
// How much of it there is half way in it, and where the ray is.
var<private> iceMid_: f32;
var<private> iceThere_: f32;
// Its light and what it lets through were it whole, asked at one place in it, the ray so `long_` in it, km.
fn iceAt_(s: f32, long_: f32, towards: f32, px: f32) -> vec4f {
  let q: vec3f = normalize(eye_ + to_ * s);
  let on: vec3f = fr.u_toMap * q;
  iceMid_ = columnOver_(on, 0.0, true).deep.w;
  // (Drawn out into strands along the wind up there: asked in a row along it, for a shape stretched by a wind that turns would slide.)
  let along_: vec3f = columnsHeld_.leans.xyz / max(length(columnsHeld_.leans.xyz), 1e-9);
  let p: vec3f = on * (R_KM_ + clouded_.tops.z * 0.001) - columnsHeld_.slid.xyz;
  var strands: f32 = 0.0;
  for (var k: i32 = -2; k <= 2; k++) { strands += 0.2 * shape_(p + along_ * (f32(k) * 1.7), 17.67, max(px, 0.1)).x; }
  let whole: f32 = 2.2 * clouded_.thick * mix(0.12, 1.25, smoothstep(0.28, 0.72, strands));
  let deep: f32 = whole * min(long_ / ICE_, 2.5);
  let up: f32 = clouded_.tops.z / world_.R_;
  let mu: f32 = dot(on, fr.u_toMap * fr.u_sunAt);
  let star: vec3f = fr.u_star * (fr.u_eye / 3.1415927);
  var sky: vec3f = star * fr.u_skyShows * skyLightAt(up, mu) + fr.u_night * (fr.u_eye / 3.1415927);
  let sun: vec3f = warm_(star * fr.u_sunShows * sunOnLand(up, mu), evening_(mu, 0.0), towards);
  let others: vec3f = beside_(q, mu, up, &sky);
  // (Under it, faint where one looks along it: it ended in a line across the sky.)
  let along: f32 = dot(q, to_);
  let under: f32 = clamp(clouded_.tops.z * 0.001 - 0.5 * ICE_ - clouded_.begins.w * 0.001, 0.0, 1.0);
  let left: f32 = 1.0 - (1.0 - exp(-0.55 * deep)) * mix(1.0, smoothstep(0.0, 0.16, along), under * step(0.0, along));
  // (From over it, what it sends back; from under it, what comes through, less the lower the sun and the thicker it is, most of it round the sun.)
  // (In it, the one goes over into the other by degrees: there is light all round.)
  let in_: f32 = 1.0 - smoothstep(0.5 * ICE_, 0.5 * ICE_ + 0.4, abs(clouded_.begins.w - clouded_.tops.z) * 0.001);
  let over: f32 = smoothstep(1.0, -1.0, along / mix(0.02, 0.6, in_));
  let upright: f32 = 0.5 * whole * iceMid_;
  let shows: f32 = mix((0.2 + 0.13 * min(ahead_(0.6, towards), 9.0)) * mix(0.5, 1.5, smoothstep(0.0, 0.35, mu)) / (1.0 + 0.3 * upright / max(mu, 0.12)), 0.72, over);
  return vec4f((1.0 - left) * (sun * shows + 0.6 * others + 0.8 * sky), left);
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
// The lights there, before they go into the clouds: the first sun's, the sky's, all the others'; how high the sun is, by its sine. Asked again only so much higher or lower, km: they are
// the dearest thing a step has, and change by the kilometre.
struct Lights_ { direct: vec3f, mu: f32, sky: vec3f, high: f32, others: vec3f }
const AGAIN_: f32 = 0.5;
fn lightsAt_(on: vec3f, high: f32, towards: f32) -> Lights_ {
  let up: f32 = max(high, 0.0) / R_KM_;
  let d: vec3f = on * fr.u_toMap;
  let mu: f32 = dot(d, fr.u_sunAt);
  let star: vec3f = fr.u_star * (fr.u_eye / 3.1415927);
  var sky: vec3f = star * fr.u_skyShows * skyLightAt(up, mu) + fr.u_night * (fr.u_eye / 3.1415927) + northernOn_(d) * (fr.u_eye / 3.1415927);
  var direct: vec3f = star * fr.u_sunShows * sunOnLand(up, mu);
  mistVeil(high * 1000.0 + fr.u_land.x, &direct, &sky, mu);
  let others: vec3f = beside_(d, mu, up, &sky);
  // (Under the ice the sun is dimmer, and the sky whiter by some of what it took.)
  // (By degrees through its depth, or a tower had a line across it there.)
  let beneath: f32 = 1.0 - smoothstep(-0.5 * ICE_, 0.5 * ICE_, high - clouded_.tops.z * 0.001);
  if (beneath > 0.0) {
    let ice: f32 = columnOver_(on, 0.0, false).deep.w * 2.2 * clouded_.thick;
    // (A low sun's light went through it hundreds of km off, not here.)
    let left: f32 = mix(1.0, 1.0 / (1.0 + 0.3 * ice / max(mu, 0.15)), smoothstep(0.03, 0.35, mu) * beneath);
    sky += 0.35 * (1.0 - left) * max(mu, 0.0) * direct;
    direct *= left;
  }
  return Lights_(warm_(direct, evening_(mu, 0.0), towards), mu, sky, high, others);
}
// The light a place in them sends to the eye: `f` the cloud there, so far `into` it, `much` how much of the place the low ones cover, `px` how wide a
// pixel is there, km.
fn sends_(l: Lights_, f: Field_, much: f32, into: f32, at: vec3f, sun: vec3f, towards: f32, px: f32) -> vec3f {
  var light: vec3f = vec3f(0.0);
  if (max(l.direct.x, max(l.direct.y, l.direct.z)) > 0.0) {
    // (What has gone deep has lost its hue to all it met: a low sun's gold, dimmed as it was, was mud under a deck.)
    let deep: f32 = towardsSun_(at, sun, px);
    let grey: vec3f = dot(l.direct, vec3f(0.3, 0.6, 0.1)) * vec3f(0.93, 0.98, 1.1);
    light = mix(l.direct, grey, 0.75 * smoothstep(1.5, 12.0, deep)) * lightAt_(deep, towards);
  }
  // (The sky's: all of it on their heads, less down in them and in the hollows between their heaps; what comes back from under them: a little from the land, a third of it, on a tower, from the deck it stands in.)
  let hollow: f32 = 1.0 - 0.55 * smoothstep(-0.05, 0.05 + 0.6 * (f.swells + f.heaps), f.into - into);
  let open: f32 = mix(0.38, 1.0, f.up * f.up) * (1.0 - 0.4 * smoothstep(0.0, 0.5, into)) * hollow;
  let back: vec3f = mix(FROM_LAND_, 0.35, much * smoothstep(0.1, 0.4, f.up) * smoothstep(0.4, 0.8, f.swells)) * (1.0 - 0.75 * f.up) * hollow * (max(l.mu, 0.0) * l.direct + l.sky);
  return light + open * (0.75 * l.sky + 0.45 * l.others) + back;
}
// The ice up to so far along the ray taken, by how much of it lies there. (Met whole at one place, by each ray's dice, it lay before a storm that stands in it for some rays and
// behind it for others: rows of dots.)
fn iceTo_(s: f32, light: ptr<function, vec3f>, far: ptr<function, vec2f>, left: ptr<function, f32>) {
  let to: f32 = min(s, iceEnd_);
  if (to <= iceDone_) { return; }
  let took: f32 = *left * (1.0 - pow(max(ice_.w, 1e-6), iceThere_ * (to - iceDone_) / iceLong_));
  *light += took * ice_.xyz;
  *far += took * vec2f(0.5 * (iceDone_ + to), 1.0);
  *left -= took;
  iceDone_ = to;
}
// The field so far along the ray, and how far in it that is.
struct Met_ { f: Field_, much: f32, into: f32, p: vec3f, on: vec3f, high: f32 }
fn metAt_(s: f32, px: f32) -> Met_ {
  let q: vec3f = eye_ + to_ * s;
  let on: vec3f = fr.u_toMap * (q / length(q));
  let high: f32 = highAt_(s);
  let p: vec3f = on * (R_KM_ + high);
  let c: Column_ = columnOver_(on, high, true);
  // (The ice by what there is here: by what lies half way along it, a storm's own lay over the clear air before the storm, a bright band across its shade. Far off, where the steps
  // are longer than its patches, by that. None round a storm's head, whose cap it is there: as that cap thickens, or a
  // weak shower, which has none, stood under a hole in the ice.)
  iceThere_ = mix(c.deep.w * (1.0 - smoothstep(-0.4, -0.05, c.deep.z) * smoothstep(0.1, 0.35, c.deep.w)), iceMid_, smoothstep(12.0, 40.0, s));
  let f: Field_ = fieldOf_(c, high);
  // (So far out that its heaps do not reach there: they are not asked.)
  var into: f32 = f.into + SWELLS_OUT_ * f.swells + f.heaps + f.torn;
  if (into > 0.0) { into = cloudIn_(f, p, px * s); } else { into -= f.torn; }
  return Met_(f, c.much, into, p, on, high);
}

@fragment
fn pixels(@builtin(position) px: vec4f, @location(0) window: vec2f) -> Marched_ {
  // (Which of its four rays: a pixel of the window's own, the first of its four.)
  let turn: vec2i = vec2i(i32(clouded_.march.z) & 1, i32(clouded_.march.z) >> 1u);
  let at: vec2i = 4 * vec2i(px.xy) + 2 * turn;
  let deep: f32 = textureLoad(u_onceDepth, min(at, vec2i(textureDimensions(u_onceDepth)) - 1), 0);
  // (Moved within its point each time it is sent: else a far cloud's edge is stairs.)
  let aside: vec2f = 2.0 * fract(vec2f(0.75487767, 0.56984029) * clouded_.march.w) - 1.0;
  let w: Way_ = wayAt_(window + (0.5 * vec2f(turn) - 0.375 + 0.25 * aside) * vec2f(dpdx(window).x, dpdy(window).y), deep);
  R_KM_ = world_.R_ * 0.001;
  eye_ = w.o * R_KM_;
  to_ = w.to;
  let dice: f32 = fract(52.9829189 * fract(dot(vec2f(at / 2), vec2f(0.06711056, 0.00583715))) + 0.61803399 * clouded_.march.w);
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
  let ice: vec2f = iceOn_(w, e, min(ends, reach));
  let icy: f32 = ice.y - ice.x;
  iceDone_ = ice.x;
  iceEnd_ = ice.x;
  if (icy > 0.0) {
    let long_: f32 = min(icy, 25.0);
    ice_ = iceAt_(ice.x + 0.5 * long_, icy, towards, 1.5 * w.pixel / R_KM_ * ice.x);
    ice_ = vec4f(ice_.xyz / max(1.0 - ice_.w, 1e-5), mix(ice_.w, 1.0, smoothstep(0.75 * reach, reach, ice.x)));
    iceThere_ = iceMid_;
    iceEnd_ = ice.x + long_;
    iceLong_ = long_;
  }
  var light: vec3f = vec3f(0.0);
  var left: f32 = 1.0;
  var far: vec2f = vec2f(0.0);
  s += dice * fine_(s);
  let px_: f32 = 1.5 * w.pixel / R_KM_;
  let sun: vec3f = fr.u_toMap * fr.u_sunAt;
  var lights: Lights_ = Lights_(vec3f(0.0), 0.0, vec3f(0.0), -1e6, vec3f(0.0));
  // (How long the last step outside was, and the next inside: 0, outside.)
  var last: f32 = 0.0;
  var inside: f32 = 0.0;
  for (var k: i32 = 0; k < STEPS_ + fr.u_zero; k++) {
    if (s >= end || left < 0.01) { break; }
    let m: Met_ = metAt_(s, px_);
    let thick: f32 = thickIn_(m.f, m.into) * clouded_.thick * (1.0 - smoothstep(0.75 * reach, reach, s));
    if (thick < 0.02) {
      iceTo_(s, &light, &far, &left);
      // (Out of them: as far as the nearest is, a little less for it is not quite a distance.)
      // (Never less than so much of a fine step, more the more it has taken: one that goes along their tops ran out of them, and showed the sea through a deck. The first ones short, or
      // a thin plate far off, a storm's cap or a small cloud's edge, lay between two of them for one ray and not for the next: combs of fine lines. And by the ray's dice, for one that nears a cloud
      // has lost where it began: its last steps fell alike in every frame.)
      let k_: f32 = f32(k);
      // (Within reach of its heaps, half as far: their sides are steeper than they are far.)
      let far_: f32 = -(m.into + m.f.torn);
      last = clamp(select(0.75, 0.5, m.f.into + SWELLS_OUT_ * m.f.swells + m.f.heaps + m.f.torn > 0.0) * far_, fine_(s) * (0.35 + 0.0012 * k_ * k_) * (0.6 + 0.8 * dice), 0.2 * s + 1.0);
      s += last;
      inside = 0.0;
      continue;
    }
    if (inside == 0.0) {
      // (Just met: back to where it begins, by halves, so that its outside is lit and not what lies a long step in; then by steps that grow as it hides more.)
      var out_: f32 = s - last;
      // (Until it is that near: stopped at the fourth, a storm's wall met after a long step stood in shelves round the eye.)
      for (var h: i32 = 0; h < 9 && s - out_ > 0.012 + 0.5 * px_ * s; h++) {
        let half_: f32 = 0.5 * (out_ + s);
        if (metAt_(half_, px_).into > 0.0) { s = half_; } else { out_ = half_; }
      }
      inside = 0.55 / (m.f.thick * clouded_.thick);
      s += dice * inside;
      last = 0.0;
      continue;
    }
    iceTo_(s, &light, &far, &left);
    if (abs(m.high - lights.high) > AGAIN_) { lights = lightsAt_(m.on, m.high, towards); }
    let took: f32 = left * (1.0 - exp(-thick * inside));
    light += took * sends_(lights, m.f, m.much, m.into, m.p, sun, towards, px_ * s);
    far += took * vec2f(s, 1.0);
    left -= took;
    s += inside;
    inside = min(1.5 * inside, 0.05 + 0.02 * s);
  }
  iceTo_(1e9, &light, &far, &left);
  // (A ray all but filled is full: what is left of it would show the land as a faint picture on a white cloud.)
  let full: f32 = min((1.0 - left) / 0.985, 1.0);
  return Marched_(vec4f(light * full / max(1.0 - left, 1e-4), 1.0 - full), vec4f(select(0.0, far.x / max(far.y, 1e-6), far.y > 1e-4), ends, 0.0, 0.0));
}
