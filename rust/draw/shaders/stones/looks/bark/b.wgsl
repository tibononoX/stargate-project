//! uses: bound, made/blocks, ground/painting, stones/crystals
// Bark in plates (a pine's): wide ones with a furrow between, here deep and there nearly shut, each broken across by finer cracks and made of thin flakes that come off,
// its own tone. High: 1 a plate's top, 0 a furrow's bottom.
fn painted(uv: vec2f) -> vec2f {
  let at: vec2f = bent_(bent_(uv, 0.06, 4, 1861), 0.012, 19, 1863);
  let own: Plate_ = plates_(at, 4, 1865);
  let open: f32 = 0.1 + 0.16 * smoothstep(-0.3, 0.35, swells_(uv, 5, 1867, 2));
  let body: f32 = smoothstep(0.0, open, own.edge);
  let part: Plate_ = plates_(bent_(at, 0.014, 15, 1877), 10, 1875);
  let split: f32 = (1.0 - smoothstep(0.0, 0.11, part.edge)) * smoothstep(-0.2, 0.25, swells_(uv, 6, 1879, 2));
  let first: vec2f = sheet_(at, 8, 1869, 0.04);
  let next: vec2f = sheet_(at, 13, 1871, 0.1);
  let fine: f32 = swells_(uv, 40, 1873, 3);
  let steps: f32 = 0.16 * first.x + 0.12 * next.x;
  let under: f32 = max(first.y, next.y);
  return vec2f(0.42 + 0.2 * (own.id - 0.5) + 0.16 * (part.id - 0.5) + 0.5 * steps - 0.12 * under - 0.1 * split + 0.26 * fine,
    clamp(body * (0.7 + 0.1 * leaning_(own) + steps - 0.34 * split + 0.16 * fine), 0.0, 1.0));
}
