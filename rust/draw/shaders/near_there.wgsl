//! uses: bound, smoothing_told

// How near what a point of the window shows is (piece.wgsl `placed`; 0, the sky), by the depth the frame was drawn with: at fewer points than the window has, it may be
// (draw/src/pictures.rs, `Size`). Between its points evenly along one surface, as a plane goes over the window; at an edge, the nearest one's, or a thing would end in a slope.
const EDGE_: f32 = 0.9;
fn nearThere_(p: vec2i, window: vec2i) -> f32 {
  let size = vec2i(textureDimensions(u_onceDepth));
  let last = size - 1;
  if (all(size == window)) { return textureLoad(u_onceDepth, clamp(p, vec2i(0), last), 0); }
  let on = (vec2f(p) + 0.5) * vec2f(size) / vec2f(window) + smoothing.aside;
  let k = vec2i(floor(on - 0.5));
  let by = fract(on - 0.5);
  let a = textureLoad(u_onceDepth, clamp(k, vec2i(0), last), 0);
  let b = textureLoad(u_onceDepth, clamp(k + vec2i(1, 0), vec2i(0), last), 0);
  let c = textureLoad(u_onceDepth, clamp(k + vec2i(0, 1), vec2i(0), last), 0);
  let d = textureLoad(u_onceDepth, clamp(k + vec2i(1, 1), vec2i(0), last), 0);
  if (min(min(a, b), min(c, d)) < EDGE_ * max(max(a, b), max(c, d))) { return select(select(a, b, by.x >= 0.5), select(c, d, by.x >= 0.5), by.y >= 0.5); }
  return mix(mix(a, b, by.x), mix(c, d, by.x), by.y);
}
