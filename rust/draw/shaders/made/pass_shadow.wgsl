// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/crowns, made/flora, made/shadow

fn main_() {
  // (How wide a pixel is there, m.)
  let seen_: f32 = 0.7 * length(fwidth(v_p));
  if (!shownBy(vec2f(v_gone, v_how.w))) {
    discard;
  }
  var col: vec3f;
  var n: vec3f;
  var depth: f32;
  var foliage: f32;
  var ao: f32;
  // (Its pictures are of the tree as it stands in its own frame: so is the eye's way, and what it shows.)
  // (Read as its pictures have it, stretched to fill them: the eye's ray stretched the same.)
  if (!impostorAt_farColours_farSurfaces(v_how.z, v_radius, spin(v_p, -v_how.x) * v_squash, normalize(spin(v_toward, -v_how.x) * v_squash), &col, &n, &depth, &foliage, &ao)) {
    discard;
  }
  // (Bare wood and twigs as much of a pixel as they cover: glTrees.ts TWIG_HAZE.)
  if (cover__shadow < 0.06 + 0.88 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715))))) {
    discard;
  }
  let at: vec3f = v_centre + v_p + v_toward * depth * v_radius + vec3f(0.0, v_low, 0.0);
  // (Its year on its leaves, as its pictures have them in full: so many of its leaves' pixels gone, so many flowers, so many fruit, as its models have
  // them (YEAR_PIXEL_GLSL), by where they are in it, a tree's own.)
  let k_: f32 = fract(sin(dot(floor(spin(at - v_centre, -v_how.x) / 0.35), vec3f(12.9898, 78.233, 37.719)) + v_how.z * 7.13) * 43758.5453);
  var t1_: i32;
  if (foliage > 0.5) {
    t1_ = yearPixel(v_year, k_, v_look_shadow.w);
  } else {
    t1_ = 0;
  }
  let is_: i32 = t1_;
  if (is_ < 0) {
    discard;
  }
  let clip: vec4f = dr.u_see * vec4f(at, 1.0);
  o_clip = clip;
  o = vec4f(0.0);
}

var<private> o: vec4f;
