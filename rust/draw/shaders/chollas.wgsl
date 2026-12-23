// A world's own chollas (the plant maker's, docs/plant-maker-plan/04-cacti.md, "The chollas made again") in the plants' pixels, near, in their pictures
// and in the sun's maps: a card of a joint in its coat of spines (material 69), a joint's own stem, its tubercles and their spines, bark where it is old
// (70), a chain of fruit (71). Told in a corner: uv.x its eighths worn twice over, a half, and how far along it; uv.y across a card, or how many tubercles
// round a stem; in its colour's place how open to the sky it is, its own share (a fruit's: its colour); its own number how much of its card its stem is.
// Its kind's own numbers (forms/src/flora/cacti/chollas `painted`): u_leafA how long a card is for its half-width, its rows of tubercles, how much its spines hide,
// whether they stand alone; u_leafB their colour, its tubercles round it; u_barkA its old wood's; u_bark its skin's.
//! uses: made/blocks, made/flora

fn chollaWorn_(x: f32) -> f32 {
  return floor(0.5 * x) / 8.0;
}
fn chollaAlong_(x: f32) -> f32 {
  return x - 2.0 * floor(0.5 * x) - 0.5;
}
// Whether a spine passes a point so far along a card and so far out of its stem, in its half-widths, its spines `reach` long at the most: from each row
// several, each at its own slant (`fan` of it), thinner to its point. Finer than a pixel `px` wide, as wide as one and as many fewer.
fn chollaSpines_(x: f32, h: f32, side: f32, reach: f32, fan: f32, px: f32) -> bool {
  let every: f32 = tr.u_leafA.x / max(tr.u_leafA.y, 1.0);
  let lone: bool = tr.u_leafA.w > 0.5;
  let many: i32 = select(2 + i32(6.0 * tr.u_leafA.z + 0.5), 1, lone);
  for (var k: i32 = 0; k < many + fr.u_zero; k++) {
    let turn: f32 = f32(k) * 2.4 + side;
    let slant: f32 = select(1.25 * sin(turn), 0.5 * sin(turn), lone) * fan;
    let at: f32 = (x - slant * h) / every + 0.37 * f32(k) + 0.21 * side;
    let own: f32 = h_trees(vec2f(floor(at) + 17.0 * f32(k), side + 3.0));
    let long: f32 = reach * (0.5 + 0.5 * own);
    if (h > long || (lone && own < 0.35)) {
      continue;
    }
    let fine: f32 = select(0.02, 0.03, lone) * (1.0 - 0.75 * h / long);
    let wide: f32 = max(fine, 0.55 * px);
    if (abs(fract(at) - 0.5) * every < wide * sqrt(1.0 + slant * slant) && fract(own * 57.3) * wide < fine) {
      return true;
    }
  }
  return false;
}
fn offChollaBy_(m: i32, uv: vec2f, stem: f32, px: f32) -> bool {
  if (m == 71) {
    // (Each fruit hung from the last, a little aside, widest at its lower half.)
    let own: f32 = h_trees(vec2f(floor(uv.x), 5.0)) - 0.5;
    let f: f32 = fract(uv.x);
    return abs(uv.y - 0.3 * own) > (0.3 + 0.4 * sqrt(max(sin(3.1416 * f), 0.0)) * (0.75 + 0.35 * f)) * (0.85 + 0.3 * own);
  }
  if (m != 69) {
    return false;
  }
  // (Its stem, rounded at its end; its spines out of it, and past its end.)
  let x: f32 = chollaAlong_(uv.x) * tr.u_leafA.x;
  let past: f32 = max(x - (tr.u_leafA.x - 1.0), 0.0);
  let out: f32 = length(vec2f(past, uv.y));
  if (out < stem) {
    return false;
  }
  let bare: f32 = 1.0 - chollaWorn_(uv.x) * 1.2;
  let side: f32 = select(0.0, 1.0, uv.y > 0.0);
  if (past > 0.0) {
    // (Round its end, by their angle.)
    let round_: f32 = atan2(uv.y, past) * 0.6;
    return !chollaSpines_(round_ + 7.0, out - stem, side, (1.0 - stem) * bare, 0.25, px);
  }
  return !chollaSpines_(x, out - stem, side, (1.0 - stem) * bare, 1.0, px);
}
fn offCholla_(m: i32, uv: vec2f, stem: f32) -> bool {
  return offChollaBy_(m, uv, stem, 0.5 * (fwidth(uv.x) * tr.u_leafA.x + fwidth(uv.y)));
}
// (In a sun's map, whose pixels are no measure of a card's.)
fn offChollaShade_(m: i32, uv: vec2f, stem: f32) -> bool {
  return offChollaBy_(m, uv, stem, 0.03);
}

