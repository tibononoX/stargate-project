// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/treePlacesGlsl, made/treeStands, placeLists

fn main_() {
  let t: vec2i = vec2i(gl_FragCoord.xy) + 5;
  let at0: vec2i = fr.u_first + vec2i(gl_FragCoord.xy);
  let c: vec4u = fetch_u_grown(t, 0);
  o = c;
  if (c.w == 0u || (c.w & 2u) != 0u) {
    return;
  }
  let h: u32 = cellHash(at0);
  let order: f32 = orderOf(ageIn(c.z), kindIn(c.z) == 14, chanceOf(h));
  let reach: f32 = reachOf(c.z);
  let at: vec2f = placeIn(c.x);
  for (var k: i32 = 0; k < 121 + fr.u_zero; k++) {
    let by: vec2i = vec2i(k % 11, k / 11) - 5;
    let n: vec4u = fetch_u_grown(t + by, 0);
    if (n.w == 0u || (n.w & 2u) != 0u) {
      continue;
    }
    let hn: u32 = cellHash(at0 + by);
    // (Only those that come before it: never itself.)
    if (orderOf(ageIn(n.z), kindIn(n.z) == 14, chanceOf(hn)) < order && offBy(vec2f(by) + placeIn(n.x) - at) < roomOf(h, hn, reach, reachOf(n.z))) {
      // (What grows there in its place, below: LOWER.)
      let kind: u32 = (c.z >> 20u) & 31u;
      var t1_: vec4u;
      if ((c.w & 12u) == 0u) {
        t1_ = vec4u(0u);
      } else {
        t1_ = vec4u(c.xy, ((c.z >> 25u) | ((kind * 7u + lowAge(drawOf(h, 2u))) << 7u)) | (c.z & 983040u), c.w | 2u);
      }
      o = t1_;
      return;
    }
  }
}

var<private> o: vec4u;

fn roomOf(a: u32, b: u32, ra: f32, rb: f32) -> f32 {
  return 2.0 * max(ra, rb) * mix(0.4, 0.56, f32(((a ^ b) >> 9u) & 255u) / 256.0);
}
