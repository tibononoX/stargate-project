// The water simulated near the eye, as it is read (docs/rust-plan/28-water/07, WA12): 512 by 512 points half a metre apart that stay where they are on the eye's chart as it goes, each
// row and column written over by those that come in on the other side (pass/ran.wgsl; world/src/moment/ran.rs `Ask`).
struct RanAsk_ { first: vec4i, eye: vec4f, stood: vec4f, step: vec4f, comes: vec4f, loses: vec4f, steps: vec4u }
@group(3) @binding(172) var<uniform> ranAsk_: RanAsk_;
@group(3) @binding(173) var u_ran: texture_2d<f32>;
const RAN_SIDE_: i32 = 512;
const RAN_APART_: f32 = 0.5;
// Past so far from its middle, m, none of it is seen: the ruled waves alone from there.
const RAN_REACH_: f32 = 118.0;
