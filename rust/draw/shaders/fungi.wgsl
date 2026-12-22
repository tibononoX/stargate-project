// A mushroom's skin (the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md; mat 46, `forms::flora::fungi`), painted alike near and for its
// pictures (tools/today/lean.mjs puts the call at the head of `paintedFlora_plant` and `paintedFlora_sprigged`). uv.x: its part (0 its stem, 1 its cap's
// top, 2 what is under it) twice over, with how far round it is; uv.y: what is painted there (`fungi::Stem`, `Top`, `Under`) twice over, with how far
// along: up its stem, from its rim to its top, from its stem to its rim. What is finer than a pixel goes into its mean.

fn fungusDraw(a: f32, b: f32) -> f32 { return fract(sin(a * 127.1 + b * 311.7) * 43758.5453); }
fn fungusSeen(wide: f32) -> f32 { return smoothstep(0.55, 0.2, wide); }

// How much of a place is a dot, dots strewn about one a square of `p`, each its own size, `lost` of them gone; how wide a pixel is there, of a square.
fn fungusDots(p: vec2f, fLost: f32, wide: f32) -> f32 {
  let home = floor(p);
  var much = 0.0;
  for (var i = 0; i < 9; i++) {
    let sq = home + vec2f(f32(i % 3) - 1.0, f32(i / 3) - 1.0);
    let a = fungusDraw(sq.x + 3.0, sq.y + 7.0);
    let b = fungusDraw(sq.y + 11.0, sq.x + 5.0);
    let big = 0.2 + 0.2 * fract(7.0 * a + 3.0 * b);
    let there = step(fLost, fract(13.0 * a + 5.0 * b));
    much = max(much, there * smoothstep(big + wide, big - wide, length(p - sq - 0.25 - 0.5 * vec2f(a, b))));
  }
  return much;
}

fn fungusTop(c0: vec3f, does: i32, turn: f32, along: f32, k: f32, wr: f32, wa: f32) -> vec3f {
  let out = 1.0 - along;
  let flat = out * vec2f(cos(turn * 6.2831853), sin(turn * 6.2831853));
  // (Deeper in its middle, thinner and paler to its rim.)
  var c = c0 * mix(1.07, 0.82, smoothstep(0.3, 1.0, along));
  if (does == 1) {
    // (Its veil's warts, spread apart as its cap grew; the rain has washed some off.)
    let fFine = 5.0;
    let much = fungusDots(flat * fFine + 17.0 * k, 0.12 + 0.4 * k, max(0.05, fFine * wa));
    return mix(c, vec3f(0.9, 0.86, 0.76), mix(0.2, 0.92 * much, fungusSeen(fFine * wa)));
  }
  if (does == 2 || does == 4) {
    // (Its skin broken in rows of scales, each row its own count; whole in its middle.)
    let rows = select(6.0, 8.0, does == 2) * select(out, along, does == 4);
    let row = floor(rows);
    let f = rows - row;
    let many = max(5.0, floor(select(4.0 + 5.0 * row, 13.0, does == 4)));
    let place = turn * many + 0.5 * (row - 2.0 * floor(0.5 * row));
    let which = fungusDraw(floor(place) % many, row + 9.0);
    let fAside = abs(fract(place) - 0.5);
    let scale = smoothstep(0.62, 0.4, length(vec2f(1.15 * fAside, f - 0.45))) * (0.45 + 0.55 * which);
    let seen = fungusSeen(max(wa * 8.0, wr * many));
    if (does == 2) {
      c = mix(c * 1.16, c * 0.52, mix(0.4, scale, seen));
      return mix(c, c0 * 0.55, smoothstep(0.8, 0.9, along));
    }
    c = mix(c, c0 * vec3f(0.72, 0.6, 0.46), mix(0.16, 0.6 * scale * smoothstep(0.35, 0.95, f), seen));
    return mix(c, c0 * vec3f(0.8, 0.66, 0.48), 0.8 * smoothstep(0.72, 0.95, along));
  }
  if (does == 5) {
    // (Fine grains, the most on its crown.)
    let much = fungusDots(13.0 * flat + 5.0 * k, 0.1, max(0.08, 13.0 * wa));
    return c * mix(1.0, 1.06 - 0.2 * much, fungusSeen(13.0 * wa));
  }
  if (does == 3) {
    // (Its gills seen through its thin skin, as lines in from its rim.)
    let line = abs(fract(turn * 26.0) - 0.5) * 2.0;
    let reach = smoothstep(0.62, 0.1, along);
    return c * (1.0 - 0.24 * reach * mix(0.45, smoothstep(0.75, 0.2, line), fungusSeen(wr * 26.0)));
  }
  return c;
}

