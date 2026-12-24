// In the place of rings: the viewer's ground is never read from what is kept of it, but worked out where it is seen, as the game does where no ring holds it.
fn ringFor(p: vec2f, narrow: f32) -> i32 { return -1; }
fn ringColour(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec4f { return vec4f(0.0); }
fn ringShape(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec4f { return vec4f(0.0); }
fn ringMore(k: i32, p: vec2f) -> vec2f { return vec2f(0.0); }
fn ringMoreSeen(k: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec2f { return vec2f(0.0); }
fn ringHigh(k: i32, p: vec2f) -> f32 { return 0.0; }
fn ringOpen(k: i32, p: vec2f, depth: f32, px: f32) -> f32 { return 1.0; }
fn lipMet(p: vec2f, off: f32) -> bool { return true; }
