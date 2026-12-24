//! uses: bound, made/blocks, textures/painting

// Broken faces: flat pieces each leaning its own way, told by the light more than by lines, smaller ones broken off them, a few edges gaped open; its second
// face, broad (a point of it is 14 mm: no line holds): large faces that lean a little, under lichen in round patches that touch.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let rough: f32 = swells_(uv, 30, 108 + 40 * v, 5);
  let low: f32 = swells_(uv, 3 + v, 109 + 40 * v, 3);
  if (v == 1) {
    let f: Plate_ = plates_(bent_(uv, 0.02, 7, 141), 9, 145);
    let l: Laid_ = things_(bent_(uv, 0.008, 30, 115), 26, 117, Things_(0.85, 0.3, 1.5, 1.8, 1.3, 7, 0.9, 1.0, 0.0, 0.0, 4.0, 0.1, vec3f(0.03, 0.0, 0.4), 4));
    let is: f32 = smoothstep(0.0, 0.2, l.h);
    return vec2f(0.48 + 0.08 * (f.id - 0.5) + 0.12 * rough + 0.08 * low + is * (0.06 + 0.14 * (l.id - 0.4) + 0.12 * swell_(uv, 90, 118)),
      clamp(0.5 + 0.22 * leaning_(f) * smoothstep(0.0, 0.2, f.edge) + 0.12 * rough + 0.14 * low, 0.0, 1.0));
  }
  let at: vec2f = bent_(bent_(uv, 0.010, 8, 101), 0.0025, 30, 103);
  let a: vec3f = faces_(at, 8, 105, 0.42, 0.26);
  let b: vec3f = faces_(at, 19, 106, 0.4, 0.18);
  let c: vec3f = faces_(at, 44, 107, 0.26, 0.1);
  let some: f32 = smoothstep(0.35, 0.55, 0.5 + 0.8 * swell_(uv, 4, 112) + 0.35 * (fract(a.y * 3.3) - 0.5));
  let chips: f32 = some * smoothstep(0.4, 0.6, 0.5 + 0.9 * swell_(uv, 6, 110) + 0.4 * (fract(b.y * 5.3) - 0.5));
  let gap: f32 = smoothstep(0.15, 0.35, swell_(uv, 5, 113)) * (1.0 - smoothstep(0.0, 0.08, a.z));
  return vec2f(0.49 + 0.1 * (a.y - 0.5) + 0.07 * some * (b.y - 0.5) + 0.05 * chips * (c.y - 0.5) + 0.13 * rough + 0.05 * low + 0.03 * some - 0.2 * gap,
    clamp(0.52 + a.x + some * b.x + chips * c.x + 0.075 * rough + 0.06 * low - 0.24 * gap, 0.0, 1.0));
}
