//! uses: bound

// The paint of a wall of rock, and of the ground past the rings, laid by a pass of its own just before the land's light and kept from frame to frame (pass/walls.wgsl): the walls stand
// too steep for the rings the ground is kept in (rings.wgsl), and to paint them anew at each frame was a third of a frame beside a cliff; the ground from some hundreds of metres up has
// none either. Its light is worked out as it was.
// Four layers: its colour (the root of half of it) and how its small bumps tilt it up; how they tilt it along, by four, about a half, and how far ahead it is; how wet it is, how
// much of a wood stands over it, whether it is laid there at all, how much of a wall of rock it is; how much of it is crowns seen from far, how much their floor, by two how close those crowns stand, and how many are firs.
@group(3) @binding(58) var u_walls: texture_2d_array<f32>;

// Whether this program is the one that lays it: `walls_laid.wgsl` stands in this one's place there.
const WALLS_ONLY_: bool = false;

struct WallPaint_ { c: vec3f, leans: vec3f, wet: f32, wood: f32, crowns: vec4f, rock: f32, there: bool }

fn wallPaint_(p: vec2i) -> WallPaint_ {
  let more: vec4f = textureLoad(u_walls, p, 2, 0);
  if (more.z < 0.9) {
    return WallPaint_(vec3f(0.0), vec3f(0.0), 0.0, 0.0, vec4f(0.0), 0.0, false);
  }
  let a: vec4f = textureLoad(u_walls, p, 0, 0);
  let b: vec4f = textureLoad(u_walls, p, 1, 0);
  return WallPaint_(2.0 * a.xyz * a.xyz, 4.0 * (vec3f(b.x, a.w, b.y) - 0.5), more.x, more.y, textureLoad(u_walls, p, 3, 0) * vec4f(1.0, 1.0, 2.0, 1.0), more.w, true);
}
fn wallKeep_(c: vec3f, leans: vec3f, wet: f32, wood: f32, crowns: vec4f, rock: f32) {}
