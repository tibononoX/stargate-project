//! uses: tiles, smoothing_told

// The tiles of the window that may hold a wall of rock (the last of the sorted lists, pass/sort.wgsl WALLS), a square each: one in nine painted anew at each frame
// (pass/walls.wgsl), the others kept (pass/walls_kept.wgsl). `anew`: which of the two asks; the other's are drawn nowhere.
fn wallTile_(corner: u32, n: u32, anew: bool) -> vec4f {
  let of_ = tiles[13u * (arrayLength(&tiles) / 14u) + n];
  let tile = vec2u(of_.x & 65535u, of_.x >> 16u);
  let turn_ = (tile.x + 4u * tile.y + u32(abs(smoothing.walls))) % 9u == 0u;
  if (turn_ != anew) { return vec4f(2.0, 2.0, 0.0, 1.0); }
  let p = 8.0 * vec2f(tile + vec2u(corner & 1u, (corner >> 1u) & 1u));
  let size = vec2f(textureDimensions(u_g));
  return vec4f(p.x / size.x * 2.0 - 1.0, 1.0 - p.y / size.y * 2.0, 0.0, 1.0);
}
