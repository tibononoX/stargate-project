// In the place of rings: no ground read from what is kept of it. For the program that paints the walls of rock (pass/walls.wgsl; no ring holds a wall, and three pictures less are bound), and for the editor's texture viewer, whose ground is worked out where it is seen.
fn ringFor(p: vec2f, narrow: f32) -> i32 { return -1; }
fn ringChance(p: vec2f) -> f32 { return 0.0; }
fn ringColour(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec4f { return vec4f(0.0); }
fn ringShape(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec4f { return vec4f(0.0); }
fn ringMore(k: i32, p: vec2f) -> vec2f { return vec2f(0.0); }
fn ringMoreSeen(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec2f { return vec2f(0.0); }
fn ringDown(k: i32, p: vec2f) -> f32 { return 1.0; }
fn ringOpen(k: i32, p: vec2f, depth: f32, px: f32) -> f32 { return 1.0; }
fn ringPast_(k: i32, a: vec2f, b: vec2f) -> i32 { return k; }
fn stoodAt_(p: vec2f, berm: bool, lips: vec4i, left: f32) -> f32 { return 0.0; }
fn lowBy_(p: vec2f, lips: vec4i, left: f32) -> f32 { return 1.0; }
fn lipMet(p: vec2f, off: f32) -> bool { return true; }
fn bermMet(p: vec2f, off: f32) -> bool { return false; }
fn ringWide_(k: i32) -> bool { return false; }
fn ringWideFrom_(k: i32) -> i32 { return -1; }
fn ringFar_(colour: vec4f, shape: vec4f, gone: f32) -> vec3f { return vec3f(0.0); }
