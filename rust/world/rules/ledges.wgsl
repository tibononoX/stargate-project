//! uses: hash, lattice, world

// Its steep slopes' hard and soft layers of rock (rust-plan/13, N2: "ledges where hard layers of rock crop out; scree under cliffs"): the land's own height
// is laid in layers, some 52 m thick and 14 m within those, each with its own hardness; on a steep slope a hard one stands as a cliff, the slope over
// and under it lies back. Which layers show changes along the slope (two of the relief's own soft lattices, some 620 and 210 m), so that a cliff is a few hundred
// metres long, ends, and another begins higher or lower: no line runs round a whole hill. As much over the slope as under it, and gone once a pixel is
// too wide: seen from far the land stands where it stood. (A cliff's face is a fifth to a third of its layer across: kept to cells as wide as the layer itself,
// a mesh drew each as a row of dashes, 2026-12-23.)
const LAYER_: array<f32, 2> = array<f32, 2>(52.0, 14.0);

// How far under its cliff's foot a place lies on the slope it feeds, 0 to 1: where its fallen stones come to rest.
var<private> scree_: f32 = 0.0;
// How much of it is the cliff itself, 0 to 1.
var<private> cliff_: f32 = 0.0;

// A height h over its map on a slope so steep (its square), so far along each soft lattice (0 to 1): what its layers add to it, m, then how much steeper it is there, a share.
fn ledgesOf(h: f32, sq: f32, along: vec2f, px: f32) -> vec2f {
  scree_ = 0.0;
  cliff_ = 0.0;
  let steep: f32 = world_.gullies_ * smoothstep(0.12, 0.45, sq);
  var add: vec2f = vec2f(0.0);
  if (steep <= 0.0 || lost(px, 80.0) >= 1.0) {
    return add;
  }
  for (var k: i32 = 0; k < 2 + lattices.zero; k++) {
    let L: f32 = LAYER_[k];
    // (Tilted and gently bent, up to some 15 m in 100: no line runs level round a hill.)
    let x: f32 = (h + add.x + 90.0 * (along.x - 0.5)) / L;
    let layer: f32 = floor(x);
    let f: f32 = x - layer;
    let own: vec3i = vec3i(i32(layer), k, 0);
    let there: f32 = abs(2.0 * fract((4.0 - 1.5 * f32(k)) * select(along.y, along.x, k == 0) + one3(own, 3120)) - 1.0);
    let hard: f32 = steep * smoothstep(0.3, 0.8, there) * smoothstep(0.55, 0.85, one3(own, 3121)) * (1.0 - lost(px, 0.3 * L));
    if (hard <= 0.0) {
      continue;
    }
    // (Its foot and its top lie back to two fifths of the slope, its middle third stands some three times as steep.)
    let b: f32 = clamp((f - 0.32) / 0.36, 0.0, 1.0);
    let rise: f32 = b * b * (3.0 - 2.0 * b);
    let steeper: f32 = 0.6 * (6.0 * b * (1.0 - b) / 0.36 - 1.0) * hard;
    add = vec2f(add.x + 0.6 * L * (rise - f) * hard, add.y + steeper * (1.0 + add.y));
    cliff_ = max(cliff_, hard * smoothstep(0.0, 0.25, b) * smoothstep(0.0, 0.25, 1.0 - b));
    scree_ = max(scree_, hard * smoothstep(0.05, 0.3, f) * (1.0 - smoothstep(0.32, 0.4, f)));
  }
  return add;
}
