//! uses: ground/skin_faces

// Snow, crust and mud alone, in the place of all of them (ground/faces.wgsl): a painter of its own (programs.txt `paint`; draw/src/paint.rs `PARTS`).
fn groundFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 5, 9, 10, 22, 23, 24: { return skinFace_(kind, uv); }
    default: { return vec2f(0.0); }
  }
}
