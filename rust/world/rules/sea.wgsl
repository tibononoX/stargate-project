//! uses: bound, flow, made/blocks, made/ground, made/inputs, made/sky, seaWaves, winds, world

// The sea and the lakes as light leaves them (rust-plan/13, step 5; the owner, 2026-12-21: "make sea look realistic too (not full water work ye)"): the sky and
// the star off a surface of waves, real ones since 2026-12-30 (seaWaves.wgsl). Each wave is one thing at three sizes, after Bruneton, Neyret and Holzschuch 2010 (without their moved mesh): wider than
// a pixel it leans the surface there; narrower, its slopes go into how rough the pixel is, which spreads the star's light and lifts the sky it gives back;
// from orbit all of them have, and the star lies on it as wide as Cox and Munk measured it over the wind (1954: a spread of slopes of 0.003 + 0.00512 a
// m/s). The same light at every height: only which half has it changes. Before, a dead calm mirror with one hard spot under 20 km, black where no star was.

// The square its waves come round in, m, and the time, s: each wave a whole number of times in both, so that the eye's place in the square and the clock's
// in the time (`u_seaWaves`) are all a wave needs, wherever and whenever.
const SEA_SIDE_: f32 = 2048.0;
const SEA_TIME_: f32 = 600.0;
// How many sizes of waves are told one by one, half an octave apart from the longest, m; how much of the slopes they hold, the rest too fine at one's feet.
const SEA_WAVES_: i32 = 17;
const SEA_HELD_: f32 = 0.55;
const SEA_LONGEST_: f32 = 90.0;
// Each wave: how many times it comes in the square, along its two ways, and in the time; two of each size, each its own way, up to some 60 degrees off the wind's,
// by the golden ratio (0.7 + 2.1 (fract(0.618034 n + 0.31) - 0.5), n its number): alone, a size's crests ran on in lines as a fingerprint's; two that cross break
// one another into short ones, as a sea's are. As fast as deep water has them, the longer the faster (the square root of 9.81 times its number a metre). Worked out
// again at each pixel they were some 1.5 ms of a frame of sea: `the_waves_told_are_those_of_their_rule` holds them to it.
const SEA_TOLD_: array<vec3f, 34> = array<vec3f, 34>(
  vec3f(22.0, 7.0, 80.0), vec3f(-1.0, 23.0, 79.0),
  vec3f(22.0, 23.0, 93.0), vec3f(32.0, 0.0, 94.0),
  vec3f(13.0, 44.0, 112.0), vec3f(40.0, 21.0, 111.0),
  vec3f(61.0, -20.0, 133.0), vec3f(36.0, 54.0, 133.0),
  vec3f(89.0, 17.0, 158.0), vec3f(8.0, 91.0, 158.0),
  vec3f(100.0, 81.0, 188.0), vec3f(128.0, -16.0, 188.0),
  vec3f(70.0, 168.0, 223.0), vec3f(170.0, 66.0, 224.0),
  vec3f(-26.0, 256.0, 266.0), vec3f(166.0, 197.0, 266.0),
  vec3f(363.0, 24.0, 316.0), vec3f(74.0, 356.0, 316.0),
  vec3f(436.0, 275.0, 376.0), vec3f(500.0, -122.0, 376.0),
  vec3f(357.0, 635.0, 447.0), vec3f(704.0, 185.0, 447.0),
  vec3f(17.0, 1030.0, 532.0), vec3f(752.0, 703.0, 532.0),
  vec3f(1455.0, -73.0, 632.0), vec3f(462.0, 1381.0, 632.0),
  vec3f(1858.0, 888.0, 752.0), vec3f(-354.0, 2029.0, 752.0),
  vec3f(1715.0, 2355.0, 894.0), vec3f(2885.0, 404.0, 894.0),
  vec3f(549.0, 4082.0, 1063.0), vec3f(3316.0, 2443.0, 1063.0),
  vec3f(5744.0, -969.0, 1264.0), vec3f(2481.0, 5270.0, 1264.0));

