//! uses: bound, ground/painting, stones/veined
// A broad leaf as most are (a hazel's, an elm's, a dogwood's): a few side veins that bend to its tip, a ladder of thin ones between, a net within; the blade stands up
// a little between its veins.
fn painted(uv: vec2f) -> vec2f {
  let out: f32 = outward2_(uv.y);
  let v: Vein_ = veins_(uv, 6, 1.5, 0.9, 2101);
  let rib: f32 = 1.0 - smoothstep(0.025, 0.065, out);
  let big: f32 = max(rib, lined_(v.off, mix(0.1, 0.045, out)) * (0.9 - 0.3 * out));
  let rung: f32 = rungs_(v, uv, 8.0, 0.13, 2111);
  let net: Plate_ = plates_(bent_(even_(uv), 0.01, 24, 2119), 34, 2121);
  let mesh: f32 = 1.0 - smoothstep(0.02, 0.17, net.edge);
  let soft: f32 = swells_(uv, 5, 2131, 3);
  let body: f32 = smoothstep(0.0, 0.45, v.off);
  return vec2f(0.45 + 0.46 * big + 0.12 * rung * (1.0 - big) + 0.06 * mesh + 0.13 * (net.id - 0.5) + 0.09 * soft - 0.05 * body + 0.1 * smoothstep(0.93, 1.0, out),
    0.28 + 0.5 * body * (1.0 - rib) - 0.05 * rung - 0.02 * mesh + 0.05 * back_(net, 0.6) - 0.1 * big + 0.1 * soft);
}
