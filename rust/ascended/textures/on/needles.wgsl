//! uses: bound, ground/leaf_sheets

// The game's own fallen needles (draw/shaders/ground/leaf_sheets.wgsl): handfuls newly fallen, those that lay a while.
fn painted(uv: vec2f) -> vec2f { return needlesOn_(fr.u_paint_variant, uv); }
