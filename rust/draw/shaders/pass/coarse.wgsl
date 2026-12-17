//! uses: craters, made/globe, made/inputs, made/pass_relief, world

var<private> gl_FragCoord: vec4f;

// The coarsest pieces, wide on the screen from far out: their normal with their finer relief, worked out where it is seen, a page's points being wider than a
// pixel; and how fresh their craters are. Over the window, not as they are drawn: a heavy program runs again along each triangle's edges.
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec2u {
  gl_FragCoord = at;
  main_();
  var fresh: f32 = 0.0;
  if (world_.craterRule_.x > 0.0 && world_.craterRule_.y < 1e-3) {
    let d: vec3f = normalize(v_way);
    fresh = craterFresh(v_q, d, g_lie.z, max(g_L * 0.7, 0.0005)) * smoothstep(20.0, 50.0, world_.R_ * angleOf(length(d.xz), d.y));
  }
  return vec2u(o, bitcast<u32>(fresh));
}