// A stem's skin so far along it, `turn` tubercles round it: each a swelling, light on its head, dark between them; its spines a star on each, or, too fine
// to be seen, their share of it; worn, its old wood's, its tubercles low, cracked along.
fn chollaSkin_(along: f32, turn: f32, worn: f32, own: f32, px: f32) -> vec3f {
  let rows: f32 = max(tr.u_leafA.y, 1.0);
  let row: f32 = floor(along * rows);
  let q: vec2f = vec2f(fract(along * rows) - 0.5, fract(turn + 0.5 * row) - 0.5);
  let high: f32 = smoothstep(0.62, 0.08, length(q * vec2f(0.95, 1.15)));
  let skin: vec3f = tr.u_bark * (0.66 + 0.46 * high) * (0.94 + 0.12 * own);
  // (A star of rays from its areole, over its middle.)
  let s: vec2f = q - vec2f(0.12, 0.0);
  let r: f32 = length(s);
  let hides: f32 = tr.u_leafA.z * (1.0 - smoothstep(0.1, 0.6, worn));
  let ray: f32 = abs(fract(atan2(s.y, s.x) * (1.0 + 9.0 * tr.u_leafA.z) / 6.2831853 + 0.37 * h_trees(vec2f(row, floor(turn + 0.5 * row)))) - 0.5) * r;
  let near: f32 = smoothstep(0.09, 0.03, ray) * smoothstep(0.66, 0.3, r);
  // (The more of them, the less of it is seen between.)
  let coat: f32 = hides * hides;
  let spined: f32 = mix(min(1.0, near + 0.85 * coat), 0.6 + 0.35 * coat, smoothstep(0.15, 0.6, px * rows)) * (1.0 - (1.0 - hides) * (1.0 - hides));
  let young: vec3f = mix(skin, tr.u_leafB.xyz * mix(0.82 + 0.2 * high, 0.7 + 0.12 * high + 0.2 * near, coat), spined);
  let crack: f32 = vn3_plant(vec3f(along * rows * 0.9, turn * 5.0, 9.0 * own));
  let old: vec3f = tr.u_barkA.xyz * (0.72 + 0.34 * crack + 0.16 * high);
  return mix(young, old, smoothstep(0.12, 0.7, worn));
}
fn chollaPaint_(m: i32, uv: vec2f, colour: vec3f, stem: f32, foliage: ptr<function, f32>) -> vec3f {
  if (m == 71) {
    let own: f32 = h_trees(vec2f(floor(uv.x), 5.0));
    return colour * (1.05 - 0.4 * uv.y * uv.y) * (0.72 + 0.3 * smoothstep(0.0, 0.35, fract(uv.x))) * (0.86 + 0.28 * own);
  }
  let worn: f32 = chollaWorn_(uv.x);
  let along: f32 = chollaAlong_(uv.x);
  let px: f32 = fwidth(uv.x);
  if (m == 70) {
    return chollaSkin_(clamp(along, 0.0, 1.0), uv.y, worn, colour.y, px) * colour.x;
  }
  let out: f32 = abs(uv.y) / max(stem, 0.05);
  let x: f32 = along * tr.u_leafA.x;
  let past: f32 = max(x - (tr.u_leafA.x - 1.0), 0.0);
  if (length(vec2f(past, uv.y)) < stem) {
    // (Its card's own stem, where it has no other: round, darker to its sides.)
    let turn: f32 = asin(clamp(uv.y / max(stem, 0.05), -1.0, 1.0)) / 3.1416 * 0.5 * tr.u_leafB.w;
    return chollaSkin_(clamp(along * 1.1, 0.0, 1.0), turn, worn, colour.y, px) * (1.0 - 0.3 * out * out) * colour.x;
  }
  // (Its spines: light through them, brighter to their points.)
  *foliage = 0.5;
  let h: f32 = clamp((abs(uv.y) - stem) / max(1.0 - stem, 0.05), 0.0, 1.0);
  return tr.u_leafB.xyz * (0.8 + 0.28 * h) * (0.92 + 0.16 * colour.y) * mix(0.6, 1.0, colour.x);
}
