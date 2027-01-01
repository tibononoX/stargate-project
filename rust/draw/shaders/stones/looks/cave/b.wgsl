//! uses: bound, made/blocks, ground/painting, stones/crystals, stones/courses
// Broken: its face in flats that lean every way and meet in worn edges, large ones and small, rough all over; its beds and cracks show where one stands out from
// the next; a great flake gone here and there, a hair crack or two, one filled with white. (No flakes one behind the other: their rims were a map's lines from near.)
// Told: how pale it is, how high it stands.
fn painted(uv: vec2f) -> vec2f {
  let p: vec2f = crumbs_(crumbs_(bent_(uv, 0.02, 4, 1301), 0.016, 17, 1303), 0.007, 47, 1329);
  let c: vec3f = courses_(p, 4, 3, 1305, 0.1, 0.03);
  // (In places crumbled small, elsewhere whole.)
  let crumbled: f32 = smoothstep(-0.1, 0.2, swells_(uv, 3, 1311, 2));
  let great: f32 = flakes_(p, 4, 1331, -0.05);
  let q: vec2f = bent_(bent_(uv, 0.008, 11, 1351), 0.004, 31, 1353);
  let large: f32 = facets_(q, 5, 1341, 0.03).x;
  let mid: f32 = facets_(q + 0.3, 11, 1335, 0.04).x;
  let small: f32 = facets_(q, 23, 1337, 0.05).x * (0.35 + 0.65 * crumbled);
  let chips: f32 = facets_(q, 47, 1339, 0.06).x * (0.2 + 0.8 * crumbled);
  let hair: f32 = splits_(crumbs_(uv, 0.008, 15, 1313), 4, 1315, 0.25, 2.4, 0.006);
  let vein: f32 = splits_(bent_(p, 0.01, 9, 1317), 3, 1319, 0.14, 2.0, 0.009);
  let worn: f32 = rough_(uv, 6, 1343) + 0.8 * rough_(uv + 0.4, 21, 1347);
  let h: f32 = 0.22 + 0.3 * c.x + 0.2 * great + large + mid + small + chips + worn - 0.05 * hair - 0.06 * c.z;
  let fresh: f32 = 0.5 * clamp(mid + small, -0.3, 0.3);
  return vec2f(0.5 + 0.2 * fresh + 2.0 * rough_(uv, 40, 1345) + 0.5 * worn + 0.22 * vein - 0.14 * hair - 0.08 * c.z, h);
}
