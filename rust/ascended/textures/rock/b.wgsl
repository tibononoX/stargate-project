//! uses: bound, made/blocks, textures/painting
// Its colours by the scale.

// Worn smooth: long swells, a few long cracks that thin out to nothing, shallow pans with grit in them, lichen in pale rounds; its second face, broad (no
// line holds in it): the same swells, stained where water runs, lichen in specks.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3 + v, 121 + 40 * v, 2);
  let mid: f32 = swells_(uv, 8 + 3 * v, 122 + 40 * v, 4);
  let rough: f32 = swells_(uv, 44, 123 + 40 * v, 4);
  if (v == 1) {
    let speck: f32 = smoothstep(0.2, 0.36, swells_(uv, 34, 137, 2)) * smoothstep(-0.1, 0.3, swell_(uv, 5, 139));
    let stain: f32 = smoothstep(0.0, 0.35, swells_(bent_(uv, 0.03, 6, 175), 6, 177, 3));
    return vec2f(0.5 + 0.08 * low + 0.1 * mid + 0.12 * rough + 0.12 * speck - 0.09 * stain, clamp(0.5 + 0.36 * low + 0.24 * mid + 0.09 * rough, 0.0, 1.0));
  }
  let j: f32 = splits_(bent_(bent_(bent_(uv, 0.03, 5, 124), 0.007, 18, 125), 0.002, 60, 126), 4, 127, 0.3, 2.4, 0.015) * smoothstep(-0.3, 0.12, swell_(uv, 14, 128));
  let fresh: f32 = smoothstep(-0.05, 0.3, swell_(uv, 6, 129));
  // (Lichen: rounds with a ragged rim, paler to their edge, some grown into one another.)
  let r: Laid_ = things_(bent_(bent_(uv, 0.006, 26, 131), 0.003, 70, 132), 13, 130, Things_(0.7, 0.15, 1.0, 2.0, 1.2, 9, 0.9, 1.0, 0.0, 0.0, 6.0, 0.05, vec3f(0.02, -0.05, 0.3), 4, 0.0));
  let grown: f32 = smoothstep(0.0, 0.12, r.h) * (1.0 - j);
  let ring: f32 = 1.0 - smoothstep(0.45, 0.95, r.h / max(r.top, 1e-4));
  let g: Laid_ = things_(uv, 58, 135, Things_(0.7, 0.3, 1.1, 1.8, 1.4, 6, 0.6, 0.9, 0.15, 0.3, 2.0, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.6));
  let pit: f32 = pits_(uv, 66, 171, 0.22) * (1.0 - 0.7 * grown);
  let pan: f32 = smoothstep(0.14, 0.34, -low - 0.2 * mid);
  let on: f32 = pan * (1.0 - grown) * rests_(g, 58, 0.2);
  let is: f32 = smoothstep(0.0, 0.04, on);
  return vec2f(0.48 + 0.1 * low + 0.12 * mid + (0.09 + 0.09 * fresh) * rough - 0.11 * pan - 0.15 * pit - 0.32 * j + grown * (0.07 + 0.1 * ring + 0.1 * (r.id - 0.5) + 0.1 * rough) - 0.06 * pan * g.foot * (1.0 - is) + is * (0.07 * rounded_(g) + 0.18 * (g.id - 0.4)),
    clamp(0.56 + 0.38 * low + 0.24 * mid + (0.06 + 0.07 * fresh) * rough + grown * (0.03 + 0.06 * rough) - 0.09 * j - 0.08 * pit + on, 0.0, 1.0));
}
