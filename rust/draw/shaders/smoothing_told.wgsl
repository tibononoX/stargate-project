//! uses: 

// Edges smoothed over frames: what its pass is told (draw/src/smooth.rs), and what else goes by the frame before (walls_far.wgsl); how it is done: smoothing.wgsl.
struct Smoothing {
  // From this frame's eye to the last one's: its turn, and how far it went, m, as the last eye had its right, up and back.
  turn: mat3x3f,
  went: vec3f,
  // 0 nothing; 1 this frame alone; 2 over the frames before; 3 the same, with no frame before.
  mode: f32,
  // The tangents of half the window's width and height, now and then; `was` nought where no frame before is known. This and the way from it are told whatever `mode` is.
  wide: vec2f,
  was: vec2f,
  // The way up, as the eye has its right, up and back.
  up: vec3f,
  // How long since the last frame, s, by the world's own clock: how far what sways has gone since.
  later: f32,
  // The same for what goes with the jumper (swift.wgsl `RIDES_`): it goes by its own way, not the land's. `ridden`: 1 where it was a frame ago is known.
  ridesTurn: mat3x3f,
  ridesWent: vec3f,
  ridden: f32,
  // How much more open the eye is than at the last frame: what was kept of it is told so.
  exposed: f32,
  // The paint of the walls of rock (pass/walls.wgsl): which frame it is, 1 to 9, over and over; under nought where none was laid at the last one.
  walls: f32,
  // How far aside this frame is seen, of its own points: what stands at a place is found so far on from it in the frame's pictures.
  aside: vec2f,
}
@group(3) @binding(40) var<uniform> smoothing: Smoothing;
