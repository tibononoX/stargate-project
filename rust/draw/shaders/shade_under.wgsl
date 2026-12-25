// The shade a plant near keeps on its ground (docs/rust-plan/22-how-plants-look, PL3): the sky's light it takes, by its own cover seen from above, as its
// pictures have it (draw/src/specks.rs): ragged and soft, never an oval; the sun's is the shadow maps'. Laid over the land alone, once that is lit.
struct Under_ {
  @builtin(position) at: vec4f,
  // The way there from the eye, a metre ahead of it.
  @location(0) way: vec3f,
  // Its foot, how far round it reaches; its middle (x and z) and its ground's slope along x and z; its turn (cos, sin), its kind, how much of it is drawn.
  @location(1) @interpolate(flat) foot: vec4f,
  @location(2) @interpolate(flat) middle: vec4f,
  @location(3) @interpolate(flat) how: vec4f,
}
// How far over and under its foot's slope ground still is under it, m.
fn underHigh_(r: f32) -> f32 { return 0.15 + 0.25 * min(r, 1.6); }
