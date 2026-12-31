//! uses: bound, clouded, fromHigh, made/air, made/airFar, made/blocks, made/globe

// A world's clouds, laid over the finished land by its depth, with their shade on it: draw/src/clouds.rs. From high up, and from under them as one flat sheet: a
// stand-in till they have a thickness of their own (docs/rust-weather-plan/12-phases.md, weather 5).
const SO_NEAR_: f32 = 0.05;
// The land's share of the light under them that comes back up to their undersides.
const FROM_LAND_: f32 = 0.12;
// How much of the light on the land a thick cloud over its sun takes, seen from near.
const SHADED_: f32 = 0.55;
// A land that rises through their sheet, seen from far over them: they thin out over it till it stands so far above them, m, and their shade on it from so far under them.
// Cut off at the sheet, each range had a dark ragged line round it, its own bare slopes under its snow.
const THINS_: f32 = 3500.0;
const FAR_OVER_: vec2f = vec2f(5000.0, 60000.0);
const PALES_: f32 = 3000.0;
// A low sun on their undersides: how much of its light they show, till which height of it (its sine), and how much deeper its colour is on them than it comes to them (its
// blue most, its green a little: orange; all alike, it went coral red). The last two as the land has them (world/src/sky/light.rs `under_clouds`).
const LIT_: f32 = 0.3;
const LOW_SUN_: f32 = 0.3;
const DEEPER_: vec3f = vec3f(0.0, 0.3, 1.4);
// Seen from under them they are lost in the air so far off, km: the sky's own colour there, not one of theirs.
const LOST_: vec2f = vec2f(50.0, 200.0);

// `meets` (made/globe) from an eye so high, in radii: on foot the frame does not tell it.
fn meetsFrom_(e: f32, up: vec3f, to: vec3f, high: f32) -> vec2f {
  let r: f32 = 1.0 + e;
  let b: f32 = r * dot(up, to);
  let c: f32 = (e - high) * (r + 1.0 + high);
  let s2: f32 = b * b - c;
  if (s2 < 0.0) { return vec2f(1.0, -1.0); }
  let s: f32 = sqrt(s2);
  let q: f32 = select(-b + s, -b - s, b > 0.0);
  // (Straight along the ball the eye is on: here, not nowhere.)
  if (abs(q) < 1e-12) { return vec2f(0.0); }
  return select(vec2f(c / q, q), vec2f(q, c / q), b > 0.0);
}
// The air before a place so far off, in radii: the far air's picture, or its own sum.
fn airBefore_(way: vec3f, to: vec3f, o: vec3f, off: f32, high: f32, through: ptr<function, vec3f>, air: ptr<function, vec3f>) {
  if (fr.u_farAir.w > 0.5) {
    airToSeen(way, off * world_.R_, high, through, air);
    return;
  }
  // (Its steps closer together where its air is thick: at the eye under them, at their end from over them.)
  let e: f32 = clouded_.begins.w / world_.R_;
  let into: f32 = max(0.0, meetsFrom_(e, fr.u_frame[1], to, fr.u_airs.z).x);
  airLight(o, to, select(0.0, min(into, off), e > fr.u_airs.z), off, 8, select(-1.7, 2.0, clouded_.begins.w < clouded_.rests.x), through, air);
}
// Their shade on what stands so far off, in radii (nought: nothing does), where the light that reaches it came through them: beside it as the sun is low.
fn shadeOn_(o: vec3f, to: vec3f, land: f32, pixel: f32, sun: vec3f) -> f32 {
  if (land <= 0.0 || clouded_.rests.y <= 0.0) { return 1.0; }
  let there: vec3f = o + to * land;
  let far: f32 = length(there);
  let below: vec3f = fr.u_toMap * (there / far);
  let mu: f32 = dot(below, sun);
  let rise: f32 = clouded_.rests.x / world_.R_ - (far - 1.0);
  if (mu <= -0.05 || rise <= 0.0) { return 1.0; }
  let aside: vec3f = (sun - below * mu) / max(mu, 0.12) * rise;
  let wide: f32 = max(pixel * land, 0.06);
  let c: Cloud_ = cloudAt_(normalize(below + aside), wide, false, true);
  // (What the sky and the clouds' own sides light of it stays, more of it the lower the sun. From near, a cloud over the sun takes its light whole, however thin it looks from
  // far off: under a deck the land has some half of its light, and a shadow's edge is seen.)
  let far_: f32 = 0.6 * (1.0 - letThrough_(c, max(mu, 0.05)));
  let near_: f32 = SHADED_ * anyOf_(c) * (1.0 - exp(-0.35 * thickHere_(c)));
  // (Of a sun that is hidden, none: what is left of its light comes from all round.)
  return 1.0 - mix(near_, far_, smoothstep(0.3, 1.5, wide)) * smoothstep(-0.05, 0.12, mu) * min(fr.u_sunShows, 1.0) * clouded_.rests.y * smoothstep(0.0, PALES_, rise * world_.R_);
}

