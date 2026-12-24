// How a place's land lies, as its map's squares tell it (tile.wgsl `uphillAt`, `g_over`; rust-plan/18, A5): what its relief is laid by. A world's ridges
// stand where its streams leave them, in its squares; its relief roughens them, nothing on a stream's bed, all of it on a ridge, its side valleys and its
// gullies running down the squares' own slopes. Told with its map (made/globe.wgsl `mapAt`, `lieAt`, made/pieces.wgsl `lieThere`); not told: level, as high
// as the mean.

// The way up its slope, rise over run, on the land's frame; how high it stands over its stream's bed, 0 to 1, and m; how high its map has it, m.
var<private> uphill_: vec3f = vec3f(0.0);
var<private> overBed_: f32 = 0.75;
var<private> bedUnder_: f32 = 600.0;
var<private> mapHigh_: f32 = 0.0;
// The same of a map with no squares there, as a square tells it: its slope lies along the ground, so what it has out of it, along the way there from the
// planet's middle (q), is how high it stands over its bed, km.
fn levelAt_(q: vec3f) -> vec4f {
  return vec4f(0.6 * q, 0.75);
}

// So much of what it climbs from its stream, m, never more than so much: with it, how that grows as it climbs.
fn climbed_(by: f32, most: f32) -> vec2f {
  let k: f32 = 1.0 / (1.0 + by * bedUnder_ / max(most, 1e-3));
  return vec2f(by * bedUnder_ * k, by * k * k);
}
// The layers of the squares' picture that hold it: past their land's, their water's and their rivers'.
const LIES_: i32 = 640;
