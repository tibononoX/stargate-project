// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/flora, made/lamps, trip

var<private> v_at: vec2f;

fn main_() {
  let id: f32 = f32(gl_InstanceID);
  let c: vec2f = vec2f(f32(gl_VertexID & 1), f32(gl_VertexID >> 1u)) * 2.0 - 1.0;
  let h: vec3f = hash3_tripStar(id * 1.371 + 3.1);
  let h2: vec3f = hash3_tripStar(id * 2.117 + 41.7);
  let cloud: bool = gl_InstanceID < 16;
  let t1_: vec3f = h * 140.0 - trp.u_travelled;
  let p: vec3f = (t1_ - 140.0 * floor(t1_ / 140.0)) - 70.0;
  // (None in the tube's own way.)
  let off: f32 = length(p - trp.u_goes * dot(p, trp.u_goes));
  let far: f32 = length(p);
  let q: vec3f = vec3f(dot(p, trp.u_eye[0]), dot(p, trp.u_eye[1]), dot(p, trp.u_eye[2]));
  let flares: bool = !cloud && h2.x > 0.994;
  let bright: f32 = select(select(pow(h2.x, 9.0) * 0.9 + 0.36 + 0.3 * h2.z, 1.5, flares), 0.5 + 0.5 * h2.x, cloud);
  v_light_tripStar = vec3f(0.0);
  v_at = c;
  v_kind_tripStar = select(select(0.0, 2.0, flares), 1.0, cloud);
  gl_Position = vec4f(0.0, 0.0, 0.0, -1.0);
  if (q.z < 0.5 || off < 1.6) {
    return;
  }
  let at: vec2f = q.xy / q.z / trp.u_wide;
  let size: vec2f = select(vec2f(select(1.7 + 0.8 * h2.y, 9.0, flares) * trp.u_dpr) / trp.u_px, vec2f(1.4 + 3.2 * h2.y) / q.z / trp.u_wide, cloud);
  // (Where it was a moment before: drawn out from there.)
  let w: vec3f = q + trp.u_trail * vec3f(dot(trp.u_goes, trp.u_eye[0]), dot(trp.u_goes, trp.u_eye[1]), dot(trp.u_goes, trp.u_eye[2]));
  let trail: vec2f = select((at - w.xy / w.z / trp.u_wide) * 0.5, vec2f(0.0), cloud || w.z < 0.5);
  let long_: f32 = length(trail * trp.u_px);
  let way: vec2f = select(vec2f(1.0, 0.0), normalize(trail * trp.u_px), long_ > 0.01);
  let turned: vec2f = way * c.x * (1.0 + long_ / max(1.0, size.x * trp.u_px.x)) + vec2f(-way.y, way.x) * c.y;
  gl_Position = vec4f(at + trail + turned * size, 0.0, 1.0);
  var shows: f32 = trp.u_much * bright * smoothstep(70.0, 42.0, far) / (1.0 + long_ / max(1.0, size.x * trp.u_px.x) * 0.5);
  // (As much as the wall before it lets through.)
  let hidden: f32 = look_u_wall(at * 0.5 + 0.5, 2.0).w;
  shows *= 1.0 - 0.75 * hidden;
  v_light_tripStar = shows * select(mix(vec3f(0.62, 0.85, 1.0), vec3f(1.0, 0.95, 0.86), h2.z * h2.z), mix(vec3f(0.34, 0.30, 0.36), vec3f(0.36, 0.22, 0.14), h2.z) * 0.5, cloud);
}
