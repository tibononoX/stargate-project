// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/flora, made/inputs

var<private> v_at: vec3f;

fn main_() {
  let what: vec3i = vec3i(floor(a_what + 0.5));
  v_part = what.yz;
  let moves: i32 = v_part.x / 10;
  v_part.x -= moves * 10;
  let blade: bool = v_part.x >= 7;
  let held: vec2f = vec2f(0.0, 0.88470);
  let own: vec2f = a_at.xy + select(vec2f(0.0), a_out.xy * gt.u_star, blade && v_part.y == 2);
  var t1_: vec2f;
  if (blade) {
    t1_ = held + swung(own - held);
  } else {
    t1_ = slid(own, moves);
  }
  var at: vec3f = vec3f(turned_gate(t1_), a_at.z);
  // (The shade round a sign falls away from the light; round a thin plate, 1, less far.)
  if (v_part.x == 4) {
    let t2_: vec2f = gt.u_from.xy / gt.u_from.z * select(0.0014, 0.0006, v_part.y == 1);
    at.x -= t2_.x;
    at.y -= t2_.y;
  }
  // (A blade's shadow, on the next blade, as deep as it stands over it.)
  if (v_part.x == 9) {
    let t3_: vec2f = gt.u_from.xy / gt.u_from.z * a_out.z * select(1.0, gt.u_bulge, v_part.y == 0);
    at.x -= t3_.x;
    at.y -= t3_.y;
  }
  v_at = at;
  v_own_gate = a_at.xy;
  v_color = gt.u_stone[gt.u_first + what.x];
  // (On a wall that looks out of the middle or at it: how far round; on one across that: how far out.)
  let far: f32 = length(a_at.xy);
  v_grain_gate = select(vec2f(select(far, atan2(a_at.x, a_at.y) * far, abs(dot(a_at.xy, a_out.xy)) > 0.6 * far), a_at.z), a_at.xy, abs(a_out.z) > 0.5);
  var t4_: vec2f;
  if (v_part.x == 8) {
    t4_ = swung(a_out.xy);
  } else {
    t4_ = a_out.xy;
  }
  v_out = vec3f(turned_gate(t4_) * select(1.0, gt.u_bulge, blade), a_out.z);
  v_blue = vec3f(0.0);
  v_orange = vec3f(0.0);
  if (gt.u_own > 0.5 && v_part.x < 5) {
    var t5_: vec3f;
    var t6_: vec3f;
    spillAt((gt.u_place * vec4f(at * 3.300, 1.0)).xyz, normalize(mat3x3f(gt.u_place[0].xyz, gt.u_place[1].xyz, gt.u_place[2].xyz) * v_out), &t5_, &t6_);
    v_blue = t5_;
    v_orange = t6_;
  }
  let world: vec3f = (gt.u_place * vec4f(at * 3.300, 1.0)).xyz;
  v_world = world;
  round__gate(world);
  gl_Position = placed_gate(at);
}

var<private> a_at: vec3f;

var<private> a_out: vec3f;

// What it is made of, its part, its number.
var<private> a_what: vec3f;
