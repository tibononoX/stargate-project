//! uses: bound, made/blocks, textures/painting, textures/crystals
// What grows on a stone, whatever rock it is, 0.8 m a square: its height says how far within a crust one is, so that few or many are laid from one picture
// (ascended/shaders/faced.wgsl `facedLife_`). First its common crust, cracked in small tiles, a dark line where two met; then ("worn") its rarer one, in
// rosettes with lobes round them, the old ones bare in their middle.
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 0) {
    let at: vec2f = bent_(uv, 0.004, 44, 1301);
    let big: vec3f = thalli_(at, 8, 1302, 0.85, 0.9, 0.3, 0.0);
    let small: vec3f = thalli_(at, 21, 1306, 0.55, 0.8, 0.3, 0.0);
    let tile: Plate_ = plates_(bent_(uv, 0.002, 90, 1311), 110, 1312);
    let on_: vec3f = select(small, big, big.x > 0.0);
    let met: f32 = 1.0 - smoothstep(0.015, 0.06, on_.z);
    let gap: f32 = 1.0 - smoothstep(0.05, 0.2, tile.edge);
    return vec2f(0.56 + 0.2 * (on_.y - 0.5) + 0.22 * (tile.id - 0.5) - 0.2 * gap - 0.4 * met, max(big.x, 0.85 * small.x));
  }
  let rose: vec3f = thalli_(bent_(uv, 0.002, 70, 1321), 10, 1322, 0.75, 0.52, 0.55, 0.4);
  let fruit: f32 = bubbles_(uv, 84, 1326, 0.7) * smoothstep(0.3, 0.6, rose.x);
  let lobes: f32 = swells_(uv, 74, 1328, 2);
  return vec2f(0.5 + 0.18 * (rose.y - 0.5) + 0.2 * (1.0 - smoothstep(0.04, 0.3, rose.x)) + 0.3 * lobes - 0.22 * fruit, rose.x);
}
