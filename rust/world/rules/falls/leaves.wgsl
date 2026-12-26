//! uses: falls

// What a leaf makes of the light that falls on it, one text for every tree, bush, card and crown from afar (docs/rust-plan/22-how-plants-look builds on it); a stone's too,
// as wood (`foliage` 0).

// How much of the sun it has by how it faces it.
fn litFacing(facing: f32, foliage: f32) -> f32 {
  return select(smoothstep(-0.05, 0.6, facing), smoothstep(-0.25, 0.75, facing), foliage > 0.5);
}

// `d`, `litFacing`; `ao`, how much light is left in its crown; `through`, how far the eye looks to the sun.
fn litLight(l: Falls_, col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = l.ambient * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + l.direct * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (A leaf glows yellow-green only where the sun is behind it. Until 2026-12-25 every sunlit leaf did, and its colours were a tenth stronger than its
  // ground's: docs/rust-plan/22-how-plants-look, PL2.)
  c += col * l.direct * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * l.ground * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}

// How much of the sky's light is left inside a plant at a corner, kept as its way out's length (forms/src/flora/shut.rs, 0.99 at the most); 2 where it is not:
// lit by its ball still. As `litLight` takes it (a half is none left there): its leaves pass some on to each other, so it is never all gone.
fn keptOf_(out: vec3f) -> f32 {
  let left: f32 = length(out);
  return select(left, 2.0, left > 0.995);
}
fn keptShade_(left: f32) -> f32 {
  return 2.0 * mix(0.28, 1.0, left) - 1.0;
}

// What of it the eye has. `its`: a leaf's own, how its sheet leans there and how much of the light its folds keep from it: nought for all yet.
fn litTree(l: Falls_, col: vec3f, n: vec3f, foliage: f32, ao: f32, its: vec4f, way: vec3f, open_: f32) -> vec3f {
  let faces: vec3f = n + its.xyz;
  return litLight(l, col, litFacing(dot(faces, l.to), foliage), faces.y, foliage, ao * (1.0 - its.w), max(dot(way, l.to), 0.0), open_);
}
