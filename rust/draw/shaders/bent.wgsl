// Light past a black hole, for all that draw one: the sky's pass (close.wgsl) and the star map (map/hole.wgsl). It stays in one plane, so its path is one number by its angle
// round the hole: one over how far it is, the hole's radius 1. Left alone that number swings as a pendulum does, which is exact in one turn; the hole's pull is laid on in
// kicks between the turns (Chin's rule of the fourth order).
// Sixteen turns take it half round: its bend is off by a hundredth at the very edge of the shadow, by less than a thousandth past it. One turn, radians; its cosine, its sine.
const BENT_TURN: f32 = 0.19634954;
const BENT_C: f32 = 0.98078528;
const BENT_S: f32 = 0.19509032;

// Where it meets the plane of a disc, the first time and the second: how far out (0: it does not), and how that number goes there; the angle it leaves at (-1: it is lost in the hole).
struct HolePath_ { first: vec2f, second: vec2f, end: f32 }
// `u`: one over how far it begins; `goes`: how that changes by its angle there; `cut`: the angle at which it first meets the disc's plane, 0 to half a turn.
fn holePath_(u_in: f32, goes: f32, cut: f32) -> HolePath_ {
  var out_ = HolePath_(vec2f(0.0), vec2f(0.0), -1.0);
  var u = u_in;
  var w = goes + 0.5 * BENT_TURN * u * u;
  var next = cut;
  for (var i = 0; i < 48; i++) {
    let at = f32(i) * BENT_TURN;
    if (next <= at + BENT_TURN) {
      let c = cos(next - at);
      let s = sin(next - at);
      let there = u * c + w * s;
      if (there > 0.0) {
        let met = vec2f(1.0 / there, w * c - u * s);
        if (next == cut) { out_.first = met; } else { out_.second = met; }
      }
      next = select(100.0, cut + 3.1415927, next == cut);
    }
    let after = u * BENT_C + w * BENT_S;
    if (after <= 0.0) {
      out_.end = at + atan2(u, -w);
      return out_;
    }
    w = w * BENT_C - u * BENT_S;
    u = after;
    if (u > 1.0) { return out_; }
    // (Two thirds of its pull in the middle of a step, with how that pull itself changes; a sixth at each end.)
    w += select(BENT_TURN, 2.0 * BENT_TURN * (1.0 + 0.5 * BENT_TURN * BENT_TURN * u), i % 2 == 0) * u * u;
  }
  return out_;
}
// The third time it meets the disc, once round and more: a ring too thin to be met by pixels, so it is told: how much of a pixel it takes, and how far out on the disc it is.
// `b`: how far beside the hole the look would pass; `wide`: a pixel there; `cut`, as above; `outer`: the disc's radius. (Each turn round brings it e to that angle's power nearer
// to the shadow's edge, 2.598; the numbers from the exact sum, 3 to 60 out, within a hundredth.)
fn holeRing_(b: f32, wide: f32, cut: f32, outer: f32) -> vec2f {
  let wound = exp(cut + 6.2831853);
  let from_ = max((b - 0.5 * wide - 2.598076) * wound, 15.4);
  let to_ = min((b + 0.5 * wide - 2.598076) * wound, 41.0 - 110.0 / (outer + 1.4));
  return vec2f(max(0.0, to_ - from_) / (wide * wound), 110.0 / (41.0 - clamp(0.5 * (from_ + to_), 15.4, 40.9)) - 1.4);
}
