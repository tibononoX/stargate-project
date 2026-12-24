//! uses: ground/broken_faces, ground/earth_faces, ground/grown_faces, ground/ice_faces, ground/rock_faces, ground/sand_faces, ground/skin_faces, ground/stone_sheets, ground/leaf_sheets

// What a layer of the ground is painted with, by its number (ground/looks.wgsl; the last, what is laid on it): its brightness, its height.
fn groundFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 1, 14, 15: { return earthFace_(kind, uv); }
    case 3, 18, 19: { return rockFace_(kind, uv); }
    case 6, 16, 17: { return sandFace_(kind, uv); }
    case 4, 8, 20, 21: { return brokenFace_(kind, uv); }
    case 5, 9, 10, 22, 23, 24: { return skinFace_(kind, uv); }
    case 11, 12, 13: { return iceFace_(kind, uv); }
    case 28: { return stonesOn_(fr.u_paint_variant, uv); }
    case 29: { return leavesOn_(fr.u_paint_variant, uv); }
    case 30: { return needlesOn_(fr.u_paint_variant, uv); }
    default: { return grownFace_(kind, uv); }
  }
}
