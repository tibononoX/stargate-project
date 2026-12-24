//! uses: ground/rock_faces

// Rock alone, in the place of all of them (ground/faces.wgsl): a painter of its own (programs.txt `paint`; draw/src/paint.rs `PARTS`).
fn groundFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 3, 18, 19: { return rockFace_(kind, uv); }
    default: { return vec2f(0.0); }
  }
}