// The wind over it, m/s, as the Earth's air would push: the one wind (winds.wgsl), in its season; on a world not told it, by the Earth's belts; a lake's is what its
// shores let through, by how wide it is. A storm's is over it as far as it may blow the same as at the eye (rust-plan/28, WA6).
const STORM_FAR_: vec2f = vec2f(100000.0, 300000.0);
fn seaWind_(d: vec3f, lake: f32) -> f32 {
  let at: vec3f = fr.u_toMap * d;
  let lat: f32 = abs(at.y);
  var wind: f32 = 6.0 + 4.0 * smoothstep(0.5, 0.75, lat) - 2.0 * (1.0 - smoothstep(0.05, 0.2, lat));
  if (world_.windBelts_.z != 0.0) {
    let always: vec4f = windOver(at, 0.0, fr.u_light.x);
    wind = length(always.w * always.xyz + (1.0 - smoothstep(STORM_FAR_.x, STORM_FAR_.y, length(v_rel))) * seaTold_.storm.xyz);
  }
  if (seaTold_.world.x == 0.0) {
    return wind * mix(1.0, 0.45, lake);
  }
  return wind * seaTold_.world.y * mix(1.0, seaTold_.world.z, lake);
}

// How the water lies there: how it leans, and the spread of what leans in it too fine to see; how much of it is white, and how thick; the spread its wind makes in all.
// How far its waves moved the place `v_rel` is told of, m along its chart: nought but on its moved top (pass/water.wgsl).
var<private> seaShift_: vec2f = vec2f(0.0);
struct SeaMet_ { waves: vec3f, foam: vec2f, spread: f32 }
fn seaMet_(d: vec3f, look: vec3f, px: f32, lake: f32) -> SeaMet_ {
  let wind: f32 = seaWind_(d, lake);
  let spread: f32 = 0.003 + 0.00512 * wind;
  // (A river's own, flow.wgsl; as it comes to rest in a lake or by its bank the one turns into the other.)
  let p: vec2f = fr.u_seaWaves.xy + v_rel.xz;
  let runs: f32 = smoothstep(FLOWS_LEAST_, 0.15, length(flow_));
  var waves: vec3f = vec3f(0.0);
  var foam: vec2f = vec2f(0.0);
  if (runs < 1.0) {
    let sea: SeaWaves_ = wavesAt(v_rel.xz - seaShift_, look, px, spread, lake, seaWhite_(wind) / max(seaTold_.white.w, 1e-6));
    waves = vec3f(sea.lean, sea.left);
    foam = vec2f((1.0 - runs) * sea.white, sea.thick);
  }
  if (runs > 0.0) {
    waves = mix(waves, flowWaves_(p, look, px, spread, max(pieceWater_.x, 0.0)), runs);
  }
  return SeaMet_(waves, foam, spread);
}

