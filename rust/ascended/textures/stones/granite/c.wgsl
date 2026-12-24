//! uses: bound, made/blocks, textures/painting, textures/crystals
// Peeling: sheets a finger thick come off it one under another, broken straight; what they lay on is darker and rougher; its grains quiet. Worn: the steps
// rubbed low, broad stains, a crack or two.
fn painted(uv: vec2f) -> vec2f {
  let grains: vec2f = crystals_(uv, 140, 761);
  let rough: f32 = swells_(uv, 30, 763, 3);
  let at: vec2f = bent_(bent_(uv, 0.008, 9, 765), 0.003, 44, 767);
  let first: vec2f = sheet_(at, 5, 769, 0.0);
  let next: vec2f = sheet_(at, 7, 771, 0.13);
  let stain: f32 = smoothstep(-0.05, 0.3, swells_(uv, 4, 773, 3));
  if (fr.u_paint_variant == 1) {
    let j: f32 = splits_(bent_(bent_(uv, 0.02, 5, 775), 0.004, 24, 776), 3, 777, 0.2, 2.2, 0.01);
    return vec2f(0.52 - 0.14 * stain + 0.05 * rough + 0.5 * grains.x - 0.05 * first.y - 0.24 * j, 0.5 + 0.22 * first.x + 0.5 * swells_(uv, 3, 779, 2) + 0.07 * rough + 0.35 * grains.y - 0.35 * j);
  }
  let under: vec2f = facets_(bent_(uv, 0.004, 34, 783), 12, 785, 0.32);
  let bare: f32 = 1.0 - first.x;
  return vec2f(0.5 + 0.07 * first.x + 0.06 * next.x - 0.07 * stain * bare - 0.07 * max(first.y, next.y) + 0.08 * bare * (under.y - 0.5) + 0.06 * rough + 0.5 * grains.x,
    0.5 + 0.7 * first.x + 0.6 * next.x + bare * under.x + 0.5 * swells_(uv, 4, 781, 2) + 0.12 * rough + 0.4 * grains.y);
}
