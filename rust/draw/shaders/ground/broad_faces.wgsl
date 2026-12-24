//! uses: bound, ground/painting, made/blocks

// The second face of a ground, laid 7.3 m wide and again 31 m: what is seen of it from some metres up to 250 m (rust-plan/20, part 17; the owner, 2026-12-24, of the
// grounds seen from above: "looks bad from this point of view"). One soft cloud had been the second face of seventeen of them: rock, scree, earth and mud alike, a
// blur. Each has its own now, with edges: stones and clods in crowds, plates and their cracks, slabs, a wet place with a border.

// What lies on it, in three sizes, as many of each as `much` has: in crowds (`crowd`: things_' own), hard little things with their shade, bare ground between.
// `round_`: how worn; `cut`: how broken; `flat_`: how little they stand (leaves: 1).
fn broadLying_(uv: vec2f, salt: i32, much: vec3f, crowd: vec3f, round_: f32, cut: f32, flat_: f32) -> vec2f {
  let at: vec2f = bent_(uv, 0.008, 11, salt + 1);
  let low: f32 = swells_(uv, 3, salt + 3, 3);
  let mid: f32 = swells_(uv, 14, salt + 5, 3);
  let fine: f32 = swells_(uv, 70, salt + 8, 2);
  let tall: f32 = 0.7 * (1.0 - 0.7 * flat_);
  let a: Laid_ = things_(at, 18, salt + 11, Things_(much.x, 0.25, 0.95, 2.6, 1.5, 6, round_, tall, 0.2, 0.3, 2.2, 0.12, crowd, 4, cut));
  let b: Laid_ = things_(at, 40, salt + 13, Things_(much.y, 0.3, 1.1, 2.0, 1.4, 6, round_, tall, 0.2, 0.3, 2.0, 0.15, crowd + vec3f(0.08, -0.08, 0.0), 4, cut));
  let c: Laid_ = things_(at, 84, salt + 15, Things_(much.z, 0.45, 1.2, 1.6, 1.3, 5, round_, tall, 0.15, 0.3, 2.0, 0.2, crowd + vec3f(0.08, -0.12, 0.08), 5, cut));
  let hs: vec3f = vec3f(rests_(a, 18, 0.5), rests_(b, 40, 0.34), rests_(c, 84, 0.2));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  let is: f32 = smoothstep(0.0, 0.04, on);
  var l: Laid_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let foot: f32 = max(a.foot, max(0.8 * b.foot, 0.6 * c.foot)) * (1.0 - is);
  return vec2f(0.46 + 0.05 * low + 0.045 * mid + 0.05 * fine - 0.15 * foot + is * (0.08 + 0.09 * rounded_(l) * (1.0 - 0.6 * flat_) + 0.15 * (l.id - 0.5)),
    clamp(0.3 + 0.2 * low + 0.1 * mid + 0.04 * fine + on, 0.0, 1.0));
}
// Plates `n` a side, each its own tone, a crack between so wide where one is open (`share` of them), a third as wide ones begun in some places; `rim`: raised and
// pale where they meet, as salt is, in place of a crack.
fn broadPlates_(uv: vec2f, salt: i32, n: i32, share: f32, wide: f32, rim: f32) -> vec2f {
  let at: vec2f = bent_(bent_(uv, 0.014, 8, salt + 1), 0.004, 34, salt + 3);
  let low: f32 = swells_(uv, 3, salt + 5, 3);
  let mid: f32 = swells_(uv, 14, salt + 7, 3);
  let fine: f32 = swells_(uv, 66, salt + 10, 2);
  let c: vec3f = joints_(at, n, salt + 13, share, wide);
  let d: vec3f = joints_(at, 3 * n, salt + 15, share, wide);
  let some: f32 = smoothstep(-0.05, 0.2, swell_(uv, 5, salt + 17)) * (1.0 - rim);
  let crack: f32 = max(c.x, 0.55 * some * d.x) * (1.0 - rim);
  let edge: f32 = rim * max(c.x, 0.6 * c.y);
  return vec2f(0.5 + 0.05 * low + 0.045 * mid + 0.045 * fine + 0.1 * (c.z - 0.5) + 0.04 * some * (d.z - 0.5) - 0.24 * crack + 0.17 * edge,
    clamp(0.46 + 0.2 * low + 0.1 * mid + 0.04 * fine + 0.06 * (c.z - 0.5) - 0.2 * crack + 0.2 * edge, 0.0, 1.0));
}
// Bare rock. 0, broken: blocks whose flat tops lean each its own way, the gaps between some of them open. 1, worn: long swells, a few long cracks, stains with a
// border where water runs, lichen in patches where there is life. 2, in beds: slab on slab, stepped, the foot of each dark.
fn broadRock_(uv: vec2f, salt: i32, how: i32, life: f32) -> vec2f {
  let at: vec2f = bent_(bent_(uv, 0.012, 7, salt + 1), 0.003, 40, salt + 3);
  let low: f32 = swells_(uv, 3, salt + 5, 3);
  let mid: f32 = swells_(uv, 13, salt + 7, 4);
  let fine: f32 = swells_(uv, 66, salt + 11, 2);
  var tone: f32 = 0.5 + 0.05 * low + 0.05 * mid + 0.05 * fine;
  var high: f32 = 0.5 + 0.2 * low + 0.12 * mid + 0.04 * fine;
  if (how == 0) {
    let f: vec3f = faces_(at, 9, salt + 13, 0.5, 0.5);
    let c: vec3f = joints_(at, 9, salt + 13, 0.7, 0.05);
    tone += 0.16 * (f.y - 0.5) - 0.22 * c.x;
    high += 0.34 * f.x - 0.16 * c.x;
  } else if (how == 1) {
    let j: f32 = splits_(at, 5, salt + 17, 0.5, 2.4, 0.03);
    // (Lichen in small rounds, crowded here and none there; in patches as wide as a man they were camouflage.)
    let r: Laid_ = things_(bent_(uv, 0.005, 40, salt + 23), 38, salt + 25, Things_(0.75 * life, 0.25, 1.15, 2.2, 1.3, 8, 0.9, 0.5, 0.0, 0.0, 4.0, 0.05, vec3f(0.02, 0.0, 0.3), 4, 0.0));
    let runs: f32 = smoothstep(0.0, 0.3, swells_(at, 5, salt + 19, 4));
    tone += 0.12 * smoothstep(0.0, 0.1, r.h) - 0.06 * runs - 0.24 * j;
    high -= 0.14 * j;
  } else {
    let b: vec4f = beds_(at, 8, salt + 27, 6.0, 0.12);
    tone += 0.12 * (b.y - 0.5) - 0.2 * b.z + 0.1 * b.w;
    high += 0.09 * (b.x - 3.0);
  }
  return vec2f(tone, clamp(high, 0.0, 1.0));
}
// Wet ground: low places flat and dark, their border clear, a small bank round them; so much of it (`level`, of a noise about a half), hummocks between (`hump`); how
// much darker (`dark`).
fn broadWet_(uv: vec2f, salt: i32, level: f32, hump: f32, dark: f32) -> vec2f {
  let low: f32 = swells_(uv, 4, salt + 1, 4);
  let mid: f32 = swells_(bent_(uv, 0.02, 9, salt + 5), 15, salt + 7, 3);
  let fine: f32 = swells_(uv, 66, salt + 10, 2);
  let own: f32 = 0.5 + 0.6 * low + 0.16 * mid + 0.03 * fine;
  let wet: f32 = 1.0 - smoothstep(-0.012, 0.012, own - level);
  let bank: f32 = exp(-60.0 * abs(own - level - 0.02));
  let h: Laid_ = things_(uv, 26, salt + 13, Things_(hump, 0.4, 1.1, 1.6, 1.3, 8, 1.0, 0.5, 0.1, 0.1, 2.0, 0.14, vec3f(0.2, -0.1, 0.2), 4, 0.0));
  let up: f32 = rests_(h, 26, 0.3) * (1.0 - wet);
  let is: f32 = smoothstep(0.0, 0.05, up);
  return vec2f(0.52 + 0.05 * low + 0.06 * mid + 0.06 * fine * (1.0 - wet) - dark * wet + 0.04 * bank - 0.08 * h.foot * (1.0 - is) * (1.0 - wet) + is * (0.07 + 0.08 * (h.id - 0.5)),
    clamp(max(own, level) - 0.08 + up, 0.0, 1.0));
}
// What the wind lays: long low waves, `n` a square, steep to one side, in trains that begin and end, flat sand between; so strong. (Never snow: laid
// metres apart they showed on it from afar as a faint weave, 2026-12-12.)
fn broadWind_(uv: vec2f, salt: i32, n: f32, strong: f32) -> vec2f {
  let low: f32 = swells_(uv, 3, salt, 3);
  let fine: f32 = swells_(uv, 60, salt + 3, 2);
  let r: vec2f = ripples_(bent_(uv, 0.008, 9, salt + 5), vec3f(1.0, n, 1.0), vec3f(0.0, n + 1.0, 0.8), vec3f(2.0, n - 1.0, 0.7), salt + 7);
  let alive: f32 = strong * smoothstep(0.1, 0.5, r.y) * smoothstep(-0.25, 0.15, swell_(uv, 3, salt + 17));
  let x: f32 = rippled_(r.x);
  return vec2f(0.48 + 0.05 * low + 0.035 * fine + 0.03 * grain_(uv, salt + 19) + alive * (0.05 * (x - 0.4) + 0.05 * smoothstep(0.62, 1.0, x)),
    clamp(0.44 + 0.26 * low + 0.03 * fine + 0.42 * alive * (x - 0.4), 0.0, 1.0));
}
// Grass from above: its tufts, of two sizes, thick here and thin there, hardly a tone of their own (it is by its tone that a grass has its soil and its straw).
fn broadTufts_(uv: vec2f, salt: i32, share: f32) -> vec2f {
  let at: vec2f = bent_(uv, 0.008, 12, salt + 1);
  let low: f32 = swells_(uv, 4, salt + 3, 3);
  let mid: f32 = swells_(at, 13, salt + 6, 3);
  let crowd: vec3f = vec3f(0.25, -0.2, 0.2);
  let a: Laid_ = things_(at, 34, salt + 11, Things_(share, 0.4, 1.2, 1.8, 1.4, 9, 0.9, 0.6, 0.1, 0.2, 2.0, 0.16, crowd, 4, 0.2));
  let b: Laid_ = things_(at, 76, salt + 13, Things_(share, 0.5, 1.25, 1.5, 1.4, 8, 0.9, 0.6, 0.1, 0.2, 2.0, 0.2, crowd + vec3f(0.15, -0.1, 0.0), 5, 0.2));
  let on: f32 = max(rests_(a, 34, 0.36), rests_(b, 76, 0.22));
  let is: f32 = smoothstep(0.0, 0.05, on);
  var l: Laid_ = b;
  if (rests_(a, 34, 0.36) >= on) { l = a; }
  return vec2f(0.5 + 0.02 * mid - 0.04 * max(a.foot, 0.7 * b.foot) * (1.0 - is) + is * (0.012 + 0.03 * rounded_(l) + 0.04 * (l.id - 0.5)), clamp(0.36 + 0.24 * low + 0.12 * mid + on, 0.0, 1.0));
}
