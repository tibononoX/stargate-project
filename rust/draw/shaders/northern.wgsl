//! uses: bound, made/blocks, made/globe

// The northern lights as they are shown (the owner, 2026-12-25: "Aurora borealis can be bumped visually and follow their colors", of them told as faint as they are and
// greyed by the eye's night sight, `rodded`). Stronger, and in the colours of their own gases, as a camera left open has them. Their picture is their true light (pass/aurora),
// and so is what they cast on the land.
const STRONGER_: f32 = 12.0;
// Never past so much light in the eye's units: a strong one keeps its colour, where the eye's curve would pale it.
const RICHEST_: f32 = 1.3;

// Their light in the eye, for the scene's picture: laid over what is there by `lightOver`, after its night sight.
fn northernSeen_(light: vec3f) -> vec3f {
  let much_: vec3f = STRONGER_ * max(light, vec3f(0.0));
  let held_: vec3f = much_ / (1.0 + max(much_.x, max(much_.y, much_.z)) / RICHEST_);
  if (inLight()) { return held_; }
  return encoded(curved(held_));
}
