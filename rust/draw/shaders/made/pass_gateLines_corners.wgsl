// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

// The way between two pieces that meet, one going `d`, the next `e`: along the middle of their turn. None (0) where they turn back on one another.
fn midway_(d: vec2f, e: vec2f) -> vec2f {
  let sum: vec2f = d + e;
  return select(vec2f(0.0), normalize(sum), dot(sum, sum) > 0.5);
}

// Where a place of the gate falls on the picture, px from its middle.
fn pixel_gateLines(p: vec4f) -> vec2f {
  return p.xy / p.w * gt.u_size * 0.5;
}

fn main_() {
  let moves: i32 = i32(a_how.w) / 2;
  let fine: f32 = a_how.w - 2.0 * f32(moves);
  let last: bool = gl_VertexID > 1;
  let from_: vec2f = turned_gateLines(slid(a_ends.xy, moves));
  let to: vec2f = turned_gateLines(slid(a_ends.zw, moves));
  // This end of it, and its neighbour's place past it.
  let end_: vec2f = select(from_, to, last);
  let high: f32 = select(a_how.x, a_far, last);
  let past_: vec3f = select(a_before, a_after, last);
  let goes: vec2f = turned_gateLines(slid(past_.xy, moves));
  let met: bool = distance(goes, end_) + abs(past_.z - high) > 1e-6;
  // (On the gate's own face: its way, and its way at this end, the middle of a gentle turn's.)
  let own: vec2f = normalize(to - from_ + vec2f(1e-7, 0.0));
  let on: vec2f = normalize(select(end_ - goes, goes - end_, last) + vec2f(1e-7, 0.0));
  let gentle: bool = met && dot(own, on) > 0.8;
  let turns: vec2f = select(own, midway_(own, on), gentle);
  // A groove's far side, where the light falls, is just past it.
  let right: vec2f = vec2f(turns.y, -turns.x);
  let facing: f32 = dot(right, gt.u_from.xy) / max(length(gt.u_from.xy), 0.3);
  var light: f32 = a_how.z;
  var at_: vec2f = end_;
  if (light > 10.0) {
    light = 1.0 + (light - 11.0) * smoothstep(0.1, 0.6, abs(facing)) * gt.u_cut.z;
    at_ -= right * sign(facing) * (0.00045 + 0.0006 * gt.u_cut.y) / max(dot(turns, own), 0.5);
  } else {
    light = 1.0 + (light - 1.0) * select(gt.u_cut.x, gt.u_cut.w, light > 1.0);
  }
  let a: vec4f = placed_gateLines(vec3f(from_, a_how.x + 0.0005));
  let b: vec4f = placed_gateLines(vec3f(to, a_far + 0.0005));
  let n: vec4f = placed_gateLines(vec3f(goes, past_.z + 0.0005));
  let end: vec4f = placed_gateLines(vec3f(at_, high + 0.0005));
  lined((gt.u_place * vec4f(vec3f(end_, high) * 3.300, 1.0)).xyz);
  if (min(min(a.w, b.w), end.w) < 0.05) {
    gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
    return;
  }
  let pa: vec2f = pixel_gateLines(a);
  let pb: vec2f = pixel_gateLines(b);
  let along: vec2f = normalize(pb - pa + vec2f(1e-5, 0.0));
  let side: f32 = select(1.0, -1.0, (gl_VertexID & 1) == 0);
  let px: f32 = gt.u_px / end.w;
  let half_: f32 = abs(a_how.y) * px * select(1.0, gt.u_cut.y, light < 1.0);
  // A line thinner than most of a pixel is drawn fainter, not thinner; a fine one only comes in as the gate is big.
  let wide: f32 = max(half_, 0.4);
  v_how_gateLines = vec2f(light, min(1.0, half_ / 0.4) * mix(1.0, smoothstep(150.0, 480.0, px), fine));
  v_half = wide;
  v_off = side * (wide + 0.5);
  // Its end: cut along the middle of its turn, where its neighbour is cut too, so that neither lies on the other; or square, a little longer, but along a curve.
  var widthways_: vec2f = vec2f(-along.y, along.x);
  var more: f32 = select(select(-0.3, 0.3, last) * wide, 0.0, a_how.y < 0.0);
  if (met && n.w > 0.05) {
    let p: vec2f = select(pa, pb, last);
    let q: vec2f = pixel_gateLines(n);
    let middle: vec2f = midway_(along, normalize(select(p - q, q - p, last) + vec2f(1e-5, 0.0)));
    let square: f32 = dot(middle, along);
    if (square > 0.35) {
      widthways_ = vec2f(-middle.y, middle.x) / square;
      more = 0.0;
    }
  }
  let at: vec2f = pixel_gateLines(end) + along * more + widthways_ * v_off;
  gl_Position = vec4f(at / (gt.u_size * 0.5) * end.w, end.zw);
}

var<private> a_how: vec4f;

var<private> a_ends: vec4f;

var<private> a_far: f32;

var<private> a_before: vec3f;

var<private> a_after: vec3f;
