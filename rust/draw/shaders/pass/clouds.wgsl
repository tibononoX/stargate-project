//! uses: bound, cloud_met, clouded, fromHigh, made/air, made/airFar, made/blocks, made/globe

// A world's clouds, laid over the finished land by its depth, with their shade on it: draw/src/clouds.rs. From high up, and from under them as one flat sheet: a
// stand-in till they have a thickness of their own (docs/rust-weather-plan/12-phases.md, weather 5).
// The land's share of the light under them that comes back up to their undersides.
const FROM_LAND_: f32 = 0.12;
// A low sun on their undersides: how much of its light they show, till which height of it (its sine), and how much deeper its colour is on them than it comes to them (its
// blue most, its green a little: orange; all alike, it went coral red). The last two as the land has them (world/src/sky/light.rs `under_clouds`).
const LIT_: f32 = 0.3;
const LOW_SUN_: f32 = 0.3;
const DEEPER_: vec3f = vec3f(0.0, 0.3, 1.4);
// Seen from under them they are lost in the air so far off, km: the sky's own colour there, not one of theirs.
const LOST_: vec2f = vec2f(50.0, 200.0);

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

// What the pass before told at half the size (pass/cloudCast.wgsl), for this pixel: their shade on what stands there; how high the tops stand towards the sun, km. Of the four
// points round it, those as far off as it is; where none is, at an edge, its shade is worked out here.
@group(3) @binding(170) var u_cloudCast: texture_2d<f32>;
fn castAt_(at: vec2i, w: Way_, deep: f32, sun: vec3f) -> vec2f {
  let lands: bool = deep > 0.0;
  let asks: bool = lands && clouded_.rests.y > 0.0;
  let far: f32 = log2(w.land * world_.R_);
  let first: vec2i = at / 2;
  let odd: vec2f = 0.5 * vec2f(at - 2 * first);
  let last: vec2i = vec2i(textureDimensions(u_cloudCast)) - 1;
  var shade: vec2f = vec2f(0.0);
  var stands: vec2f = vec2f(0.0);
  for (var k: i32 = 0; k < 4; k++) {
    let on: vec2i = vec2i(k & 1, k >> 1u);
    let by: vec2f = select(1.0 - odd, odd, on == vec2i(1));
    let much: f32 = by.x * by.y;
    if (much <= 0.0) { continue; }
    let c: vec4f = textureLoad(u_cloudCast, min(first + on, last), 0);
    // (Within a tenth as far: the logarithm of it.)
    if (asks && c.z > -90.0 && abs(c.z - far) < 0.14) { shade += much * vec2f(c.x, 1.0); }
    if (c.w > 0.5) { stands += much * vec2f(c.y, 1.0); }
  }
  var lent_: vec2f = vec2f(1.0, stands.x / max(stands.y, 1e-4));
  if (asks) {
    if (shade.y > 0.2) { lent_.x = shade.x / shade.y; } else { lent_.x = shadeOn_(w.o, w.to, w.land, w.pixel, sun); }
  }
  return lent_;
}

@fragment
fn pixels(@builtin(position) px: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  let deep: f32 = textureLoad(u_onceDepth, vec2i(px.xy), 0);
  let w: Way_ = wayAt_(window, deep);
  let way: vec3f = w.way; let to: vec3f = w.to; let o: vec3f = w.o; let off: f32 = w.off; let land: f32 = w.land;
  let high: f32 = clouded_.rests.x;
  let under: bool = w.under; let sees: bool = w.sees; let above: f32 = w.above; let may: f32 = w.may;
  let sun: vec3f = fr.u_toMap * fr.u_sunAt;

  let lent_: vec2f = castAt_(vec2i(px.xy), w, deep, sun);
  let shade: f32 = lent_.x;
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
  let wide: f32 = wideAt_(w, d);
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
    let along: f32 = length(sun - on * mu);
    let step_: f32 = aheadBy_(wide);
    let sides: f32 = sidesAt_(wide);
    var lit: f32 = max(mu, 0.0);
    if (sides > 0.0 && any > 0.02 && along > 1e-3 && mu > -0.1) {
      let stands: f32 = lent_.y;
      // (Never a wall: a tower's foot in a deck stood as a raised plate, a line of light round it.)
      let rise: f32 = 0.6 * (stands - c.stands) / (step_ + 1.5 * abs(stands - c.stands));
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
