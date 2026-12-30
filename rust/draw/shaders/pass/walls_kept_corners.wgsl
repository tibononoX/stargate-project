//! uses: walls_tiles

@vertex
fn corners(@builtin(vertex_index) corner: u32, @builtin(instance_index) n: u32) -> @builtin(position) vec4f {
  return wallTile_(corner, n, false);
}
