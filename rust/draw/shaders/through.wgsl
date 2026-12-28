//! uses: bound

// Through the gate's water (draw/src/through.rs; docs/wormhole-plan/in-and-out.md): where the eye is, what of a thing in the water is cut away, the
// outline left in it. All in the gate's own frame: x to its side, y over its ground, z before it, m.
struct Through {
  // 1 where the eye is past the water; how much the place behind it is all the eye sees; how far its streaks have drifted, m; 1 where the water is open.
  eye: vec4f,
  // How high the water's middle is; its radius, m; how the person is cut, and the ship one is in (`cutAway_`).
  ring: vec4f,
  // The outline: how much of its time is gone, 0 to 1.
  left: vec4f,
  // Its limbs, each a line from here to there in the water; how thick each is, m.
  limbs: array<vec4f, 16>,
  thick: array<vec4f, 4>,
  // The water stirred by what is in it: how much; since when, s; from one's own eyes, 1; `w`: its radius, m (`stirred.wgsl`). Each limb's cut in it, a line; how thick each is; how
  // much each stirs it.
  stir: vec4f,
  across: array<vec4f, 16>,
  wide: array<vec4f, 4>,
  strong: array<vec4f, 4>,
  // How high the ground is along the water, evenly from its left edge to its right, m.
  ground: array<vec4f, 4>,
  // The place's look (`through.rs`, `Look`): its pale, its streaks', its brightest and the water's back's colours; with each: how much its streaks deepen it, how
  // much its light brightens it, how much of him it lies over, how bright the water's edge is.
  pale: vec4f,
  streak: vec4f,
  bright: vec4f,
  back: vec4f,
}
@group(3) @binding(126) var<uniform> thr: Through;

// How high the ground is drawn under the water, so far to the side of its middle, m.
fn groundBy_(x: f32) -> f32 {
  let k = clamp((0.5 + 0.5 * x / 2.6005) * 15.0, 0.0, 14.999);
  let i = i32(k);
  return mix(thr.ground[i / 4][i % 4], thr.ground[(i + 1) / 4][(i + 1) % 4], fract(k));
}

// Whether a point of a thing is cut away: nothing that crosses the water shows on its other side (the owner, 2026-12-25). `how`: 0, it is not in the water; 1, it
// goes in from before it, and is seen only on the eye's own side of it; 2, it is behind the gate, and nothing of it comes out of the water's face.
fn cutAway_(p: vec3f, how: f32) -> bool {
  if (how < 0.5) { return false; }
  if (how > 1.5) { return p.z > 0.0; }
  return (p.z < 0.0) != (thr.eye.x > 0.5);
}
