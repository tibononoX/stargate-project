// Made from the game's shaders by tools/today/modules.mjs.
//! uses: afar, bound, falls, falls/lamps, falls/leaves, falls/shade, made/afar, made/blocks, made/crowns, made/flora, made/globe, shaped

fn main_() {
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
  // (Its pictures are of the tree as it stands in its own frame: so is the eye's way, and what it shows.)
  // (Read as its pictures have it, stretched to fill them: the eye's ray stretched the same.)
  if (!impostorAt_colours_surfaces(v_how.z, v_radius, spin(v_p, -v_how.x) * v_squash, normalize(spin(v_toward, -v_how.x) * v_squash), &col, &n, &depth, &foliage, &ao)) {
    discard;
  }
  // (Bare wood and twigs as much of a pixel as they cover: glTrees.ts TWIG_HAZE, others each frame, as `shownNow`'s.)
  if (cover__afar < 0.06 + 0.88 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715))) + fr.u_light.y)) {
    discard;
  }
  let at: vec3f = v_centre + v_p + v_toward * depth * v_radius + vec3f(0.0, v_low, 0.0);
  // (Its year on its leaves, as its pictures have them in full: so many of its leaves' pixels gone, so many flowers, so many fruit, as its models have
  // them (YEAR_PIXEL_GLSL), by where they are in it, a tree's own.)
  let k_: f32 = fract(sin(dot(floor(spin(at - v_centre, -v_how.x) / 0.35), vec3f(12.9898, 78.233, 37.719)) + v_how.z * 7.13) * 43758.5453);
  var t1_: i32;
  if (foliage > 0.5) {
    t1_ = yearPixel(v_year, k_, v_look_afar.w);
  } else {
    t1_ = 0;
  }
  let is_: i32 = t1_;
  if (is_ < 0) {
    discard;
  }
  let clip: vec4f = dr.u_see * vec4f(at - fr.u_eyeAt, 1.0);
  o_clip = clip;
  let world: vec3f = normalize(outward_(n, v_how.x));
  var open_: f32 = openAt(at, world);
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
    ao *= STEM_AO;
  }
  own_ *= v_how.y;
  if (fa.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), 1.0);
    return;
  }
  o = vec4f(dithered(aired(litTree(fallsHere_(), reflects(own_), world, foliage, ao, vec4f(0.0), normalize(at - fr.u_eyeAt), open_) + reflects(own_) * ao * lampsFall_(at - fr.u_eyeAt, world, 0.6 * foliage, gateFalls_(at, world)), v_air_afar, v_shine_afar)), 1.0);
}

var<private> o: vec4f;

