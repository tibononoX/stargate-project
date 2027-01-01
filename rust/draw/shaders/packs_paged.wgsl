//! uses: bound, packed, packs, made/inputs, made/pass_pack

// A pixel of the land, with its finer relief.
fn paged_(in: Packed) -> Buffer {
  ownOf_(in);
  // (Broken ice has no finer relief of its page's: how deep it is, there.)
  if (cutKept_ != 0u) {
    g3.y = pack2x16float(vec2f(northTo_(v_north.xy), cutDown_));
    return Buffer(g0, g1, g2, g3);
  }
  if (all(in.told.xy == vec2u(0u))) { return withFiner_(vec2f(0.0), 6e4, 0.0); }
  // (Its finer relief, kept in its piece's page, as far as it has turned into its parent the parent's.)
  let at: vec2f = v_abk.xy / 16.0 - vec2f(vec2u(in.told.z & 1u, in.told.z >> 1u));
  // (A pixel's width as today's game has it, along the chart's axes, over a page's point's there: its piece lies turned on them.)
  let a: mat2x2f = mat2x2f(dpdx(v_abk.xy), dpdy(v_abk.xy));
  let c: mat2x2f = mat2x2f(dpdx(v_at.xz), dpdy(v_at.xz));
  let j: mat2x2f = c * mat2x2f(a[1].y, -a[0].y, -a[1].x, a[0].x);
  let point: f32 = length(abs(j[0]) + abs(j[1])) * 16.0 / f32(textureDimensions(u_pages).x) / max(abs(determinant(a)), 1e-20);
  let wide: f32 = log2(max(length(fwidth(v_at.xz)) / max(point * DENSE_, 1e-20), 1e-6));
  // (By what was nearest today's, whose relief turns with it too: not its half way but a little before; its craters' rays a little sharper.)
  let turned: f32 = pow(v_abk.z, 0.7);
  let kept: vec2f = mix(slopesKept_(in.told.x, at, wide), slopesKept_(in.told.y, at, wide), turned);
  // (How much higher it stands over its own mesh, by its own page and its parent's, no other's: those lie over coarser meshes. Without them it is worked
  // out (6e4), as where a pixel is wider than their coarsest half size.)
  var rise: f32 = 6e4;
  if ((in.told.x & 0x8000u) != 0u && wide - f32((in.told.x >> 12u) & 7u) < f32(textureNumLevels(u_rises)) - 0.9) {
    if (v_abk.z <= 0.0) {
      rise = riseKept_(in.told.x, at, wide);
    } else if ((in.told.y & 0x8000u) != 0u) {
      rise = mix(riseKept_(in.told.x, at, wide), riseKept_(in.told.y, at, wide), v_abk.z);
    }
  } else if (in.told.x == 0u && (in.told.y & 0x8000u) != 0u && wide < f32(textureNumLevels(u_rises)) - 0.9) {
    // (The finest that turn into pieces with a page: nothing of their own to keep, their parent's as far as they have turned.)
    rise = v_abk.z * riseKept_(in.told.y, at, wide);
  }
  return withFiner_(kept, rise, freshKept_(select(in.told.x, in.told.y, in.told.x == 0u), at, wide - 0.7));
}
