// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/treePlacesGlsl, placeLists

fn main_() {
  let t: vec2i = vec2i(gl_FragCoord.xy) + 3;
  let at0: vec2i = fr.u_first + vec2i(gl_FragCoord.xy);
  let c: vec4u = fetch_u_grown(t, 0);
  // (One of the roof's: what might have grown there in its place left out.)
  o = vec4u(c.xy, select(c.z, c.z & 1048575u, (c.w & 2u) == 0u), c.w);
  if (c.w == 0u || (c.w & 2u) == 0u) {
    return;
  }
  let h: u32 = cellHash(at0);
  let order: f32 = chanceOf(h);
  let reach: f32 = reachOf(c.z);
  let at: vec2f = placeIn(c.x);
  var covered: bool = false;
  var out_: bool = false;
  for (var k: i32 = 0; k < 49 + fr.u_zero; k++) {
    let by: vec2i = vec2i(k % 7, k / 7) - 3;
    let n: vec4u = fetch_u_grown(t + by, 0);
    if (n.w == 0u || (by.x == 0 && by.y == 0)) {
      continue;
    }
    let off: f32 = offBy(vec2f(by) + placeIn(n.x) - at);
    let its: f32 = reachOf(n.z);
    if ((n.w & 2u) == 0u) {
      let age: i32 = ageIn(n.z);
      if (off < max(1.6, select(0.0, 1.1 * its, age == 0 || age == 1))) {
        out_ = true;
      }
      if (off < its && age != 5 && age != 6) {
        covered = true;
      }
    } else if (max(abs(by.x), abs(by.y)) <= 2) {
      let hn: u32 = cellHash(at0 + by);
      if (chanceOf(hn) < order && off < roomOf(h, hn, reach, its)) {
        out_ = true;
      }
    }
    if (out_) {
      break;
    }
  }
  if (out_ || (c.w & select(8u, 4u, covered)) == 0u) {
    o = vec4u(0u);
  }
}

var<private> o: vec4u;

fn roomOf(a: u32, b: u32, ra: f32, rb: f32) -> f32 {
  return 2.0 * max(ra, rb) * mix(0.4, 0.56, f32(((a ^ b) >> 9u) & 255u) / 256.0);
}
