//! uses: bound, made/blocks, ground/painting, stones/crystals, stones/courses
// In thin beds, a finger to a hand thick, level across the picture: each stands out or lies back, broken off here and there, its edge crumbled; worn, pitted.
// Told: its bed's own tone, how high it stands.
fn painted(uv: vec2f) -> vec2f {
  let p: vec2f = crumbs_(crumbs_(bent_(uv, 0.012, 5, 1401), 0.011, 19, 1403), 0.006, 49, 1407);
  let thick: vec3f = courses_(p, 9, 2, 1409, 0.5, 0.06);
  let thin: vec3f = courses_(p + vec2f(0.0, 0.021 * thick.y), 27, 4, 1411, 0.5, 0.1);
  let there: f32 = smoothstep(-0.18, 0.15, swells_(uv, 4, 1413, 2));
  // (Flakes wider than high: they broke along its beds.)
  let q: vec2f = vec2f(p.x, 3.0 * p.y);
  let large: f32 = flakes_(q, 4, 1425, -0.06);
  let mid: f32 = flakes_(q + 0.19 * large, 8, 1427, -0.1);
  let small: f32 = flakes_(q, 17, 1429, -0.16);
  let pits: f32 = pits_(p, 30, 1415, 0.2);
  let h: f32 = 0.2 + 0.34 * thick.x + (0.05 + 0.12 * there) * thin.x + 0.2 * large + 0.12 * mid + 0.06 * small + rough_(uv, 6, 1431) - 0.05 * pits;
  return vec2f(0.5 + 0.07 * (thick.y - 0.5) + 0.05 * (thin.y - 0.5) + 2.0 * rough_(uv, 40, 1433) - 0.1 * pits + 0.05 * (1.0 - mid), h);
}
