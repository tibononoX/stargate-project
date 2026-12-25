//! uses: bound, made/blocks, made/globe, made/inputs

// What stands between a place and the light, one text for all that is drawn (docs/rust-plan/15-the-new-light/02-the-design.md): 1 none, 0 all of it. The sun's pictures (the
// two round the eye, the one of what stands far and tall), the land's own shadow over a hill's or a peak's shade (world/src/pieces/shade.rs). No other text reads
// them, but for the ship's own within (made/flora `sunny_ship`).

// How far the sun's pictures hold what `openAt` was asked last, 0 to 1: past them, a pass has a shade of its own for what stands close.
var<private> sunMapped_: f32 = 0.0;

fn openAt(at: vec3f, n: vec3f) -> f32 {
  var open_: f32 = 1.0;
  sunMapped_ = 0.0;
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
    sunMapped_ = in2;
  }
  sunMapped_ = max(sunMapped_, in1);
  if (in1 > 0.0) {
    open_ = mix(open_, shadowAt_sunMap(q, 1.0 / 4096.0, 0.00012), in1);
  }
  let q3: vec3f = (fr.u_sunsee3 * vec4f(at + n * 0.02, 1.0)).xyz * 0.5 + 0.5;
  if (all((q3 > vec3f(0.01))) && all((q3 < vec3f(0.99)))) {
    open_ = min(open_, shadowAt_sunMap3(q3, 1.0 / 1024.0, 0.0003));
  }
  return open_;
}

// The land's shadow at a corner. With the new light, as the land's own pixels have it (`landOpen`): a tree at the edge of a hill's shade is as far in it as its ground.
// Without, today's: yes or no at four of its points, `off` m straight up from it.
fn hillOpen_(rel: vec3f, off: f32) -> f32 {
  if (inLight()) {
    return landOpen(rel, vec3f(0.0, 1.0, 0.0));
  }
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + vec3f(0.0, off, 0.0), 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}
// Some three quarters of a point of its picture, m: 30 where it reaches 40 km (its points are as wide as its height asks).
fn hillOff_() -> f32 {
  return 0.00075 / length(vec3f(fr.u_landSee[0].x, fr.u_landSee[1].x, fr.u_landSee[2].x));
}

// The same at a pixel of the land, softened from one of its points to the next.
fn landOpen(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * hillOff_(), 1.0)).xyz * 0.5 + 0.5;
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

// What stands round the eye in the way of the light of a thing that is in those pictures itself, as it stood when they were drawn: asked from `out_` m on, where the
// light's way has left it. Moving (`still` 0) it is not where they have it: the wide one alone, which it is never in.
fn standsOpen_(at: vec3f, out_: f32, still: f32) -> f32 {
  if (fr.u_shaded < 0.5) {
    return 1.0;
  }
  let q: vec3f = (fr.u_sunsee * vec4f(at + fr.u_sunTo * out_, 1.0)).xyz * 0.5 + 0.5;
  let in1: f32 = still * smoothstep(0.0, 0.06, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(abs(q.z - 0.5), 0.5);
  var open_: f32 = 1.0;
  if (in1 < 1.0) {
    let q2: vec3f = (fr.u_sunsee2 * vec4f(at, 1.0)).xyz * 0.5 + 0.5;
    let in2: f32 = smoothstep(0.0, 0.08, min(min(q2.x, q2.y), min(1.0 - q2.x, 1.0 - q2.y))) * step(q2.z, 1.0);
    if (in2 > 0.0) {
      open_ = mix(1.0, shadowAt_sunMap2(q2, 1.0 / 2048.0, 0.0012), in2);
    }
  }
  if (in1 > 0.0) {
    open_ = mix(open_, shadowAt_sunMap(q, 1.0 / 4096.0, 0.00012), in1);
  }
  return open_;
}
