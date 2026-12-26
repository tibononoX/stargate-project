// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, shrubs

var<private> v_at: vec3f;

fn main_() {
  o1 = vec4f(0.0);
  let is_: i32 = yearOf_bake(v_mat, v_k_bake);
  var t1_: f32;
  if (v_mat == 20) {
    t1_ = twigCover_bake(v_uv);
  } else {
    t1_ = 1.0;
  }
  var cover_: f32 = t1_;
  if (cover_ < 0.03 || (v_mat != 20 && cutFlora_bake(v_mat, v_uv, is_))) {
    discard;
  }
  // (In a picture a twig is there or not, point by point, each card's own, as its model has it: laid over one another by how much each covers, those of a bare
  // crown came to more than a whole, and were read as leaves.)
  if (bk.u_pass == 2 && v_mat == 20) {
    if (cover_ < 0.06 + 0.88 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715))) + 7.31 * v_k_bake)) {
      discard;
    }
    cover_ = 1.0;
  }
  if (bk.u_pass != 2 && !shownBy(bk.u_shown)) {
    discard;
  }
  if (bk.u_pass == 1) {
    o = vec4f(f32(0), f32(0), f32(0), dithered_bake(cover_));
    return;
  }
  var n: vec3f = normalize(v_normal);
  var foliage: f32 = 0.0;
  var t2_: vec3f;
  if (v_mat == 10) {
    t2_ = v_colour;
  } else {
    t2_ = paintedFlora_bake(v_mat, v_uv, v_at, v_colour, bk.u_sun, &n, &foliage, v_k_bake, is_);
  }
  var col: vec3f = t2_;
  if (v_mat == 10) {
    col *= 0.8 + 0.3 * fbm_bake(v_at.xz * 1.4);
    col = mix(col, vec3f(0.5, 0.42, 0.28), smoothstep(0.62, 0.75, fbm_bake(v_at.xz * 0.6 + 4.0)) * 0.5);
  }
  if (is_ == 0) {
    col *= sunned_(v_at, foliage);
  }
  let ao: f32 = crownShade(v_at, foliage);
  if (bk.u_pass == 2 && v_mat == 20) {
    o = vec4f(col, 1.0) * cover_;
    o1 = vec4f(0.5 + 0.5 * vec2f(dot(n, bk.u_frameRight), dot(n, bk.u_frameUp)), 0.5 + 0.5 * dot((v_at - bk.u_centre) * bk.u_squash, bk.u_frameBack) / bk.u_radius, 0.12) * cover_;
    return;
  }
  if (bk.u_pass == 2) {
    // (What climbs it green all year and the beards that hang from it are kept as its wood is, as bright as its leaves would be there: its leaves' season is
    // not theirs, and on a bare crown they came out the brown of its dead ones.)
    let always_: bool = v_mat == 65 || v_mat == 67;
    o = vec4f(select(col, min(col * ao / stemLeft(bk.u_leaves), vec3f(1.0)), always_), 1.0);
    o1 = vec4f(0.5 + 0.5 * vec2f(dot(n, bk.u_frameRight), dot(n, bk.u_frameUp)), 0.5 + 0.5 * dot((v_at - bk.u_centre) * bk.u_squash, bk.u_frameBack) / bk.u_radius, select(0.0, 0.25 + 0.75 * ao, foliage > 0.5 && !always_));
    return;
  }
  o = vec4f(paint_bake(col, n, foliage, ao), dithered_bake(cover_));
}

var<private> o: vec4f;
