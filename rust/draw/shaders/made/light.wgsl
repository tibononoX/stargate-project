// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/blocks, made/inputs, made/sky

fn landOpen(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  // (Read some three quarters of a point of its picture off the ground, 30 m where it reaches 40 km: its points are as wide as its height asks.)
  let off: f32 = 0.00075 / length(vec3f(fr.u_landSee[0].x, fr.u_landSee[1].x, fr.u_landSee[2].x));
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * off, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_landMap(vec3f(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, q.z - 0.0002));
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

// The same on the sea, level all over: up, the way up there, in the eye's axes. A low sun's light runs so far along level ground from a point of its picture to
// the next that three quarters of one were not enough: the sea lay in its own shade here and there, in triangles seen on its ice (ticket 91). Each reading is
// held to the sea's own plane there instead, and let off as much as that plane falls away in the one point its smoothing reaches.
fn seaOpen(rel: vec3f, up: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  let sees: vec3f = (fr.u_landSee * vec4f(up, 0.0)).xyz / length(vec3f(fr.u_landSee[0].x, fr.u_landSee[1].x, fr.u_landSee[2].x));
  let falls: vec2f = sees.xy / max(-sees.z, 0.02);
  let lets: f32 = 0.0002 + (abs(falls.x) + abs(falls.y)) / 2048.0;
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    let by: vec2f = (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0;
    sum += 0.25 * shade_u_landMap(vec3f(q.xy + by, q.z + dot(falls, by) - lets));
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

// The sky's light along a way as it is, before the eye's curve: its picture's (SKY_GLSL skyAlong); on a card that draws in no floats, its curve undone
// as near as it can be (its night sight aside).
fn skyLight_(d: vec3f) -> vec3f {
  let c: vec3f = look_u_skyView(skyAt(d), 0.0).xyz;
  if (fr.u_skyHdr.x > 0.5) {
    return fr.u_skyHdr.y * c;
  }
  let t: vec3f = min(pow(c, vec3f(2.2)), vec3f(0.999));
  return -log(1.0 - t);
}

fn openAt(at: vec3f, n: vec3f) -> f32 {
  var open_: f32 = 1.0;
  mapped_ = 0.0;
  if (fr.u_shaded < 0.5) {
    return open_;
  }
  let q: vec3f = (fr.u_sunsee * vec4f(at + n * 0.03, 1.0)).xyz * 0.5 + 0.5;
  let in1: f32 = smoothstep(0.0, 0.06, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(q.z, 1.0);
  if (in1 < 1.0) {
    let q2: vec3f = (fr.u_sunsee2 * vec4f(at + n * 0.15, 1.0)).xyz * 0.5 + 0.5;
    let in2: f32 = smoothstep(0.0, 0.08, min(min(q2.x, q2.y), min(1.0 - q2.x, 1.0 - q2.y))) * step(q2.z, 1.0);
    if (in2 > 0.0) {
      open_ = mix(1.0, shadowAt_sunMap2(q2, 1.0 / 2048.0, 0.0012), in2);
    }
    mapped_ = in2;
  }
  mapped_ = max(mapped_, in1);
  if (in1 > 0.0) {
    open_ = mix(open_, shadowAt_sunMap(q, 1.0 / 4096.0, 0.00012), in1);
  }
  let q3: vec3f = (fr.u_sunsee3 * vec4f(at + n * 0.02, 1.0)).xyz * 0.5 + 0.5;
  if (all((q3 > vec3f(0.01))) && all((q3 < vec3f(0.99)))) {
    open_ = min(open_, shadowAt_sunMap3(q3, 1.0 / 1024.0, 0.0003));
  }
  return open_;
}
