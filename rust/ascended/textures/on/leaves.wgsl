//! uses: bound, ground/leaf_sheets

// The game's own fallen leaves (draw/shaders/ground/leaf_sheets.wgsl): newly fallen, those that lay a while.
fn painted(uv: vec2f) -> vec2f { return leavesOn_(fr.u_paint_variant, uv); }