// What the water gives back over its own light c, so much of the pixel water; sun, direct: the way to the light there and its light; ambient: the sky's.
fn seaWaved(c: vec3f, much: f32, d: vec3f, look: vec3f, sun: vec3f, px: f32, lake: f32, ambient: vec3f, direct: vec3f) -> vec3f {
  return seaBack_(c, much, seaMet_(d, look, px, lake), look, sun, px, ambient, direct);
}
fn seaBack_(c: vec3f, much: f32, met: SeaMet_, look: vec3f, sun: vec3f, px: f32, ambient: vec3f, direct: vec3f) -> vec3f {
  let waves: vec3f = met.waves;
  let foam: vec2f = met.foam;
  let spread: f32 = met.spread;
  let rough: f32 = sqrt(waves.z);
  // (Of the slopes too fine to see, those that face the eye show the most: a little over a long view down, as far as they go at a grazing one.)
  let flat_: f32 = length(look.xz);
  let faces: f32 = min(0.5 * waves.z * flat_ / max(look.y, 1e-3), 0.8 * rough);
  let lean: vec2f = waves.xy - faces * look.xz / max(flat_, 1e-4);
  let n: vec3f = normalize(vec3f(-lean.x, 1.0, -lean.y));
  // (Schlick's share, as a rough sea has it on the whole: Bruneton's fit.)
  let off: f32 = 1.0 - clamp(dot(n, look), 0.0, 1.0);
  let back: f32 = 0.02 + 0.98 * pow(off, 5.0 * exp(-2.69 * rough)) / (1.0 + 22.7 * pow(rough, 1.5));
  var to: vec3f = reflect(-look, n);
  to.y = max(abs(to.y), 0.02);
  // (The sky that way, as the eye has it: from high up its own is another place's, and the sky over the water there, on the whole, is what lights it.)
  let sky: vec3f = mix(fr.u_skyHdr.y * look_u_skyView(skyAt(normalize(to)), 0.0).xyz, ambient, smoothstep(0.0003, 0.002, fr.u_globe.y));
  var o: vec3f = mix(c, sky, back);
  // (Down to the last of its disc over the sea's edge, whose light `direct` still has; so low, most waves lie in the shade of others: it goes by degrees, never cut along a line, ticket 228.)
  let last: f32 = smoothstep(-0.005, 0.03, sun.y);
  if (last > 0.0) {
    // (The slope that throws the star's light at the eye, off those that lean the pixel: as much of it as there is.)
    let half_: vec3f = normalize(look + sun);
    // (Wave by wave its light was all there or none of it, and dark lines like cracks ran over the star's path: some of how they lean is told as roughness, more the more of them a pixel shows.)
    let told: f32 = mix(0.9, 0.6, smoothstep(0.01, 0.3, px));
    let wide: f32 = waves.z + (1.0 - told * told) * max(spread - waves.z, 0.0);
    let apart: vec2f = half_.xz / max(half_.y, 0.05) + told * waves.xy;
    let up2: f32 = max(half_.y * half_.y, 1e-3);
    let lobe: f32 = exp(-dot(apart, apart) / wide) / (wide * up2 * up2);
    let shown: f32 = 0.02 + 0.98 * pow(1.0 - clamp(dot(look, half_), 0.0, 1.0), 5.0);
    o += last * direct * shown * lobe / (4.0 * max(look.y, 0.1));
  }
  // (Its broken crests over all of that, lit as snow is; what they left behind is thin, the water seen through it.)
  if (foam.x > 0.0) {
    let lit: vec3f = vec3f(0.74, 0.80, 0.81) * (ambient + direct * 0.75 * max(dot(normalize(vec3f(-waves.x, 1.0, -waves.y)), sun), 0.0));
    o = mix(o, lit, foam.x * (0.35 + 0.6 * foam.y));
  }
  // (White water throws all light back every way: no mirror.)
  return mix(c, o, much * (1.0 - 0.9 * white_));
}

// What wet ground gives back over its own light (rust-plan/13, N6: "wet ground darker and glossier"): the thin water on its grains, a share of the sky by its
// slant and the star in it, broad where it is damp, closer where it is soaked. wet: how wet, 0 to 1; n: its finest slope; ambient, direct: what lights it there.
fn wetShine(wet: f32, n: vec3f, look: vec3f, sun: vec3f, ambient: vec3f, direct: vec3f) -> vec3f {
  let sharp: f32 = mix(20.0, 140.0, wet * wet);
  // (Its grains stand out of the water: seen from low over it, less of the sky than off still water.)
  let back: f32 = 0.02 + 0.5 * pow(1.0 - clamp(dot(n, look), 0.0, 1.0), 5.0);
  let half_: vec3f = normalize(look + sun);
  let shown: f32 = 0.02 + 0.98 * pow(1.0 - clamp(dot(look, half_), 0.0, 1.0), 5.0);
  let lobe: f32 = (sharp + 8.0) / 16.0 * pow(max(dot(n, half_), 0.0), sharp);
  return wet * (ambient * back + direct * shown * lobe * max(dot(n, sun), 0.0));
}
