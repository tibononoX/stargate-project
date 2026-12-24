//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// What wears into each stone's smooth face: a limestone's flutes, where rain ran down it side by side; a sandstone's hollows; a slate's fine straight edges;
// a basalt's shrinking cracks; a quartz's broken faces, glassy. Over its tone and its height.
fn worn_(uv: vec2f) -> vec2f {
  switch (fr.u_paint_rock) {
    case BASALT_: {
      let j: vec3f = joints_(bent_(bent_(uv, 0.01, 9, 361), 0.003, 40, 362), 6, 363, 0.6, 0.02);
      return vec2f(-0.2 * j.x - 0.03 * j.y + 0.05 * (j.z - 0.5), -0.1 * j.x);
    }
    case SANDSTONE_: {
      let hole: f32 = pits_(bent_(uv, 0.004, 40, 364), 21, 365, 0.17);
      return vec2f(-0.12 * hole, -0.17 * hole);
    }
    case LIMESTONE_: {
      let there: f32 = smoothstep(-0.12, 0.22, swell_(uv, 3, 366));
      let flute: f32 = smoothstep(0.0, 0.42, abs(streaks_(aslant_(bent_(uv, 0.012, 5, 367)), vec2i(2, 19), 368)));
      return there * vec2f(0.1 * (0.5 - flute), 0.24 * (0.6 - flute));
    }
    case SLATE_: {
      let p: vec2f = aslant_(bent_(uv, 0.003, 9, 369));
      let e: Plate_ = onEdge_(p, vec2i(1, 9), 371);
      let fine: f32 = streaks_(p, vec2i(2, 66), 373);
      return vec2f(0.1 * (e.id - 0.5) + 0.16 * fine, 0.12 * (e.id - 0.5) + 0.1 * fine);
    }
    case QUARTZ_: {
      let f: vec3f = faces_(bent_(uv, 0.006, 16, 375), 9, 376, 0.16, 0.16);
      return vec2f(0.1 * (f.y - 0.5) + 0.12 * f.x, f.x);
    }
    default: { return vec2f(0.0); }
  }
}
// Worn smooth: long swells, a few long cracks that thin out to nothing, shallow pans with grit in them, lichen in pale rounds; its second face, broad (no
// line holds in it): the same swells, stained where water runs, lichen in specks.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let own: vec2f = grained_(uv, stoneOf_());
  let low: f32 = swells_(uv, 3 + v, 121 + 40 * v, 2);
  let mid: f32 = swells_(uv, 8 + 3 * v, 122 + 40 * v, 4);
  let rough: f32 = swells_(uv, 44, 123 + 40 * v, 4);
  if (v == 1) {
    let speck: f32 = smoothstep(0.2, 0.36, swells_(uv, 34, 137, 2)) * smoothstep(-0.1, 0.3, swell_(uv, 5, 139));
    let stain: f32 = smoothstep(0.0, 0.35, swells_(bent_(uv, 0.03, 6, 175), 6, 177, 3));
    return vec2f(0.5 + 0.08 * low + 0.1 * mid + 0.12 * rough + 0.12 * speck - 0.09 * stain + own.x, clamp(0.5 + 0.36 * low + 0.24 * mid + 0.09 * rough + own.y, 0.0, 1.0));
  }
  let worn: vec2f = worn_(uv);
  let j: f32 = splits_(bent_(bent_(bent_(uv, 0.03, 5, 124), 0.007, 18, 125), 0.002, 60, 126), 4, 127, 0.3, 2.4, 0.015) * smoothstep(-0.3, 0.12, swell_(uv, 14, 128));
  let fresh: f32 = smoothstep(-0.05, 0.3, swell_(uv, 6, 129));
  // (Lichen: rounds with a ragged rim, paler to their edge, some grown into one another; hardly any on quartz, which has nothing for it.)
  let much: f32 = select(0.7, 0.12, fr.u_paint_rock == QUARTZ_);
  let r: Laid_ = things_(bent_(bent_(uv, 0.006, 26, 131), 0.003, 70, 132), 13, 130, Things_(much, 0.15, 1.0, 2.0, 1.2, 9, 0.9, 1.0, 0.0, 0.0, 6.0, 0.05, vec3f(0.02, -0.05, 0.3), 4, 0.0));
  let grown: f32 = smoothstep(0.0, 0.12, r.h) * (1.0 - j);
  let ring: f32 = 1.0 - smoothstep(0.45, 0.95, r.h / max(r.top, 1e-4));
  let g: Laid_ = things_(uv, 58, 135, Things_(0.7, 0.3, 1.1, 1.8, 1.4, 6, 0.6, 0.9, 0.15, 0.3, 2.0, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.6));
  let pit: f32 = pits_(uv, 66, 171, 0.22) * (1.0 - 0.7 * grown);
  let pan: f32 = smoothstep(0.14, 0.34, -low - 0.2 * mid);
  let on: f32 = pan * (1.0 - grown) * rests_(g, 58, 0.2);
  let is: f32 = smoothstep(0.0, 0.04, on);
  let bare: f32 = 1.0 - max(0.75 * grown, is);
  return vec2f(0.48 + 0.1 * low + 0.12 * mid + (0.09 + 0.09 * fresh) * rough - 0.11 * pan - 0.15 * pit - 0.32 * j + bare * (worn.x + own.x) + grown * (0.07 + 0.1 * ring + 0.1 * (r.id - 0.5) + 0.1 * rough) - 0.06 * pan * g.foot * (1.0 - is) + is * (0.07 * rounded_(g) + 0.18 * (g.id - 0.4)),
    clamp(0.56 + 0.38 * low + 0.24 * mid + (0.06 + 0.07 * fresh) * rough + (1.0 - 0.8 * is) * (worn.y + own.y) + grown * (0.03 + 0.06 * rough) - 0.09 * j - 0.08 * pit + on, 0.0, 1.0));
}
