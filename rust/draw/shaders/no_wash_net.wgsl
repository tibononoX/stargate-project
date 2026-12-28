//! uses: world

// Where the points are too far apart for a desert's washes (over 80 m, forms.wgsl `openForms_`): none of their ways (world/rules/washNet.wgsl).
var<private> washIn_: f32 = 0.0;
var<private> washKeeps_: f32 = 0.0;
var<private> washThread_: f32 = 0.0;
var<private> washHead_: f32 = 0.0;
fn washNet_(bent: vec2f, up: vec2f, n: i32, salt: i32, heads: bool, swells: f32, px: f32) {}
