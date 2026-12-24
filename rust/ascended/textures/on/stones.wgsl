//! uses: bound, ground/stone_sheets

// The game's own stones laid on its ground (draw/shaders/ground/stone_sheets.wgsl): the large ones' sheet, the small ones'.
fn painted(uv: vec2f) -> vec2f { return stonesOn_(fr.u_paint_variant, uv); }
