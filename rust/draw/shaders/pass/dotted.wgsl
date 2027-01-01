//! uses: dots_told

struct Told { @location(0) on: vec4u, @location(1) its: vec4u, @location(2) light: vec4u, @location(3) rest: vec4u }
// A far tree's point: what it was told, kept (draw/src/dotted.rs). Nought where there is none, or none seen.
@fragment
fn pixels(in: Telling) -> Told { return Told(in.on, in.its, in.light, in.rest); }
