// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, trip

var<private> v_at: vec2f;

fn main_() {
  let id: f32 = f32(gl_InstanceID);
  let c: vec2f = vec2f(f32(gl_VertexID & 1), f32(gl_VertexID >> 1u));
  // (Those that go on streaming: each its cycle, another star each time.)
  let streams: bool = gl_InstanceID >= 10000;
  var cycle: f32 = 0.0;
  if (streams) {
    let when: vec3f = own_tripSlit(u32(gl_InstanceID), trp.u_own + 7u);
    cycle = floor((trp.u_since - 3.0) / 2.2 - when.x);
  }
  let h: vec3f = own_tripSlit(u32(gl_InstanceID) + u32(max(cycle, 0.0)) * 65536u, trp.u_own);
  let h2: vec3f = own_tripSlit(u32(gl_InstanceID) + u32(max(cycle, 0.0)) * 65536u, trp.u_own + 1u);
  v_at = vec2f(0.0);
  v_long = 0.0;
  v_light_tripSlit = vec3f(0.0);
  gl_Position = vec4f(0.0, 0.0, 0.0, -1.0);
  var t1_: f32;
  if (streams) {
    t1_ = 3.0 + (cycle + own_tripSlit(u32(gl_InstanceID), trp.u_own + 7u).x) * 2.2;
  } else {
    t1_ = litAt((id + h.x) / 10000.0);
  }
  let lit: f32 = t1_;
  let age: f32 = trp.u_since - lit;
  let deep: f32 = deepAt(age);
  if (age < 0.0 || deep < 0.12 || (streams && (cycle < 0.0 || trp.u_stream <= 0.0))) {
    return;
  }
  let turn: f32 = 6.28318530718 * h.y;
  let up: f32 = sin(turn);
  let pointed: f32 = 0.9 * smoothstep(0.9, 2.6, lit);
  // (A few of them inside its edge, more at the end, none far outside it. Those that stream come out of the slit, a line across the middle.)
  var t2_: vec2f;
  if (streams) {
    t2_ = vec2f(1.2 * (2.0 * h.y - 1.0), (h.z - 0.5) * 0.5 * (1.0 - abs(2.0 * h.y - 1.0)));
  } else {
    t2_ = holeAt(lit) * vec2f(cos(turn), up * pow(abs(up) + 1e-4, pointed)) * (1.06 - mix(0.2, 0.95, smoothstep(2.2, 3.4, lit)) * h.z * h.z * h.z);
  }
  let from_: vec2f = t2_;
  let flat_: vec2f = select(smoothstep(1.0, 2.3, lit), 1.0, streams) * vec2f(0.55, -0.35);
  // As deep in the tube as its size says, there about the tube's middle (the stream's from as deep as the slit was).
  var t3_: f32;
  if (streams) {
    t3_ = 0.35;
  } else {
    t3_ = sqrt(holeAt(lit).x * holeAt(lit).y);
  }
  let far: f32 = 9.0 / t3_ / trp.u_wide.y;
  // (As long as any from the first: it was on its way already, dark.)
  let was: f32 = age - 0.19;
  let head: vec2f = (untilt(from_ * exp(flat_ * age) / deep) + middleAt(far * deep)) * trp.u_px.y;
  let tail: vec2f = (untilt(from_ * exp(flat_ * was) / deepAt(was)) + middleAt(far * max(0.05, deepAt(was)))) * trp.u_px.y;
  let d: vec2f = head - tail;
  let long_: f32 = length(d);
  let way: vec2f = select(vec2f(1.0, 0.0), d / long_, long_ > 1e-3);
  let wide: f32 = trp.u_thick * (0.75 + 0.5 * h2.x) * mix(1.0, 1.5, smoothstep(0.9, 0.3, deep));
  let at: vec2f = mix(tail - way * wide, head + way * wide, c.x) + vec2f(-way.y, way.x) * wide * (2.0 * c.y - 1.0);
  v_at = vec2f(mix(-wide, long_ + wide, c.x), wide * (2.0 * c.y - 1.0)) / wide;
  v_long = long_ / wide;
  // A few bright and white, most fainter, blue or lilac, the bluer the more they are drawn out past one: where they lie over one another their lines still show.
  let fast: f32 = smoothstep(0.10, 0.45, long_ / trp.u_px.y);
  let bright: f32 = h2.z * h2.z;
  let hue: vec3f = mix(mix(vec3f(0.62, 0.74, 1.0), vec3f(0.80, 0.70, 1.0), h2.y), vec3f(0.94, 0.96, 1.0), bright * (1.0 - 0.5 * fast));
  // (Fainter at its two ends, where so many lie over one another: they would be one white patch.)
  v_light_tripSlit = hue * trp.u_much * (0.26 + 0.94 * bright) * (1.0 - 0.5 * smoothstep(0.75, 1.0, abs(cos(turn))) * smoothstep(1.2, 2.4, lit)) * mix(1.0, 0.8, fast) * smoothstep(0.0, 0.08, age) * smoothstep(0.12, 0.34, deep) * select(smoothstep(4.9, 3.5, trp.u_since), smoothstep(0.7 * h2.x, 0.7 * h2.x + 0.3, trp.u_stream) * smoothstep(0.0, 0.5, trp.u_since - 3.0) * 0.6, streams);
  gl_Position = vec4f(at / trp.u_px, 0.0, 1.0);
}