// How low a sun or a moon stands over them, 0 to 1, by its height's sine. (Not from far off: a world's evening edge is as its light is.)
fn evening_(mu: f32, wide: f32) -> f32 { return (1.0 - smoothstep(0.0, LOW_SUN_, mu)) * (1.0 - smoothstep(1.5, 4.0, wide)); }
// Its light on them as they show it. (Gold round it, deeper away from it; little of it while it is still some way up, or they were mustard.)
fn warm_(light: vec3f, evening: f32, towards: f32) -> vec3f {
  let deeper: vec3f = DEEPER_ * evening * evening * (1.0 - 0.6 * pow(max(towards, 0.0), 6.0));
  return light * pow(max(light / max(max(light.x, max(light.y, light.z)), 1e-9), vec3f(1e-6)), deeper);
}
// Another sun's or a moon's light there, and what it gives their sky, as the land has them (made/globe `starLitAt`).
fn bodyOn_(m: i32, mu: f32, up: f32, sky: ptr<function, vec3f>) -> vec3f {
  let its: vec3f = fr.u_star * (fr.u_eye / 3.1415927) * fr.u_bodyLight[m].xyz;
  var light: vec3f = its * sunOnLand(up, mu);
  *sky += its * skyLightAt(up, mu);
  mistVeil(up * world_.R_ + fr.u_land.x, &light, sky, mu);
  return light;
}

// A sun's or a moon's light seen from under them, the way `to`, `towards` how near that way it stands (a cosine): what comes down through them, spread, a thin one paler and a thick
// one greyer, by slow degrees: as much brighter as it truly is, a thin edge drew a pale line round every dark middle. A thin one brighter yet towards it; the last of a low one lights
// them from beneath; and what the land sends back up.
fn throughOf_(towards: f32, mu: f32, evening: f32, thick: f32, any: f32, light: vec3f) -> vec3f {
  let grey: f32 = smoothstep(0.0, 1.0, log2(1.0 + thick) / 7.5);
  let near: f32 = max(towards, 0.0);
  let ahead: f32 = 1.0 + 2.0 * pow(near, 12.0) * exp(-0.1 * thick);
  // (Thin ones glow, thick ones are darker embers; and the sky's blue on them gives way, or they were peach.)
  let low: f32 = LIT_ * evening * smoothstep(0.0, 6.0, thick) * mix(1.3, 0.35, grey) * (0.7 + 0.6 * near);
  return (mix(0.5, 0.3, grey) * max(mu, 0.0) * ahead + low) * warm_(light, evening, towards) + FROM_LAND_ * (1.0 - 0.5 * any) * max(mu, 0.0) * light;
}
// The sky's light so seen.
fn skyThrough_(evening: f32, thick: f32, any: f32, ambient: vec3f) -> vec3f {
  let grey: f32 = smoothstep(0.0, 1.0, log2(1.0 + thick) / 7.5);
  return (mix(0.7, 0.4, grey) * (1.0 - 0.4 * evening) + FROM_LAND_ * (1.0 - 0.5 * any)) * ambient;
}
// What so thick a cloud gives back of a light from over it, `lit` how squarely it falls there. (By a low sun's own slant a thin edge gives back as much as a thick middle: they were plates
// with rims. So as by a higher one's.)
fn backOf_(thick: f32, mu: f32, evening: f32, lit: f32) -> f32 { return sentBack_(thick, clamp(mix(mu, 0.7, evening), 0.05, 1.0)) * lit; }

