//! uses: bound, made/airFar, made/blocks, world

// The land's shade in the far air, with the new light alone (docs/rust-plan/15-the-new-light, L4a): a valley's air dark under its lit ridges, a range's shade
// lying in the air behind it. By a picture of its own (world/src/pieces/air_shade.rs), wider and coarser than the one the land reads, seen by the star.
struct AirSees_ {
  // From the eye, by its axes as the land lies, m, to the picture; how much of the shade shows (0: none is asked).
  see: mat4x4f,
  much: vec4f,
}
@group(3) @binding(126) var<uniform> airSees: AirSees_;
@group(3) @binding(127) var u_airMap: texture_depth_2d;
fn shade_u_airMap(p: vec3f) -> f32 { return textureSampleCompareLevel(u_airMap, shaded, p.xy, p.z); }
const AIR_SIDE_: f32 = 2048.0;

// Laid for the `airLight` that comes next, step by step: from the eye the way `way` (by its axes as the land lies), from `t0` to `t1` radii off, in as many steps and
// leaning as that is told; each asked at so many places (`times`, 4 at most), along it and across `wide`, how wide what it stands for is, for each metre off. `lift`: how much higher than its
// end the way is asked, m: what is mixed of two heights must not find itself under the ground between them.
fn landInAir_(way: vec3f, t0: f32, t1: f32, steps: i32, lean: f32, wide: vec3f, lift: f32, times: i32) {
  airShaded_ = airSees.much.x > 0.0;
  if (!airShaded_) {
    return;
  }
  // (A straight way is one in the picture too. A point and a half of it over the ground, or level ground would shade itself.)
  let point: f32 = 2.0 / AIR_SIDE_ / length(vec3f(airSees.see[0].x, airSees.see[1].x, airSees.see[2].x));
  let from_: vec3f = (airSees.see * vec4f(0.0, 1.5 * point, 0.0, 1.0)).xyz * 0.5 + 0.5;
  let on: vec3f = (airSees.see * vec4f(way * world_.R_ + vec3f(0.0, lift / max(t1, 1e-9), 0.0), 0.0)).xyz * 0.5;
  let aside: vec3f = (airSees.see * vec4f(wide * world_.R_, 0.0)).xyz * 0.5;
  let across: vec4f = vec4f(-0.375, 0.125, -0.125, 0.375);
  var before: f32 = 0.0;
  for (var i: i32 = 0; i < min(steps, 16); i++) {
    let to: f32 = stepEnds_(i, steps, lean);
    var sum: f32 = 0.0;
    for (var k: i32 = 0; k < times; k++) {
      let t: f32 = t0 + mix(before, to, (f32(k) + 0.5) / f32(times)) * (t1 - t0);
      let q: vec3f = from_ + (on + aside * across[k]) * t;
      let inside: f32 = smoothstep(0.0, 0.08, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
      if (inside <= 0.0 || q.z >= 1.0 || q.z <= 0.0) {
        sum += 1.0;
      } else {
        sum += mix(1.0, shade_u_airMap(vec3f(q.xy, q.z - 0.0002)), inside);
      }
    }
    before = to;
    airOpens_[i] = mix(1.0, sum / f32(times), airSees.much.x);
  }
}
