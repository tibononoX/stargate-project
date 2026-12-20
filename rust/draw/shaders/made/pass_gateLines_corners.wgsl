// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

fn main_() {
  let moves: i32 = i32(a_how.w) / 2;
  let fine: f32 = a_how.w - 2.0 * f32(moves);
  var from_: vec2f = turned_gateLines(slid(a_ends.xy, moves));
  var to: vec2f = turned_gateLines(slid(a_ends.zw, moves));
  // A groove's far side, where the light falls, is just past it.
  let right: vec2f = normalize(vec2f(to.y - from_.y, from_.x - to.x) + vec2f(0.0, 1e-7));
  let facing: f32 = dot(right, gt.u_from.xy) / max(length(gt.u_from.xy), 0.3);
  var light: f32 = a_how.z;
  if (light > 10.0) {
    light = 1.0 + (light - 11.0) * smoothstep(0.1, 0.6, abs(facing)) * gt.u_cut.z;
    let past: vec2f = right * sign(facing) * (0.00045 + 0.0006 * gt.u_cut.y);
    from_ -= past;
    to -= past;
  } else {
    light = 1.0 + (light - 1.0) * select(gt.u_cut.x, gt.u_cut.w, light > 1.0);
  }
  let a: vec4f = placed_gateLines(vec3f(from_, a_how.x + 0.0005));
  let b: vec4f = placed_gateLines(vec3f(to, a_far + 0.0005));
  lined((gt.u_place * vec4f(select(vec3f(from_, a_how.x), vec3f(to, a_far), gl_VertexID > 1) * 3.300, 1.0)).xyz);
  if (min(a.w, b.w) < 0.05) {
    gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
    return;
  }
  let pa: vec2f = a.xy / a.w * gt.u_size * 0.5;
  let pb: vec2f = b.xy / b.w * gt.u_size * 0.5;
  let along: vec2f = normalize(pb - pa + vec2f(1e-5, 0.0));
  let last: bool = gl_VertexID > 1;
  let side: f32 = select(1.0, -1.0, (gl_VertexID & 1) == 0);
  let end: vec4f = select(a, b, last);
  let px: f32 = gt.u_px / end.w;
  let half_: f32 = abs(a_how.y) * px * select(1.0, gt.u_cut.y, light < 1.0);
  // A line thinner than most of a pixel is drawn fainter, not thinner; a fine one only comes in as the gate is big.
  let wide: f32 = max(half_, 0.4);
  v_how_gateLines = vec2f(light, min(1.0, half_ / 0.4) * mix(1.0, smoothstep(150.0, 480.0, px), fine));
  v_half = wide;
  v_off = side * (wide + 0.5);
  // (Its ends a little longer, but along a curve.)
  let more: f32 = select(0.3 * wide, 0.0, a_how.y < 0.0);
  let at: vec2f = select(pa - along * more, pb + along * more, last) + vec2f(-along.y, along.x) * v_off;
  gl_Position = vec4f(at / (gt.u_size * 0.5) * end.w, end.zw);
}

var<private> a_how: vec4f;

var<private> a_ends: vec4f;

var<private> a_far: f32;