// The light of all but the first sun, whose height's sine is `mu` there, as clouds so thick show it to the way `to`; what they give their sky, added to it. Each sun and moon by itself,
// at its own height: told as the land is, by the strongest alone, they lost a moon's light where the last of the sun's fell under it, along a straight line across the dusk, and had
// none of it at all past there (ticket 227).
fn othersOn_(d: vec3f, to: vec3f, mu: f32, up: f32, wide: f32, c: Cloud_, under: bool, sky: ptr<function, vec3f>) -> vec3f {
  let any: f32 = anyOf_(c);
  let thick: f32 = thickHere_(c);
  var others: vec3f = vec3f(0.0);
  for (var m: i32 = 0; m < 6; m++) {
    if (fr.u_bodyLight[m].w <= 0.0) { break; }
    // (By day only the bright: a second sun, a lit giant.)
    if (fr.u_bodyLight[m].w < 1.5 && mu >= 0.1) { continue; }
    let its: f32 = dot(d, fr.u_bodyAt[m]);
    if (its <= -0.1 && fr.u_bodyLight[m].w < 1.5) { continue; }
    let light: vec3f = bodyOn_(m, its, up, sky);
    let low: f32 = evening_(its, wide);
    let near: f32 = dot(to, fr.u_bodyAt[m]);
    if (under) {
      others += throughOf_(near, its, low, thick, any, light);
    } else {
      others += backOf_(thick, its, low, max(its, 0.0)) * warm_(light, low, near);
    }
  }
  return others;
}

