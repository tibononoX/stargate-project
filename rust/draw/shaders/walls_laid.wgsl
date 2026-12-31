//! uses: bound

// In the place of `walls` in the pass that lays the walls' paint (pass/walls.wgsl): nothing is laid yet, and what the land's program painted is told here, then nothing more of it.
const WALLS_ONLY_: bool = true;

struct WallPaint_ { c: vec3f, leans: vec3f, wet: f32, wood: f32, crowns: vec4f, rock: f32, there: bool }

fn wallPaint_(p: vec2i) -> WallPaint_ { return WallPaint_(vec3f(0.0), vec3f(0.0), 0.0, 0.0, vec4f(0.0), 0.0, false); }

var<private> wall0_: vec4f = vec4f(0.0);
var<private> wall1_: vec4f = vec4f(0.0);
var<private> wall2_: vec4f = vec4f(0.0);
var<private> wall3_: vec4f = vec4f(0.0);

fn wallKeep_(c: vec3f, leans: vec3f, wet: f32, wood: f32, crowns: vec4f, rock: f32) {
  let by: vec3f = clamp(0.5 + 0.25 * leans, vec3f(0.0), vec3f(1.0));
  wall0_ = vec4f(sqrt(clamp(0.5 * c, vec3f(0.0), vec3f(1.0))), by.y);
  wall1_ = vec4f(by.xz, 0.0, 0.0);
  wall2_ = vec4f(wet, wood, 1.0, rock);
  wall3_ = clamp(crowns * vec4f(1.0, 1.0, 0.5, 1.0), vec4f(0.0), vec4f(1.0));
}
