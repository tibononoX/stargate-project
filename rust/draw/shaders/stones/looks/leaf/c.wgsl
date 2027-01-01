//! uses: bound, ground/painting, stones/veined
// A leathery one, that lasts years (a laurel's, a rubber tree's, an ivy's): a pale strong rib, faint side veins that meet before its edge, a skin of fine pores, uneven
// in tone, here and there a mark of its years.
fn painted(uv: vec2f) -> vec2f {
  let out: f32 = outward2_(uv.y);
  let v: Vein_ = veins_(uv, 7, 1.1, 0.7, 2301);
  let body: f32 = smoothstep(0.0, 0.46, v.off);
  let rib: f32 = 1.0 - smoothstep(0.03, 0.075, out);
  let loop_: f32 = lined_(3.0 * abs(out - 0.86 + 0.12 * (1.0 - body)), 0.05);
  let vein: f32 = max(lined_(v.off, mix(0.1, 0.05, out)) * smoothstep(0.92, 0.8, out), 0.35 * loop_);
  let pore: Plate_ = plates_(even_(uv), 58, 2321);
  let soft: f32 = swells_(uv, 4, 2331, 4);
  let scar: f32 = smoothstep(0.5, 0.68, swells_(uv, 13, 2341, 2));
  return vec2f(0.47 + 0.4 * max(rib, 0.62 * vein) + 0.12 * (pore.id - 0.5) - 0.05 * (1.0 - smoothstep(0.0, 0.2, pore.edge)) + 0.12 * soft - 0.16 * scar + 0.1 * smoothstep(0.95, 1.0, out),
    0.42 + 0.22 * body * (1.0 - rib) + 0.16 * soft - 0.12 * vein + 0.16 * rib + 0.05 * back_(pore, 0.6) - 0.05 * scar);
}
