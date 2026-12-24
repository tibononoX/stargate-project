//! uses: bound, ground/crack_faces, ground/cracked, made/blocks, made/groundPaint

// What clear ice's cracks are read by, in the place of a ground's face and its slopes (made/pass_paint.wgsl): a painter of its own (programs.txt `paint`; draw/src/paint.rs `PARTS`).
var<private> o: vec4f;
fn main_() {
  switch (fr.u_paint_material) {
    case 31: { o = crackedFace_(gl_FragCoord.xy / SIDE); }
    default: { o = vec4f(0.0); }
  }
}