@fragment
fn pixels(@builtin(position) px: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  let deep: f32 = textureLoad(u_onceDepth, vec2i(px.xy), 0);
  let ray: vec3f = fr.u_way * vec3f(window, 1.0);
  let long_: f32 = length(ray);
  let way: vec3f = vec3f(ray.x, ray.y, -ray.z) / long_;
  let to: vec3f = fr.u_frame * way;
  let up: vec3f = fr.u_frame[1];
  let eye: f32 = clouded_.begins.w / world_.R_;
  let o: vec3f = up * (1.0 + eye);
  let high: f32 = clouded_.rests.x;
  let under: bool = clouded_.begins.w < high;
  let pixel: f32 = length(fr.u_way[1]) * 2.0 / f32(textureDimensions(u_onceDepth).y) * world_.R_ * 0.001;
  let sun: vec3f = fr.u_toMap * fr.u_sunAt;
  // (Where they are met: none before the eye, none behind the land or what stands nearer.)
  let meet: vec2f = meetsFrom_(eye, up, to, high / world_.R_);
  let off: f32 = select(meet.x, meet.y, under);
  var land: f32 = 1e30;
  if (deep > 0.0) { land = SO_NEAR_ / deep * long_ / world_.R_; }
  // (How far that land stands above their sheet, m; how far it may and still have some before it.)
  let above: f32 = select(-1.0, (length(o + to * land) - 1.0) * world_.R_ - high, deep > 0.0);
  let may: f32 = select(THINS_ * smoothstep(FAR_OVER_.x, FAR_OVER_.y, clouded_.begins.w - high), 0.0, under);
  var sees: bool = clouded_.much > 0.0 && meet.x <= meet.y && off > 0.0 && (land >= off || (above > 0.0 && above < may));
  if (sees && under && eye > 0.0) {
    let ground: vec2f = meetsFrom_(eye, up, to, 0.0);
    sees = !(ground.x <= ground.y && ground.x > 0.0);
  }

  let shade: f32 = shadeOn_(o, to, select(0.0, land, deep > 0.0), pixel, sun);
  if (!sees) {
    if (shade > 0.995) { discard; }
    // (What it stands on is dimmed, never the air before it.)
    var through: vec3f;
    var air: vec3f = vec3f(0.0);
    if (land * world_.R_ > 400.0) { airBefore_(way, to, o, land, high, &through, &air); }
    return vec4f(asSeen((1.0 - shade) * fr.u_eye * air), 1.0 - shade);
  }

  let here: vec3f = o + to * off;
  let d: vec3f = normalize(here);
  let slant: f32 = abs(dot(d, to));
  // (How wide a pixel is there, km, along its longer way half counted.)
  let wide: f32 = pixel * off / sqrt(max(slant, 0.05));
  let on: vec3f = fr.u_toMap * d;
  let c: Cloud_ = cloudAt_(on, wide, true, false);
  let any: f32 = anyOf_(c);
  let thick: f32 = thickHere_(c);
  let mu: f32 = dot(on, sun);
  let up_: f32 = max(0.0, high) / world_.R_;
  let star: vec3f = fr.u_star * (fr.u_eye / 3.1415927);
  let evening: f32 = evening_(mu, wide);
  let towards: f32 = dot(to, fr.u_sunAt);
  var ambient: vec3f = star * fr.u_skyShows * skyLightAt(up_, mu) + fr.u_night * (fr.u_eye / 3.1415927) + northernOn_(d) * (fr.u_eye / 3.1415927);
  var direct: vec3f = star * fr.u_sunShows * sunOnLand(up_, mu);
  mistVeil(high + fr.u_land.x, &direct, &ambient, mu);
  let others: vec3f = othersOn_(d, to, mu, up_, wide, c, under, &ambient);

  var much: f32 = clouded_.much;
  if (may > 0.0 && above > 0.0) { much *= 1.0 - smoothstep(0.0, may, above); }
  var cloud: vec3f;
  var hides: f32;
  var left: f32;
  if (under) {
    cloud = throughOf_(towards, mu, evening, thick, any, direct) + others + skyThrough_(evening, thick, any, ambient);
    // (What stands behind them, the sun, a moon, the stars, is seen through the thin of them alone.)
    hides = any * (1.0 - exp(-0.6 * thick)) * clouded_.much * (1.0 - smoothstep(LOST_.x, LOST_.y, off * world_.R_ * 0.001));
    left = 1.0 - hides;
  } else {
    // (Of the land's light, what comes up through them; and what they and bright ground send to and fro between them, for a ground that sends half back.)
    let under_: f32 = letThrough_(c, max(slant, 0.2)) / (1.0 - 0.5 * any * sentBack_(thick, 0.6));
    // (Heaps lit as masses: the side to the sun bright, the other in the sky's light, by how the tops rise towards it.)
    let flat_: vec3f = sun - on * mu;
    let along: f32 = length(flat_);
    let step_: f32 = max(1.6 * wide, 4.0);
    // (Less of it the wider a pixel: from far off a heap's two sides are one.)
    let sides: f32 = 0.4 * (1.0 - smoothstep(1.5, 9.0, wide));
    var lit: f32 = max(mu, 0.0);
    if (sides > 0.0 && any > 0.02 && along > 1e-3 && mu > -0.1) {
      let ahead: Cloud_ = cloudAt_(normalize(on + flat_ / along * step_ / weatherHeld_.hour.z), wide, false, false);
      // (Never a wall: a tower's foot in a deck stood as a raised plate, a line of light round it.)
      let rise: f32 = 0.6 * (ahead.stands - c.stands) / (step_ + 1.5 * abs(ahead.stands - c.stands));
      lit = mix(lit, max(0.0, mu - rise * along) / sqrt(1.0 + rise * rise), sides);
    }
    cloud = 0.97 * (backOf_(thick, mu, evening, lit) * warm_(direct, evening, towards) + others + sentBack_(thick, 0.5) * ambient);
    hides = any * much;
    left = mix(1.0, min(under_, 1.0), much);
  }
  left *= shade;

  var through: vec3f;
  var air: vec3f;
  airBefore_(way, to, o, off, high, &through, &air);
  // (The land under them dimmed, never the air before them.)
  return vec4f(asSeen(hides * cloud * through + (1.0 - left) * fr.u_eye * air), 1.0 - left);
}
