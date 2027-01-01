//! uses: bound, ground/painting, stones/veined
// A pleated one (a beech's, a hornbeam's, a banana's, a fern's leaflet): many straight side veins, the blade in a fold between each two, finely wrinkled across.
fn painted(uv: vec2f) -> vec2f {
  let out: f32 = outward2_(uv.y);
  let v: Vein_ = veins_(uv, 15, 1.9, 0.5, 2201);
  let rib: f32 = 1.0 - smoothstep(0.025, 0.07, out);
  let big: f32 = max(rib, lined_(v.off, mix(0.2, 0.12, out)) * (0.8 - 0.25 * out));
  let rung: f32 = rungs_(v, uv, 26.0, 0.2, 2211);
  let fine: f32 = swells_(uv, 80, 2221, 2);
  let soft: f32 = swells_(uv, 5, 2231, 3);
  let own: f32 = dice_(vec2i(v.gap, v.left), v.many, 2241).x - 0.5;
  let body: f32 = smoothstep(0.0, 0.48, v.off);
  return vec2f(0.45 + 0.38 * big + 0.07 * rung * (1.0 - big) + 0.16 * fine + 0.06 * own + 0.08 * soft - 0.04 * body + 0.08 * smoothstep(0.94, 1.0, out),
    0.28 + 0.5 * body * (1.0 - rib) - 0.07 * rung + 0.1 * fine - 0.1 * big + 0.1 * soft);
}
