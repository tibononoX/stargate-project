// Made from the game's shaders by tools/today/modules.mjs.
//! uses: ground/crack_faces, ground/cracked, ground/faces, ground/laid_by, made/groundPaint

fn main_() {
  let uv: vec2f = gl_FragCoord.xy / SIDE;
  if (fr.u_paint_material == CRACKED_) {
    o = crackedFace_(uv);
    return;
  }
  // (Its own brightness, then its height half a texel either side along each axis: one call in a loop.)
  var at: array<vec2f, 5> = array<vec2f, 5>(vec2f(0.0), vec2f(0.5, 0.0), vec2f(-0.5, 0.0), vec2f(0.0, 0.5), vec2f(0.0, -0.5));
  var h: array<f32, 5>;
  var b: f32 = 0.5;
  for (var i: i32 = 0; i < 5; i++) {
    let p: vec2f = groundFace_(fr.u_paint_material, fract(uv + at[i] / SIDE));
    h[i] = p.y;
    if (i == 0) {
      b = p.x;
    }
  }
  // (Its relief: how high its shapes stand against the layer's side, so that a slope of 1 is as steep as 45 degrees; a stone's and a leaf's, much taller:
  // ground/laid.wgsl ON_RELIEF_.)
  let relief: f32 = select(0.012, 0.16, fr.u_paint_material >= LAID_);
  let slope: vec2f = vec2f(h[1] - h[2], h[3] - h[4]) * SIDE * relief;
  o = vec4f(clamp(b, 0.0, 1.0), clamp(h[0], 0.0, 1.0), clamp(slope * 0.5 + 0.5, vec2f(0.0), vec2f(1.0)));
}

var<private> o: vec4f;
