//! uses: bound, made/blocks

// The gate, by its model's corners (forms::gate): a ninth of its frame nine times round, that ninth's side, its ring of signs, its back; then the
// lines engraved in them. What it is told, as today's `GateWorld.draw` tells it: all that its front has (and its side) and all that its back has,
// then, for each thing drawn (a ninth, the ring), how far round it is turned and how far its chevron has slid, which it is and how its chevron is
// lit. A thing drawn bears its number among those (draw/src/gate.rs).
const GATE_DRAWN: u32 = 28u;
// The signs of its ring, and how many fours of them its block has.
const GATE_SIGNS: i32 = 39;
const SIGN_FOURS: u32 = 10u;
struct Gates {
  front: Gate,
  back: Gate,
  turned: array<vec4f, GATE_DRAWN>,
  which: array<vec4f, GATE_DRAWN>,
  // How bright each sign glows, by its slot: those of the address one goes to (forms/src/gate/told/called.rs).
  signs: array<vec4f, SIGN_FOURS>,
}
@group(3) @binding(70) var<uniform> gatesOf: Gates;
var<private> gt: Gate;
// What the one drawn now is told: its side's, then its own.
fn gateTold(drawn: f32) {
  let i: u32 = min(u32(drawn + 0.5), GATE_DRAWN - 1u);
  let own: vec4f = gatesOf.which[i];
  if (own.z > 0.0) {
    gt = gatesOf.front;
  } else {
    gt = gatesOf.back;
  }
  gt.u_turn = gatesOf.turned[i].xy;
  gt.u_slid = gatesOf.turned[i].zw;
  gt.u_sector = own.x;
  gt.u_lit = own.y;
}

// The light of a sign of the address one goes to, painted, where `own_` is on the ring (its own frame, unturned; radii); `stroke_`: on the sign itself; `wide_`: a pixel there.
// Blue, as the DHD's next key: never a chevron's orange. A soft light on the stone round it; from afar, its strokes under a pixel, one glow as wide as it.
fn called_(own_: vec2f, stroke_: bool, wide_: f32) -> vec3f {
  let step_: f32 = 6.2831853 / f32(GATE_SIGNS);
  let nth_: i32 = (i32(round(atan2(own_.x, own_.y) / step_)) + GATE_SIGNS) % GATE_SIGNS;
  let level_: f32 = gatesOf.signs[nth_ / 4][nth_ % 4];
  if (level_ <= 0.0) {
    return vec3f(0.0);
  }
  let a_: f32 = f32(nth_) * step_;
  let q_: vec2f = vec2f(own_.x * cos(a_) - own_.y * sin(a_), own_.x * sin(a_) + own_.y * cos(a_) - 0.8683);
  let off_: f32 = length(q_ / vec2f(0.047, 0.037));
  let round_: f32 = 1.0 - smoothstep(0.2, 1.7, off_);
  let near_: f32 = select(0.32 * round_ * round_, 1.0, stroke_);
  let afar_: f32 = 0.9 * round_;
  return mix(CALLED_BLUE_, CALLED_ICE_, smoothstep(0.7, 1.0, level_)) * (level_ * mix(near_, afar_, smoothstep(0.004, 0.014, wide_)));
}
const CALLED_BLUE_: vec3f = vec3f(0.3, 0.7, 1.0);
const CALLED_ICE_: vec3f = vec3f(0.68, 0.92, 1.0);

// A corner as it is kept (its place, its way out; what it is made of, its part, its number), then which of those drawn it is of; and what a corner
// passes to its pixels.
struct GateCorner {
  @location(0) a_at: vec3f,
  @location(1) a_out: vec3f,
  @location(2) a_what: vec3f,
  @location(3) drawn: f32,
}
struct GateSeen {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_at: vec3f,
  @location(1) v_own: vec2f,
  @location(2) v_grain: vec2f,
  @location(3) @interpolate(flat) v_color: vec3f,
  @location(4) v_out: vec3f,
  @location(5) @interpolate(flat) v_part: vec2i,
  @location(6) v_air: vec4f,
  @location(7) v_shine: vec4f,
  @location(8) v_world: vec3f,
  @location(9) @interpolate(flat) drawn: f32,
}
// A line engraved (its two ends, how deep and wide and light, how far its other end lies), four corners each; which of those drawn it is of.
struct GateLine {
  @builtin(vertex_index) corner: u32,
  @location(0) a_ends: vec4f,
  @location(1) a_how: vec4f,
  @location(2) a_far: f32,
  // Where its neighbour at each end leads (that end itself: it has none).
  @location(4) a_before: vec3f,
  @location(5) a_after: vec3f,
  @location(3) drawn: f32,
}
struct GateCut {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_how: vec2f,
  @location(1) v_off: f32,
  @location(2) v_half: f32,
  @location(3) v_air: vec4f,
  @location(4) v_shine: vec4f,
  @location(5) v_world: vec3f,
  @location(6) @interpolate(flat) drawn: f32,
}
