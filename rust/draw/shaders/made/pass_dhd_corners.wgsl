// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, carries, dhd, made/blocks, made/flora, made/inputs

var<private> v_at: vec3f;

fn main_() {
  var at: vec3f = a_at;
  v_part_dhd = i32(a_part.x + 0.5);
  v_key = i32(a_part.y + select(0.5, -0.5, a_part.y < 0.0));
  if (v_key >= 0 && v_part_dhd != 7) {
    at.y -= 0.0014 * dh.u_keys[v_key].z;
  }
  if (dh.u_cast > 0.5) {
    let up: vec3f = vec3f(0.0, 0.85771, -0.51414);
    at -= dh.u_sun * (dot(at, up) + 0.820) / max(0.05, dot(dh.u_sun, up));
  }
  v_at = at;
  v_out = a_out;
  v_world = (dh.u_put * vec4f(at, 1.0)).xyz;
  let with_: Carries_ = carries_(v_world, 30.0);
  v_air_dhd = with_.air;
  v_shine_dhd = with_.shine;
  gl_Position = dr.u_see * vec4f(v_world - fr.u_eyeAt, 1.0);
}

var<private> a_at: vec3f;

var<private> a_out: vec3f;

var<private> a_part: vec2f;
