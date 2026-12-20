//! uses: bound, shades, dhd

// The DHD as the sun's near map sees it, its depth alone: each corner where it is put, its keys not pressed (as today's shadow has it).
@vertex
fn corners(c: DhdCorner) -> @invariant @builtin(position) vec4f {
  return mapped_(dr.u_see * vec4f((dh.u_put * vec4f(c.a_at, 1.0)).xyz, 1.0));
}