fn fungusUnder(c0: vec3f, does: i32, turn: f32, along: f32, wr: f32, wa: f32) -> vec3f {
  // (In its own shade, the deeper in the darker.)
  let c = c0 * mix(0.5, 0.94, smoothstep(0.0, 1.0, along));
  if (does == 1) {
    let much = fungusDots(20.0 * along * vec2f(cos(turn * 6.2831853), sin(turn * 6.2831853)), 0.0, max(0.08, 20.0 * wa));
    return c * mix(0.88, 1.0 - 0.38 * much, fungusSeen(20.0 * wa));
  }
  // (Gills, short ones between the long near its rim; or ridges, few and blunt, forking.)
  let many = select(34.0, 15.0, does == 2);
  let long = abs(fract(turn * many) - 0.5) * 2.0;
  let short = abs(fract(turn * many + 0.5) - 0.5) * 2.0;
  let fEdge = max(long, short * smoothstep(0.45, 0.6, along));
  let fDepth = select(smoothstep(0.35, 0.9, fEdge), 0.35 + 0.65 * fEdge, does == 2);
  return c * mix(0.84, mix(0.6, 1.08, fDepth), fungusSeen(2.0 * wr * many));
}

fn fungusStem(c0: vec3f, does: i32, turn: f32, along: f32, k: f32, wr: f32, wa: f32) -> vec3f {
  // (Fine threads up it; its foot dull with soil, its top in its cap's shade.)
  var c = c0 * (1.0 - 0.1 * fungusDraw(floor(turn * 23.0), 3.0) * fungusSeen(23.0 * wr));
  if (does == 1) {
    // (Its skirt, fallen about it, its shade under it; its bulb's ruffs.)
    let fSoft = max(0.012, wa);
    let skirt = smoothstep(0.66 - fSoft, 0.66 + fSoft, along) * smoothstep(0.83, 0.78, along);
    c *= 1.0 - 0.34 * smoothstep(0.56, 0.65, along) * (1.0 - smoothstep(0.65, 0.67, along));
    c = mix(c, vec3f(0.93, 0.9, 0.82) * (0.86 + 0.14 * abs(fract(turn * 12.0) - 0.5) * 2.0), skirt);
    let ruff = abs(fract(along * 17.0) - 0.5) * 2.0;
    c *= 1.0 - 0.3 * smoothstep(0.24, 0.2, along) * mix(0.5, smoothstep(0.6, 0.9, ruff), fungusSeen(17.0 * wa));
  } else if (does == 2) {
    // (A fine pale net over its upper half.)
    let a = abs(fract(turn * 12.0 + along * 5.0) - 0.5) * 2.0;
    let b = abs(fract(turn * 12.0 - along * 5.0) - 0.5) * 2.0;
    let fMesh = smoothstep(0.78, 0.94, max(a, b));
    c = mix(c, c * 1.18, mix(0.25, fMesh, fungusSeen(12.0 * wr)) * smoothstep(0.3, 0.6, along));
  } else if (does == 3) {
    c *= mix(vec3f(0.42, 0.36, 0.32), vec3f(1.0), smoothstep(0.0, 0.75, along));
  } else if (does == 4) {
    // (Its skin torn in short dark bands as its stem grew, a ring near its top.)
    let row = floor(along * 13.0);
    let place = turn * 6.0 + fungusDraw(row, 21.0);
    let fTorn = step(0.35, fungusDraw(floor(place) % 6.0, row + 31.0)) * smoothstep(0.1, 0.3, fract(along * 13.0)) * smoothstep(0.95, 0.75, fract(along * 13.0));
    c = mix(c * 1.08, c * 0.6, mix(0.35, fTorn, fungusSeen(13.0 * wa)));
    let ring = smoothstep(0.7, 0.72, along) * smoothstep(0.77, 0.75, along);
    c = mix(c, vec3f(0.88, 0.82, 0.7), 0.85 * ring);
  }
  return c * mix(0.72, 1.0, smoothstep(0.0, 0.14, along)) * mix(1.0, 0.74, smoothstep(0.84, 1.0, along));
}

fn fungusPaint(uv: vec2f, colour: vec3f, k: f32) -> vec3f {
  let part = i32(floor(0.5 * uv.x));
  let does = i32(floor(0.5 * uv.y));
  let turn = uv.x - 2.0 * f32(part);
  let along = uv.y - 2.0 * f32(does);
  // (How much of each a pixel is; round it, the lesser of two starts, so that it has no seam.)
  let wr = min(fwidth(turn), fwidth(fract(turn + 0.5)));
  let wa = fwidth(along);
  // (Each a hair lighter or darker than the next.)
  let c = colour * (0.93 + 0.14 * k);
  if (part == 0) {
    return fungusStem(c, does, turn, along, k, wr, wa);
  }
  if (part == 1) {
    return fungusTop(c, does, turn, along, k, wr, wa);
  }
  return fungusUnder(c, does, turn, along, wr, wa);
}
