// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/airFar, made/blocks, made/globe, world

fn main_() {
  let at: vec2f = gl_FragCoord.xy / vec2f(256.0, 128.0);
  let a: f32 = (at.x - 0.5) * 6.2831853;
  let s: f32 = 2.0 * at.y - 1.0;
  let e: f32 = sign(s) * s * s * 1.5707963;
  let d: vec3f = vec3f(sin(a) * cos(e), sin(e), cos(a) * cos(e));
  let way: vec3f = fr.u_frame * vec3f(d.x, d.y, -d.z);
  let up: vec3f = fr.u_frame[1];
  let air: vec2f = meets(up, way, fr.u_airs.z);
  var through: vec3f = vec3f(1.0);
  var light: vec3f = vec3f(0.0);
  if (air.x <= air.y && air.y > 0.0) {
    // (Down to the ground under it, a little under the gate's: the far land covers what is beyond.)
    let land: vec2f = meets(up, way, world_.globeUnder_ + min(fr.u_globe.y, 0.0));
    let hits: bool = land.x <= land.y && land.x > 0.0;
    airLight(up * (1.0 + fr.u_globe.y), way, max(air.x, 0.0), select(air.y, land.x, hits), 40, 1.7, &through, &light);
  }
  light *= fr.u_view.x;
  var t1_: vec3f;
  if (fr.u_view.y > 0.5) {
    t1_ = asSeen(light);
  } else {
    t1_ = light;
  }
  o = vec4f(t1_, 1.0);
}

var<private> o: vec4f;
