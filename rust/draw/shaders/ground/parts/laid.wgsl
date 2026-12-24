//! uses: bound, ground/leaf_sheets, ground/stone_sheets, made/blocks

// What is laid on the ground alone, in the place of all of them (ground/faces.wgsl): a painter of its own (programs.txt `paint`; draw/src/paint.rs `PARTS`).
fn groundFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 28: { return stonesOn_(fr.u_paint_variant, uv); }
    case 29: { return leavesOn_(fr.u_paint_variant, uv); }
    case 30: { return needlesOn_(fr.u_paint_variant, uv); }
    default: { return vec2f(0.0); }
  }
}
