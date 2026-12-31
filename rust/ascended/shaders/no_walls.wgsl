// In the place of walls: no paint of a wall of rock is kept, a piece of ground is painted whole.
const WALLS_ONLY_: bool = false;
struct WallPaint_ { c: vec3f, leans: vec3f, wet: f32, wood: f32, crowns: vec4f, there: bool }
fn wallPaint_(p: vec2i) -> WallPaint_ { return WallPaint_(vec3f(0.0), vec3f(0.0), 0.0, 0.0, vec4f(0.0), false); }
fn wallKeep_(c: vec3f, leans: vec3f, wet: f32, wood: f32, crowns: vec4f) {}
