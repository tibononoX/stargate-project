// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, carries, made/flora, shaped

var<private> v_at: vec3f;

fn main_() {
  v_local = (p_at.xyz * tr.u_fit.w + tr.u_fit.xyz);
  v_normal = p_normal.xyz;
  v_colour = (p_colour.xyz * 2.0 - 1.0);
  v_mat = i32(vec3f(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv).x + 0.5);
  v_uv = vec3f(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv).yz;
  v_how = a_how;
  v_k_trees = clamp((vec3f(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv).x - floor(vec3f(floor(p_normal.w * 127.0 + 0.5) + 0.449 * p_at.w, p_uv).x + 0.5)) / 0.449, 0.0, 1.0);
  v_h = i32(a_how2.y + 0.5);
  // (Its roots bent to the slope it stands on; one that lies, all along it: trees/lay.ts.)
  var at: vec3f = stood_(p_at.xyz * tr.u_fit.w + tr.u_fit.xyz, a_how.x) * a_place.w;
  let low_: f32 = 1.0 - smoothstep(0.0, 1.5, (p_at.xyz * tr.u_fit.w + tr.u_fit.xyz).y * a_place.w);
  at.y += dot(a_how2.zw, at.xz) * max(a_how2.x, low_);
  // (A plank root's far end a little deeper: the ground dips more than its big forms do.)
  at.y -= 0.15 * low_ * (1.0 - a_how2.x) * smoothstep(1.5, 4.5, length(at.xz));
  at += a_place.xyz;
  v_at = at;
  let with_: Carries_ = carries_(at, hillOff_());
  v_air_trees = with_.air;
  v_shine_trees = with_.shine;
  gl_Position = dr.u_see * vec4f(at, 1.0);
}

var<private> a_place: vec4f;

var<private> a_how: vec4f;

// Whether it lies, its half of the planet, its ground's slope (PLANT).
var<private> a_how2: vec4f;
