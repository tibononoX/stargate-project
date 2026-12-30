// A ship's inside seen straight from above, cut open (draw/src/cutaway.rs): what its three programs are told, and what one leaves the next.
struct Cut {
  // The middle of what is seen (along the ship, across it), one over half of what is seen each way; m.
  see: vec4f,
  // Its floor's height on the ship; how high over it it is cut; how far from its middle its rooms go; how much of it has formed.
  how: vec4f,
  // Its lines' colour, how much its hull is in hand; what is in hand, how strong its lines are; what is open; what waits to be asked again.
  line: vec4f,
  pick: vec4f,
  open: vec4f,
  wrong: vec4f,
  // Its headlight's colour, how far up it is.
  beam: vec4f,
  // The wall between its rooms: where along the ship, half as wide as its door is open whole, how far open that is.
  wall: vec4f,
  // Its headlight's strip: where along the ship, half as wide.
  head: vec4f,
  // How much too thin the air of each of its rooms is, the one fore of that wall, then the one aft; so many stripes a metre say so.
  airs: vec4f,
  // Its doors, the one between its rooms then its hatch: whether it waits to be asked again, how far open, whether it is in hand.
  doors: array<vec4f, 2>,
  // Its lamps: where, how bright; their colours, how soon they fall off.
  lamps: array<vec4f, 16>,
  tints: array<vec4f, 16>,
}
struct CutPart {
  at: mat4x4f,
  // What it is (0 its hull, 1 its rooms, 2 a door, 3 its hatch); whether what is higher is nearer the eye.
  own: vec4f,
}
@group(3) @binding(146) var<uniform> cut: Cut;
@group(3) @binding(147) var<storage, read> cutParts: array<CutPart>;
// Its rooms: which way each spot is turned, in two; how high over its floor; twice what it is and how bright its stuff.
@group(3) @binding(148) var u_cutRooms: texture_2d<f32>;
@group(3) @binding(149) var u_cutHull: texture_2d<f32>;

// How high over its floor the eye is, m (draw/src/cutaway.rs `HIGH`).
const CUT_HIGH_: f32 = 17.0;

struct CutSeen {
  @builtin(position) at: vec4f,
  @location(0) place: vec3f,
  @location(1) way: vec3f,
  @location(2) bright: f32,
  @location(3) @interpolate(flat) what: f32,
}

// A way in two numbers, and back (an octahedron unfolded).
fn cutFold_(n: vec3f) -> vec2f {
  let p = n.xy / max(abs(n.x) + abs(n.y) + abs(n.z), 1e-6);
  let over = (1.0 - abs(p.yx)) * select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
  return select(over, p, n.z >= 0.0);
}
fn cutWay_(p: vec2f) -> vec3f {
  let z = 1.0 - abs(p.x) - abs(p.y);
  let over = (1.0 - abs(p.yx)) * select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
  return normalize(vec3f(select(over, p, z >= 0.0), z));
}
