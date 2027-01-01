// Made from the game's shaders by tools/today/modules.mjs.
//! uses: afar, bound, falls, falls/lamps, falls/leaves, falls/shade, falls/suns, glowed, made/afar, made/blocks, made/crowns, made/flora, made/globe, shaped, snowed

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  // (How wide a pixel is there, m.)
  let seen_: f32 = 0.7 * length(fwidth(v_p));
  // (To its model as to its dot, which it gives way to some ten to fifty pixels wide: other pixels each frame, the same noise as theirs.)
  if (!shownNow(vec2f(v_gone, v_how.w))) {
    discard;
  }
  var col: vec3f;
  var n: vec3f;
  var depth: f32;
  var foliage: f32;
  var ao: f32;
  leaved_afar = max(v_look_afar.w, fa.u_kindYears[v_year * 2].w + fa.u_kindYears[v_year * 2 + 1].w);
  spray_afar = 0.05 * v_radius;
  sprigs_afar = smoothstep(0.9, 1.8, spray_afar / max(seen_, 1e-4));
  // (Its pictures are of the tree as it stands in its own frame: so is the eye's way, and what it shows.)
  // (Read as its pictures have it, stretched to fill them: the eye's ray stretched the same.)
  if (!impostorAt_colours_surfaces(v_how.z, v_radius, spin(v_p, -v_how.x) * v_squash, normalize(spin(v_toward, -v_how.x) * v_squash), &col, &n, &depth, &foliage, &ao)) {
    discard;
  }
  // (Its leaves by sprays, some two pixels wide where it gives way to its model: so many of them there as its pictures say is covered, each its own place in
  // the crown. Read as a whole it had no gap, and stood out among its models.)
  let near_: f32 = foliage * sprigs_afar;
  let sprig_: vec3f = floor(spin(v_p + v_toward * depth * v_radius, -v_how.x) / spray_afar);
  if (near_ > 0.0) {
    let some_: f32 = fract(sin(dot(sprig_, vec3f(12.9898, 78.233, 37.719)) + v_how.z * 7.13) * 43758.5453);
    cover__afar = mix(cover__afar, step(0.04 + 0.92 * some_, whole_afar), near_);
    // (And its own way to the light.)
    n = normalize(n + near_ * 0.9 * (fract(some_ * vec3f(17.3, 41.9, 71.7)) - 0.5));
  }
  // (Bare wood and twigs as much of a pixel as they cover: glTrees.ts TWIG_HAZE, others each frame, as `shownNow`'s.)
  if (cover__afar < 0.06 + 0.88 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715))) + fr.u_light.y)) {
    discard;
  }
  let at: vec3f = v_centre + v_p + v_toward * depth * v_radius + vec3f(0.0, v_low, 0.0);
  // (Its year on its leaves, those fallen not in its pictures: so many of the others' pixels flowers, so many fruit, as its models have them
  // (YEAR_PIXEL_GLSL), by where they are in it, a tree's own.)
  let k_: f32 = fract(sin(dot(floor(spin(at - v_centre, -v_how.x) / 0.35), vec3f(12.9898, 78.233, 37.719)) + v_how.z * 7.13) * 43758.5453);
  var t1_: i32;
  if (foliage > 0.5) {
    t1_ = max(yearPixel(v_year, k_ * leaved_afar, leaved_afar), 0);
  } else {
    t1_ = 0;
  }
  let is_: i32 = t1_;
  let clip: vec4f = dr.u_see * vec4f(at - fr.u_eyeAt, 1.0);
  o_clip = clip;
  let world: vec3f = normalize(outward_(n, v_how.x));
  var open_: f32 = openAt(at + (0.08 * v_radius * foliage) * fr.u_sunTo, world);
  open_ = mix(open_, 1.0, 0.2 * foliage) * v_shine_afar.w;
  // (Past the sun's maps, its neighbours' shade.)
  open_ *= mix(smoothstep(-1.0, 1.0, at.y - v_own.w), 1.0, sunMapped_);
  let leaf_: vec3f = col * mix(vec3f(1.0), v_own.xyz, foliage);
  var t2_: vec3f;
  if (is_ > 0) {
    t2_ = yearColour(v_year, is_, k_);
  } else {
    t2_ = leaf_;
  }
  var own_: vec3f = t2_;
  // (Its flowers one by one while a pixel is narrower than one, 0.35 m.)
  if (foliage > 0.5) {
    own_ = mix(own_, yearMean(v_year, leaf_, v_look_afar.w), smoothstep(0.1, 0.35, seen_));
  } else {
    ao *= stemLeft(leaved_afar);
  }
  own_ *= v_how.y;
  // (What it glows by night: lights among its leaves, apart while a pixel is finer than they are; at its foot, its ball's lowest.)
  var glowing_: vec3f = vec3f(0.0);
  let glows_: vec4f = fa.u_glows[v_year];
  if (glows_.w > 0.0) {
    let foot__: f32 = 0.035 * step(1.0, glows_.w) * (1.0 - foliage) * (1.0 - smoothstep(-0.95, -0.6, (at.y - v_centre.y) / v_radius));
    let spots_: f32 = fract(glows_.w) * foliage * glowAfar_(spin(v_p + v_toward * depth * v_radius, -v_how.x), v_how.z + 9.7 * v_how.y, spray_afar, seen_);
    glowing_ = glows_.xyz * ((spots_ + foot__) * glowOwn_(v_how.y) * glowNow_(glowChance_(v_how.y)));
  }
  // (Its snow, as its model's.)
  let white_: f32 = snowLies_(v_snowy, world.y, spin(at - v_centre, -v_how.x), seen_);
  own_ = mix(own_, snowOver_(), white_);
  glowing_ *= 1.0 - white_;
  foliage *= 1.0 - 0.8 * white_;
  if (fa.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), 1.0);
    return;
  }
  o = vec4f(dithered(aired(litTree(fallsHere_(), reflects(own_), world, foliage, ao, vec4f(0.0), normalize(at - fr.u_eyeAt), open_) + reflects(own_) * ao * (lampsFall_(at - fr.u_eyeAt, world, 0.6 * foliage, gateFalls_(at, world) + besideFalls_(at, world))) + glowing_, v_air_afar, v_shine_afar)), 1.0);
}

var<private> o: vec4f;

