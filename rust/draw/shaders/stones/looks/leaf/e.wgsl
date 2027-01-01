//! uses: bound, ground/painting, stones/veined
// A crinkled one (a nettle's, a mint's, a viburnum's): its blade puffed up in small cushions between a net of sunken veins.
fn painted(uv: vec2f) -> vec2f {
  let out: f32 = outward2_(uv.y);
  let v: Vein_ = veins_(uv, 6, 1.2, 0.8, 2501);
  let cushion: Plate_ = plates_(bent_(even_(uv), 0.02, 14, 2511), 18, 2521);
  let net: Plate_ = plates_(even_(uv), 46, 2531);
  let rib: f32 = 1.0 - smoothstep(0.025, 0.05, out);
  let big: f32 = max(rib, max(0.9 * lined_(v.off, mix(0.1, 0.045, out)), 0.36 * (1.0 - smoothstep(0.02, 0.18, cushion.edge))));
  let soft: f32 = swells_(uv, 5, 2541, 3);
  let up: f32 = back_(cushion, 0.78);
  return vec2f(0.45 + 0.28 * big + 0.1 * (cushion.id - 0.5) + 0.1 * (net.id - 0.5) - 0.04 * up + 0.08 * soft + 0.08 * smoothstep(0.94, 1.0, out),
    0.26 + 0.38 * up * (0.5 + 0.5 * smoothstep(0.0, 0.2, v.off)) * (1.0 - rib) + 0.05 * back_(net, 0.6) + 0.2 * soft);
}
