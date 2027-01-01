//! uses: places

// What would grow in each cell of a far tile of trees and in so many round it, before any gives way to another: the rule the near trees stand by, which the
// processor runs (world/src/patch/stand.rs `grown`). Its frame is its tile's own, its first cell the first of its rim: draw/src/sprouts.rs.
const SPROUTS_ACROSS_: u32 = 80u;
@group(3) @binding(190) var<storage, read_write> sproutsOf: array<vec4u>;

@compute @workgroup_size(8, 8)
fn sprout(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= SPROUTS_ACROSS_ || id.y >= SPROUTS_ACROSS_) { return; }
  grownCell(i32(id.x), i32(id.y));
  sproutsOf[id.y * SPROUTS_ACROSS_ + id.x] = o;
}
