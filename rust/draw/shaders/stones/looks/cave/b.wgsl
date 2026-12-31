//! uses: bound, made/blocks, ground/painting, stones/crystals, stones/courses
// Broken: its face gone off in flakes of every size, one behind the other, flat where they left it, their edges straight and crumbled; its beds and cracks show
// where one stands out from the next; a hair crack or two, one filled with white. Told: how pale it is, how high it stands.
fn painted(uv: vec2f) -> vec2f {
  let p: vec2f = crumbs_(crumbs_(bent_(uv, 0.02, 4, 1301), 0.016, 17, 1303), 0.007, 47, 1329);
  let c: vec3f = courses_(p, 4, 3, 1305, 0.1, 0.03);
  // (In places crumbled small, elsewhere whole.)
  let crumbled: f32 = smoothstep(-0.1, 0.2, swells_(uv, 3, 1311, 2));
  let great: f32 = flakes_(p, 4, 1331, -0.05);
  let large: f32 = flakes_(p + 0.13 * great, 7, 1333, -0.09);
  let mid: f32 = flakes_(p + 0.21 * large, 12, 1335, -0.1 + 0.08 * crumbled);
  let small: f32 = flakes_(p + 0.17 * mid, 21, 1337, -0.2 + 0.16 * crumbled);
  let chips: f32 = flakes_(p, 37, 1339, -0.25 + 0.17 * crumbled);
  let hair: f32 = splits_(crumbs_(uv, 0.008, 15, 1313), 4, 1315, 0.25, 2.4, 0.006);
  let vein: f32 = splits_(bent_(p, 0.01, 9, 1317), 3, 1319, 0.14, 2.0, 0.009);
  let lean: f32 = facets_(p, 5, 1341, 0.09).x * 0.24;
  let h: f32 = 0.06 + 0.3 * c.x + 0.24 * great + 0.17 * large + 0.12 * mid + 0.075 * small + 0.04 * chips + lean + rough_(uv, 6, 1343) - 0.04 * hair - 0.05 * c.z;
  let fresh: f32 = 0.25 * (1.0 - mid) + 0.15 * (1.0 - small) * crumbled;
  return vec2f(0.46 + 0.2 * fresh + 0.5 * rough_(uv, 40, 1345) * 4.0 + 0.22 * vein - 0.12 * hair - 0.06 * c.z, h);
}
