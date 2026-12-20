//! uses: made/blocks

// From high up (plan, part 11, A2 and A3), behind a switch (fr.u_globe.w, 2 more than it is) till the owner has seen it: what is too fine to see of the land is not dropped,
// its effect is kept. The land's big forms (its crests of 2 to 9 km, up to 2,500 m high where it is all mountains) are lost to a pixel wider than
// they are; how steep they are on the whole is known from how mountainous its map says the land is (measured over 200,000 places of a world:
// a root mean square slope of 0.106 + 0.45 of it, the slopes' own mean 0.65 of it less 0.096, spread by 0.14).

// How much of the land's big forms a pixel so wide, m, no longer shows.
fn hiddenForms(px: f32) -> f32 {
  return step(1.5, fr.u_globe.w) * smoothstep(800.0, 6000.0, px);
}

// The share of such land too steep for soil, so high over the gate's ground: what the near land shows as bare rock on its steep sides.
fn hiddenSteep(mountains: f32, high: f32, px: f32) -> f32 {
  let ny: f32 = clamp(0.81 + 0.00003 * (high - fr.u_sea - 1000.0), 0.3, 0.995);
  let t: f32 = sqrt(1.0 - ny * ny) / ny;
  let mid: f32 = 0.65 * mountains - 0.096;
  return hiddenForms(px) * (1.0 - smoothstep(mid - 0.28, mid + 0.28, t));
}

// How much of the star's light such land keeps, the star so high over it (the sine of its height): its slopes shade one another as it gets low
// (Smith's, for slopes spread as a bell).
fn hiddenShade(mountains: f32, sun: f32, px: f32) -> f32 {
  let spread: f32 = (0.106 + 0.45 * mountains) * sqrt(hiddenForms(px));
  let mu: f32 = clamp(sun, 0.0, 0.9999);
  let a: f32 = mu / sqrt(1.0 - mu * mu) / max(1.4142 * spread, 1e-4);
  return select((3.535 * a + 2.181 * a * a) / (1.0 + 2.276 * a + 2.577 * a * a), 1.0, a >= 1.6);
}
