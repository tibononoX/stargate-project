//! uses: ground/grown_faces

// Grass, litter and humus alone, in the place of all of them (ground/faces.wgsl): a painter of its own (programs.txt `paint`; draw/src/paint.rs `PARTS`).
fn groundFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 0, 2, 7, 25, 26, 27: { return grownFace_(kind, uv); }
    default: { return vec2f(0.0); }
  }
}
