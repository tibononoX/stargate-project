// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/thingsGlsl, made/treePlacesGlsl, placeLists

fn main_() {
  let t: vec2i = vec2i(gl_FragCoord.xy) + 2;
  let c: vec4u = fetch_u_grown(t, 0);
  o = c;
  if (c.w == 0u) {
    return;
  }
  let order: u32 = orderAt(fr.u_first + t);
  let room: f32 = roomOf(c.z);
  let at: vec2f = placeIn(c.x);
  for (var k: i32 = 0; k < 25 + fr.u_zero; k++) {
    let by: vec2i = vec2i(k % 5, k / 5) - 2;
    let tree: vec4u = fetch_u_trees(t + by, 0);
    let n: vec4u = fetch_u_grown(t + by, 0);
    let e: vec2f = vec2f(by) + placeIn(tree.x) - at;
    let a: vec2f = vec2f(by) + placeIn(n.x) - at;
    let least: f32 = room + 1.5;
    var t1_: f32;
    if (n.w == 0u) {
      t1_ = 0.0;
    } else {
      t1_ = roomOf(n.z);
    }
    let apart: f32 = room + t1_;
    if ((tree.w != 0u && dot(e * e, fr.u_metric.xz) + 2.0 * fr.u_metric.y * e.x * e.y < least * least) || (n.w != 0u && orderAt(fr.u_first + t + by) < order && dot(a * a, fr.u_metric.xz) + 2.0 * fr.u_metric.y * a.x * a.y < apart * apart)) {
      o = vec4u(0u);
      break;
    }
  }
}

var<private> o: vec4u;

fn roomOf(t: u32) -> f32 {
  let kind: i32 = i32((t >> 7u) & 63u);
  let s: vec2f = SIZED[kind];
  return ROOMS[kind] * (s.x + s.y * f32(t & 127u) / 127.0);
}
