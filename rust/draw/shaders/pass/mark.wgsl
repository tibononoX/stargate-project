//! uses: tiles

override KIND: u32 = 7u;

@vertex
fn corners(@builtin(vertex_index) corner: u32, @builtin(instance_index) n: u32) -> @builtin(position) vec4f {
  let tile = tiles[KIND * (arrayLength(&tiles) / 11u) + n];
  let c = vec2u(corner & 1u, (corner >> 1u) & 1u);
  let p = 8.0 * vec2f(vec2u(tile.x & 65535u, tile.x >> 16u) + c);
  let size = vec2f(textureDimensions(u_g));
  return vec4f(p.x / size.x * 2.0 - 1.0, 1.0 - p.y / size.y * 2.0, 0.0, 1.0);
}
