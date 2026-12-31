// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, trip

var<private> v_at: vec2f;

fn main_() {
  let id: f32 = f32(gl_InstanceID);
  let c: vec2f = vec2f(f32(gl_VertexID & 1), f32(gl_VertexID >> 1u));
  // (The specks along its wall: near its middle they would pile up far ahead.)
  var t1_: f32;
  if (trp.u_fast.x < 0.0) {
    t1_ = 0.62 + 0.35 * sqrt(abs(hash_tripStreak(id + 0.5)));
  } else {
    t1_ = 0.28 + 0.68 * sqrt(abs(hash_tripStreak(id + 0.5)));
  }
  let r: f32 = t1_;
  let turn: f32 = 6.2831853 * hash_tripStreak(id + 211.7);
  let fast: f32 = trp.u_fast.x + trp.u_fast.y * hash_tripStreak(id + 77.1);
  let t2_: f32 = hash_tripStreak(id + 431.3) * trp.u_reach + fast * trp.u_time;
  let far: f32 = (t2_ - trp.u_reach * floor(t2_ / trp.u_reach)) - 2.0;
  var t3_: f32;
  if (trp.u_long.x < 0.0) {
    t3_ = abs(fast) * -trp.u_long.x;
  } else {
    t3_ = trp.u_long.x + trp.u_long.y * hash_tripStreak(id + 19.9);
  }
  let long_: f32 = t3_;
  var a: vec3f = on_tripStreak(far, r, turn);
  var b: vec3f = on_tripStreak(far + long_, r, turn);
  // (Cut where it goes behind the eye.)
  let near: f32 = 0.06;
  v_light_tripStreak = select(1.0, 0.0, a.z < near && b.z < near);
  if (a.z < near) {
    a = mix(a, b, (near - a.z) / max(1e-4, b.z - a.z));
  }
  if (b.z < near) {
    b = mix(b, a, (near - b.z) / max(1e-4, a.z - b.z));
  }
  let p: vec4f = laid_tripStreak(a);
  let q: vec4f = laid_tripStreak(b);
  let way: vec2f = (q.xy / q.w - p.xy / p.w) * trp.u_px;
  let across: vec2f = select(vec2f(0.0, 1.0), normalize(vec2f(-way.y, way.x)), length(way) > 1e-3);
  var at: vec4f = select(q, p, c.x < 0.5);
  let t4_: vec2f = across * (c.y - 0.5) * 2.0 * (0.55 + 0.55 * hash_tripStreak(id + 5.0)) * max(1.0, trp.u_px.y / 270.0) / trp.u_px * at.w;
  at.x += t4_.x;
  at.y += t4_.y;
  v_at = vec2f(c.x, c.y * 2.0 - 1.0);
  // (Coming at one, seen only once near: far ahead they were a sprinkle of dots in the middle of the view.)
  let seen: f32 = select(smoothstep(trp.u_reach - 2.5, trp.u_reach * 0.23, far), smoothstep(7.0, 3.0, far), trp.u_fast.x < 0.0);
  v_light_tripStreak *= trp.u_much * (0.13 + 0.42 * hash_tripStreak(id + 61.0) * hash_tripStreak(id + 61.0)) * seen * smoothstep(-2.0, -0.5, far);
  gl_Position = at;
}
