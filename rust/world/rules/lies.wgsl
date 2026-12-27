//! uses: bushPlaces, herbPlaces, made/blocks, placeLists, stonePlaces, thingSizes, treePlaces

// Of what may lie big in a block's cells, what is clear of every tree's place and of its like that comes before. Its pass ours since 2026-12-22
// (the plant maker's slice 2, docs/plant-maker-plan/04): taken whole from tools/today/modules.mjs's made text (made/pass_lies, `TAKEN` there), for
// the room a world's own kinds take (`roomOf`) and its low cacti where too cold for them (`cactusWarm`). Today's lines kept as they were.
var<private> gl_FragCoord: vec4f;
fn liesCell(a: i32, b: i32) {
  gl_FragCoord = vec4f(f32(a) + 0.5, f32(b) + 0.5, 0.0, 1.0);
  main_();
}

fn main_() {
  let t: vec2i = vec2i(gl_FragCoord.xy) + 2;
  let c: vec4u = cactusWarm(fetch_u_grown(t, 0));
  o = c;
  if (c.w == 0u) {
    return;
  }
  let order: u32 = orderAt(fr.u_first + t);
  let room: f32 = roomOf(c);
  let at: vec2f = placeIn(c.x);
  for (var k: i32 = 0; k < 25 + fr.u_zero; k++) {
    let by: vec2i = vec2i(k % 5, k / 5) - 2;
    let tree: vec4u = fetch_u_trees(t + by, 0);
    let n: vec4u = cactusWarm(fetch_u_grown(t + by, 0));
    let e: vec2f = vec2f(by) + placeIn(tree.x) - at;
    let a: vec2f = vec2f(by) + placeIn(n.x) - at;
    let least: f32 = room + 1.5;
    var t1_: f32;
    if (n.w == 0u) {
      t1_ = 0.0;
    } else {
      t1_ = roomOf(n);
    }
    // (Those of a thicket grow into one another.)
    let apart: f32 = (room + t1_) * select(1.0, 0.4, n.w != 0u && ((n.z ^ c.z) & 8064u) == 0u && bushGathers_(i32((c.z >> 7u) & 63u)));
    if ((tree.w != 0u && dot(e * e, fr.u_metric.xz) + 2.0 * fr.u_metric.y * e.x * e.y < least * least) || (n.w != 0u && orderAt(fr.u_first + t + by) < order && dot(a * a, fr.u_metric.xz) + 2.0 * fr.u_metric.y * a.x * a.y < apart * apart)) {
      o = vec4u(0u);
      break;
    }
  }
}

var<private> o: vec4u;

// (A world's own kind's room from its block, its stones', its bushes', its small plants' and its cacti's; today's kinds' by their tables.)
fn roomOf(c: vec4u) -> f32 {
  let t: u32 = c.z;
  let kind: i32 = i32((t >> 7u) & 63u);
  if (isStone_(kind)) {
    return stoneRow_(stoneNth_(kind), 4).w * stoneWide_(stoneNth_(kind), f32(t & 127u) / 127.0);
  }
  if (isBush_(kind)) {
    return bushRoom_(kind) * (bushSized_(kind).x + bushSized_(kind).y * f32(t & 127u) / 127.0);
  }
  if (isHerb_(kind)) {
    return herbRoom_(kind) * (herbSized_(kind).x + herbSized_(kind).y * f32(t & 127u) / 127.0);
  }
  let s: vec2f = select(SIZED[min(kind, 42)], cactusSized(kind), kind >= CACTUS_AT_);
  let share: f32 = s.x + s.y * f32(t & 127u) / 127.0;
  return select(ROOMS[min(kind, 42)], cactusRoom(kind), kind >= CACTUS_AT_) * share;
}

// A big low cactus where its coldest season is colder than it lives through, by its warmth as its cell keeps it (pass_grown: its year's mean in
// eighths of a degree from -64, half its swing in eighths): the grey shrub it took the place of, its size's share the same (sizeIn), as if it had
// never been drawn; what else, as it was.
fn cactusWarm(c: vec4u) -> vec4u {
  let kind: i32 = i32((c.z >> 7u) & 63u);
  if (c.w == 0u || kind < CACTUS_AT_ || kind > 46 || cactusRow(kind, 1).z < 0.5) {
    return c;
  }
  let half_: u32 = (c.z >> 29u) | (((c.w >> 1u) & 31u) << 3u);
  let winter: f32 = f32((c.z >> 19u) & 1023u) / 8.0 - 64.0 - f32(half_) / 8.0;
  if (winter >= cactusLimit(kind)) {
    return c;
  }
  let shrub: i32 = select(24, bushAt_(9, true), world_.bushMany_ > 0.0);
  if (shrub < 0) {
    return vec4u(0u);
  }
  return vec4u(c.x, c.y, c.z - (u32(kind) << 7u) + (u32(shrub) << 7u), c.w);
}
