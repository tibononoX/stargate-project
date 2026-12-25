// Made from the game's shaders by tools/today/modules.mjs.
//! uses: afar, bound, carries, made/afar, made/blocks, made/flora, relief, shaped

fn main_() {
  let kind: i32 = i32(a_which + 0.5);
  let layer_: i32 = i32(fa.u_pool[kind].y);
  if (layer_ < 0) {
    gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
    return;
  }
  let sphere: vec4f = fa.u_spheres[kind];
  let own: vec3f = a_how.xyz;
  let size: f32 = a_place.w;
  let centre: vec3f = a_place.xyz + stood_(sphere.xyz, own.x) * size;
  let r: f32 = sphere.w * size;
  let toward: vec3f = select(normalize(fr.u_eyeAt - centre), fr.u_sunTo, fa.u_toSun > 0.5);
  let side: vec3f = cross(vec3f(0.0, 1.0, 0.0), toward);
  let right: vec3f = select(normalize(side), vec3f(1.0, 0.0, 0.0), length(side) < 1e-4);
  let up: vec3f = cross(toward, right);
  let off: f32 = length(fr.u_eyeAt - centre);
  let big_: f32 = size * seenBig(sphere.w);
  // Its share of the dither: as its middle level gives way, by its size on the screen; as its block came; gone where trees end, each a little its own.
  var k: f32 = pictured_(off * fa.u_zoom / big_, fa.u_models);
  k *= 1.0 - clamp((off / fa.u_reach - 0.84 - 0.12 * own.z) / 0.04, 0.0, 1.0);
  // (And how far it has given way to a dot: from there on, the other pixels.)
  var gone: f32 = clamp((off * fa.u_zoom / big_ - 400.0) / 80.0, 0.0, 1.0);
  if (fa.u_toSun > 0.5) {
    k = 1.0;
    gone = 0.0;
  }
  v_gone = gone;
  if (k <= gone) {
    gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
    return;
  }
  v_how = vec4f(own.x, own.y, f32(layer_), k);
  v_year = kind / 7 * 2 + (i32(a_ground.w + 0.5) & 1);
  v_look_afar = fa.u_looks[v_year];
  v_squash = fa.u_squashes[kind] / shape_(own.x);
  // (Its square as wide as its shape makes it; its pictures read as they were made, shaped.)
  let own_: vec3f = shape_(own.x);
  v_p = (right * a_corner.x + up * a_corner.y) * r * max(max(own_.z, own_.y), 1.0);
  v_centre = centre;
  v_radius = r;
  v_toward = toward;
  let ground_: vec3f = a_ground.xyz;
  let foot_: vec3f = stood_(sphere.xyz, own.x) * size + v_p;
  v_low = -fa.u_pool[kind].w * dot(ground_.xz / ground_.y, foot_.xz);
  let at: vec3f = centre + v_p + vec3f(0.0, v_low, 0.0);
  let with_: Carries_ = carries_(at, hillOff_());
  v_air_afar = with_.air;
  v_shine_afar = with_.shine;
  v_own = vec4f(v_look_afar.xyz, centre.y + (fa.u_pool[kind].z - sphere.y) * size - shadeUnder(a_ground.xyz, a_how.w, own.z));
  gl_Position = dr.u_see * vec4f(at, 1.0);
}

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_corner: vec2f;

var<private> a_ground: vec4f;

var<private> a_which: f32;
