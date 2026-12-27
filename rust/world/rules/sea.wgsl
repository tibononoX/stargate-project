//! uses: bound, flow, made/blocks, made/ground, made/inputs, made/sky, winds, world

// The sea and the lakes as light leaves them (rust-plan/13, step 5; the owner, 2026-12-21: "make sea look realistic too (not full water work ye)"): the sky and
// the star off a surface of waves. Each wave is one thing at three sizes, after Bruneton, Neyret and Holzschuch 2010 (without their moved mesh): wider than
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

// The wind over it, m/s: the one wind (winds.wgsl), in its season; on a world not told it, by the Earth's belts; a lake's is what its shores let through.
fn seaWind_(d: vec3f, lake: f32) -> f32 {
  let at: vec3f = fr.u_toMap * d;
  let lat: f32 = abs(at.y);
  var wind: f32 = 6.0 + 4.0 * smoothstep(0.5, 0.75, lat) - 2.0 * (1.0 - smoothstep(0.05, 0.2, lat));
  if (world_.windBelts_.z != 0.0) {
    wind = windOver(at, 0.0, fr.u_light.x).w;
  }
  return wind * mix(1.0, 0.45, lake);
}

// Two soft fields over the square, -1 to 1, a cell of it 1 / many of its side: how the waves of a size fall behind here and there, and how high they run.
fn groupsAt(p: vec2f, many: i32) -> vec2f {
  let at: vec2f = p * f32(many) / SEA_SIDE_;
  // (Its cell, come round in the square; the next one the first again past the last. No whole number divided: that was 0.8 of the 2.1 ms a frame the waves took at a river's bank.)
  let i: vec2f = floor(at);
  let round_: vec2i = vec2i(i - f32(many) * floor(i / f32(many)));
  let first: vec2i = select(round_, vec2i(0), round_ >= vec2i(many));
  let next: vec2i = select(first + 1, vec2i(0), first + 1 >= vec2i(many));
  let f: vec2f = fract(at);
  let u: vec2f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  var c: array<vec2f, 4>;
  for (var k: i32 = 0; k < 4; k++) {
    c[k] = unpack2x16unorm(mixed(vec3u(u32(select(first.x, next.x, (k & 1) == 1)), u32(select(first.y, next.y, k >= 2)), u32(many))));
  }
  return 2.0 * mix(mix(c[0], c[1], u.x), mix(c[2], c[3], u.x), u.y) - 1.0;
}

// How the surface leans at p, m of the square, along its two ways, and the spread of the slopes left to its roughness: longest, its longest waves for its wind, m; look: the
// way to the eye there; px: a pixel there, m, square to the view.
fn wavesAt(p: vec2f, look: vec3f, px: f32, spread: f32, longest: f32) -> vec3f {
  let along: vec2f = look.xz / max(length(look.xz), 1e-4);
  let share: f32 = 0.5 * SEA_HELD_ * spread / f32(SEA_WAVES_);
  var lean: vec2f = vec2f(0.0);
  var left: f32 = spread;
  var group: vec2f = vec2f(0.0);
  for (var i: i32 = 0; i < SEA_WAVES_; i++) {
    let size: f32 = SEA_LONGEST_ * exp2(-0.5 * f32(i));
    if (px > 0.5 * size) {
      break;
    }
    let risen: f32 = 1.0 - smoothstep(0.8, 1.6, size / longest);
    if (risen <= 0.0) {
      continue;
    }
    // (In groups some three waves wide, one field for four sizes: straight on, their crests crossed in a weave as regular as a cloth's.)
    if (i % 4 == 0 || risen < 1.0) {
      group = groupsAt(p, i32(round(SEA_SIDE_ / (2.0 * size))));
    }
    for (var j: i32 = 0; j < 2; j++) {
      let one_: f32 = f32(2 * i + j);
      let told: vec3f = SEA_TOLD_[2 * i + j];
      let k: vec2f = told.xy * (6.2831853 / SEA_SIDE_);
      // (How much of a wave a pixel is wide, longer along the view as it is seen aslant.)
      let wide: f32 = px * length(vec2f(k.x * along.y - k.y * along.x, dot(k, along) / max(look.y, 0.01)));
      let keep: f32 = risen * (1.0 - smoothstep(0.6, 2.0, wide));
      if (keep <= 0.0) {
        continue;
      }
      let turns: f32 = told.z * (6.2831853 / SEA_TIME_);
      let late: f32 = 2.4 * one_ * one_ + (2.0 + f32(i % 4)) * select(group.x, group.y, j == 1);
      lean += keep * sqrt(2.0 * share) * (1.0 + 0.8 * select(group.y, -group.x, j == 1)) * normalize(k) * cos(dot(k, p) - turns * fr.u_seaWaves.z + late);
      left -= share * keep * keep;
    }
  }
  return vec3f(lean, left);
}

// What the water gives back over its own light c, so much of the pixel water; sun, direct: the way to the light there and its light; ambient: the sky's.
fn seaWaved(c: vec3f, much: f32, d: vec3f, look: vec3f, sun: vec3f, px: f32, lake: f32, ambient: vec3f, direct: vec3f) -> vec3f {
  let wind: f32 = seaWind_(d, lake);
  let spread: f32 = 0.003 + 0.00512 * wind;
  // (A river's own, flow.wgsl; as it comes to rest in a lake or by its bank the one turns into the other.)
  let p: vec2f = fr.u_seaWaves.xy + v_rel.xz;
  let runs: f32 = smoothstep(FLOWS_LEAST_, 0.15, length(flow_));
  var waves: vec3f = vec3f(0.0);
  if (runs < 1.0) {
    waves = wavesAt(p, look, px, spread, 0.85 * wind * wind);
  }
  if (runs > 0.0) {
    waves = mix(waves, flowWaves_(p, look, px, spread, max(pieceWater_.x, 0.0)), runs);
  }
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
  if (sun.y > 0.0) {
    // (The slope that throws the star's light at the eye, off those that lean the pixel: as much of it as there is.)
    let half_: vec3f = normalize(look + sun);
    let apart: vec2f = half_.xz / max(half_.y, 0.05) + waves.xy;
    let up2: f32 = max(half_.y * half_.y, 1e-3);
    let lobe: f32 = exp(-dot(apart, apart) / waves.z) / (waves.z * up2 * up2);
    let shown: f32 = 0.02 + 0.98 * pow(1.0 - clamp(dot(look, half_), 0.0, 1.0), 5.0);
    o += direct * shown * lobe / (4.0 * max(look.y, 0.1));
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
