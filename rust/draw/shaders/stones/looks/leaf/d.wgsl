//! uses: bound, ground/painting, stones/veined
// A ribbed one (a palm's, a reed's, a sword's, a bamboo's): its veins side by side from foot to tip, some stronger, short ones across here and there, in long fibres.
fn painted(uv: vec2f) -> vec2f {
  const MANY: i32 = 24;
  let out: f32 = outward2_(uv.y);
  let w: f32 = f32(MANY) * uv.y + 0.12 * swell_(uv, 4, 2401);
  let strong: f32 = select(0.45, 1.0, dice_(vec2i(i32(round(w)), 3), MANY, 2402).x > 0.6);
  let off: f32 = abs(w - round(w));
  let strip: i32 = i32(floor(w));
  let own: vec4f = dice_(vec2i(strip, 9), MANY, 2403);
  let q: f32 = 18.0 * uv.x + 0.3 * swell_(uv, 20, 2405);
  let b: vec4f = dice_(vec2i(i32(floor(q)) % 18, 40 + ((strip + MANY) % MANY)), 4096, 2404);
  let bar: f32 = select(0.0, 1.0 - smoothstep(0.03, 0.08, abs(fract(q) - 0.5 - 0.6 * (b.y - 0.5))), b.x < 0.5);
  let fibre: f32 = swells_(vec2f(uv.x, 10.0 * uv.y), 6, 2411, 3);
  let soft: f32 = swells_(uv, 4, 2421, 3);
  let rib: f32 = 1.0 - smoothstep(0.03, 0.07, out);
  return vec2f(0.44 + 0.26 * max(rib, lined_(off, 0.24) * strong) + 0.08 * bar + 0.2 * fibre + 0.1 * (own.y - 0.5) + 0.08 * soft + 0.06 * smoothstep(0.94, 1.0, out),
    0.34 + 0.42 * smoothstep(0.0, 0.5, off) * (0.5 + 0.5 * strong) * (1.0 - rib) + 0.1 * fibre + 0.1 * soft);
}
