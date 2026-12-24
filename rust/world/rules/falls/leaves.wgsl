//! uses: falls

// What a leaf makes of the light that falls on it, one text for every tree, bush, card and crown from afar (docs/rust-plan/22-how-plants-look builds on it); a stone's too,
// as wood (`foliage` 0).

// How much of the sun it has by how it faces it.
fn litFacing(facing: f32, foliage: f32) -> f32 {
  return select(smoothstep(-0.05, 0.6, facing), smoothstep(-0.25, 0.75, facing), foliage > 0.5);
}

// Before its colour is made a little richer: `d`, `litFacing`; `ao`, how much light is left in its crown; `through`, how far the eye looks to the sun.
fn litLight(l: Falls_, col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = l.ambient * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + l.direct * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3f(1.12, 1.14, 0.7) + col * l.direct * vec3f(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * l.direct * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * l.ground * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}

fn richer(c: vec3f) -> vec3f {
  return max(mix(vec3f(dot(c, vec3f(0.3, 0.59, 0.11))), c, 1.1), vec3f(0.0));
}

// What of it the eye has. `its`: a leaf's own, how its sheet leans there and how much of the light its folds keep from it: nought for all yet.
fn litTree(l: Falls_, col: vec3f, n: vec3f, foliage: f32, ao: f32, its: vec4f, way: vec3f, open_: f32) -> vec3f {
  let faces: vec3f = n + its.xyz;
  return richer(litLight(l, col, litFacing(dot(faces, l.to), foliage), faces.y, foliage, ao * (1.0 - its.w), max(dot(way, l.to), 0.0), open_));
}
