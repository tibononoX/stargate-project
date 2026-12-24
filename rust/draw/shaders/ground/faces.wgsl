//! uses: ground/earth_faces, ground/ice_faces, ground/rock_faces, ground/sand_faces, made/inputs

// What a layer of the ground is painted with, by its number (ground/looks.wgsl): its brightness, its height. The kinds with no looks of their own yet are the
// game's first ones (made/inputs `painted`).
fn groundFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 1, 14, 15: { return earthFace_(kind, uv); }
    case 3, 18, 19: { return rockFace_(kind, uv); }
    case 6, 16, 17: { return sandFace_(kind, uv); }
    case 11, 12, 13: { return iceFace_(kind, uv); }
    default: { return painted(uv); }
  }
}
