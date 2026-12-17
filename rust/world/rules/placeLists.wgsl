// What grows in a block's cells, as the step before made it, its border round it: what each next step reads.
struct Block_ { wide: i32, treesWide: i32, zero: i32, pad: i32 }
@group(2) @binding(0) var<uniform> block_: Block_;
@group(2) @binding(1) var<storage, read> u_grown: array<vec4u>;
@group(2) @binding(2) var<storage, read> u_trees: array<vec4u>;
fn fetch_u_grown(p: vec2i, lod: i32) -> vec4u { return u_grown[p.y * block_.wide + p.x]; }
fn fetch_u_trees(p: vec2i, lod: i32) -> vec4u { return u_trees[p.y * block_.treesWide + p.x]; }
