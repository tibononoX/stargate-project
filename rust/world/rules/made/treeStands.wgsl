// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/crowns, made/treePlacesGlsl

fn lowAge(h2: u32) -> u32 {
  return select(0u, 1u, f32((h2 >> 16u) & 255u) / 256.0 < 0.35);
}

fn lowSize(h2: u32, age: u32) -> f32 {
  let s: f32 = f32(h2 >> 24u) / 256.0;
  return select(0.7 + 0.4 * s, 0.62 + 0.2 * s, age == 1u);
}

fn byteOf(h: u32, at: i32) -> f32 {
  return f32((h >> u32(at)) & 255u) / 256.0;
}

// (A place by its cell and where in it: a cell's number is in the millions, where a float tells no more than an eighth of one. Worked out from the corner it is counted from.)
fn stageAt(apart: bool, cell: vec2i, in_: vec2f, aside: u32) -> i32 {
  let S: i32 = select(8, 12, apart);
  let from_: vec2i = cell / S;
  let p: vec2f = vec2f(cell - from_ * S) + in_ + 1.6071428571428572 * (vec2f(byteOf(aside, 0) + byteOf(aside, 8), byteOf(aside, 16) + byteOf(aside, 24)) - 1.0);
  let c: vec2i = vec2i(floor(p / f32(S)));
  var near: f32 = 1e9;
  var site: u32 = 0u;
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    let d: vec2i = c + vec2i(k % 3 - 1, k / 3 - 1);
    let h: u32 = drawOf(cellHash((from_ + d) * S), 12u);
    let l: f32 = length((vec2f(d) + vec2f(byteOf(h, 0), byteOf(h, 8))) * f32(S) - p);
    if (l < near) {
      near = l;
      site = h;
    }
  }
  let t: f32 = byteOf(site, 16);
  return select(select(2, 1, t < 1.0 - select(0.36, 0.4, apart)), 0, t < select(0.14, 0.1, apart));
}

// How much thicker the mothers near make it stand there; the number her kind is drawn by (-1: none near).
fn kinAt(apart: bool, cell: vec2i, in_: vec2f) -> vec2f {
  let c: vec2i = cell / 4;
  let at: vec2f = vec2f(cell - c * 4) + in_;
  var thick: f32 = 0.0;
  var most: f32 = 0.0;
  var who: f32 = -1.0;
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    let d: vec2i = vec2i(k % 3 - 1, k / 3 - 1);
    let h: u32 = drawOf(cellHash((c + d) * 4), 11u);
    if (byteOf(h, 0) >= select(0.7, 0.55, apart)) {
      continue;
    }
    let r: f32 = mix(5.0, select(12.0, 10.0, apart), byteOf(h, 8)) / 5.6;
    let to: vec2f = (vec2f(d) + 0.25 + 0.5 * vec2f(byteOf(h, 16), byteOf(h, 24))) * 4.0 - at;
    var k_: f32 = max(0.0, 1.0 - dot(to, to) / (r * r));
    k_ *= k_;
    thick += k_;
    if (k_ > most) {
      most = k_;
      who = f32((h ^ (h >> 13u)) & 1023u) / 1024.0;
    }
  }
  return vec2f(thick / select(0.11151796838914663, 0.06695947883627801, apart), who);
}

fn ageAt(stage: i32, t: f32, edge: f32, fate: f32, ancient: f32, dead: f32) -> u32 {
  let s: vec3f = select(select(vec3f(0.04, 0.12, 0.38), vec3f(0.06, 0.22, 0.66), stage == 1), vec3f(0.42, 0.5, 0.08), stage == 0);
  let e: f32 = select(0.0, 0.3 * edge, stage > 0);
  let oldest: f32 = ancient * select(select(2.4, 0.3, stage == 1), 0.0, stage == 0);
  if (fate < oldest * 0.25) {
    return 6u;
  }
  if (fate < oldest) {
    return 4u;
  }
  if (fate < oldest + dead * select(select(2.5, 0.9, stage == 1), 0.6, stage == 0)) {
    return 5u;
  }
  return select(select(select(3u, 2u, t < s.x + s.y + s.z + 0.5 * e), 1u, t < s.x + s.y + e), 0u, t < s.x + e);
}

const CROWN_AT: array<f32, 7> = array<f32, 7>(0.36, 0.64, 1.0, 1.32, 1.7, 0.3, 1.0);

const RANKS: array<f32, 7> = array<f32, 7>(0.6, 0.4, 0.2, 0.1, 0.0, 0.2, 0.0);

fn orderOf(age: i32, giant: bool, chance: f32) -> f32 {
  return select(RANKS[age], 0.06, giant && age < 4) + 0.4 * chance;
}
