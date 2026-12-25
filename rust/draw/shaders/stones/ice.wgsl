//! uses: falls, falls/shade, made/blocks, made/strewn, stones/faced, stones/kinds

// Ice that stands on ice, and what broke off it (rust-plan/20-the-ground, part 15, I5; the owner, 2026-12-25: "All are amazing, but this on the picture looks
// off, it doesn't match the ground well visually", of what had fallen): blue where it broke, white where the frost and the sun have eaten it, the years' beds
// straight through it; lit from inside, but only by what sun reaches it. What fell belongs to the ground it lies on: more than a third of that ground's
// colour, the smaller the more, its dust or its snow on its flat tops.

// The flat faces its breaks leave, one a cell of 1 across, cut straight between them: how each leans, all over it alike; a number of its own.
fn icePlanes_(p: vec3f) -> vec4f {
  let from_: vec3f = floor(p - 0.5);
  var least: f32 = 9.0;
  var most: vec4f = vec4f(0.0);
  for (var k: i32 = 0; k < 8; k++) {
    let cell: vec3f = from_ + vec3f(f32(k & 1), f32((k >> 1u) & 1), f32(k >> 2u));
    let a: f32 = rockNumber(cell.xy + cell.z * vec2f(13.0, 29.0));
    let b: f32 = rockNumber(cell.yz + cell.x * vec2f(31.0, 7.0));
    let d: vec3f = abs(p - cell - 0.5 - 0.7 * (vec3f(b, fract(b * 23.0), fract(b * 71.0)) - 0.5));
    let far: f32 = max(d.x, max(d.y, d.z)) + 0.25 * a;
    if (far < least) {
      least = far;
      most = vec4f(vec3f(a, fract(a * 37.0), fract(a * 91.0)) - 0.5, fract(a * 53.0));
    }
  }
  return most;
}

// Its colour there, before the ground on its foot and the snow; how much light it lets through, 0 to 1. `n` its way out, bent by its breaks; `ground` its ground's
// colour; `r` its ball's half width, m; `over` how high over its ground, m; `up` how much it faces the sky; the rest as stones/dressed has it.
fn icedStone_(kind: i32, o: On_, n: ptr<function, vec3f>, ground: vec3f, r: f32, over: f32, edge_: f32, own: f32, px: f32, up: f32) -> vec4f {
  rockPx_ = px;
  let row: vec4f = stoneTold_(kind, 7);
  let old: bool = icedOld_(kind);
  let stands: bool = icedStands_(kind);
  let n0: vec3f = *n;
  var f: vec3f = normalize(cross(o.dx, o.dy));
  f = select(f, -f, dot(f, n0) < 0.0);
  let rim: Rim_ = rimOf_(o, f, n0, edge_);
  // (Its breaks lie aslant, no two pieces of ice alike; as wide as it is big.)
  let aslant: mat3x3f = mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64);
  let else_: vec3f = 31.0 * vec3f(own, fract(own * 7.31), fract(own * 23.17));
  let q: vec3f = aslant * o.at;
  let s: f32 = clamp(0.26 * r, 0.12, 1.5);
  let wide: vec4f = icePlanes_(q / s + else_);
  let small: vec4f = icePlanes_(vec3f(1.0, 1.35, 1.0) * q / (0.28 * s) + else_.zxy);
  let left_: vec2f = 1.0 - smoothstep(vec2f(0.25), vec2f(0.9), px / vec2f(s, 0.28 * s));
  let steps: vec3f = 0.52 * left_.x * wide.xyz + 0.3 * left_.y * small.xyz;
  // Its pictures: each flat side its own piece of them; on what is large, once more at some five times the size, or it was seen again and again.
  let u0: vec3f = normalize(cross(select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(rim.face.y) > 0.8), rim.face));
  let turn: f32 = 2.7 * rim.face.x + 1.9 * rim.face.z + 6.2832 * own;
  facedU_ = cos(turn) * u0 + sin(turn) * cross(rim.face, u0);
  facedV_ = cross(rim.face, facedU_);
  let by: vec2f = vec2f(fract(own * 7.31), fract(own * 23.17));
  let much: f32 = clamp(1.4 / r, 0.12, 3.0);
  let eaten: f32 = smoothstep(0.42, 0.62, 0.7 * rockRelief(vec3f(1.0, 0.6, 1.0) * q + else_, much).x + 0.3 * rockRelief(q + else_.yzx, 3.6 * much).x);
  var tone: f32 = 0.0;
  var climb: vec3f = vec3f(0.0);
  if (row.x >= 0.0) {
    let layers: vec2i = vec2i(round(row.xy));
    let broke: Side_ = sideOf_(o.at, o.dx, o.dy, facedU_, facedV_, by, layers.x, FACED_WIDE_);
    let ate: Side_ = sideOf_(o.at, o.dx, o.dy, facedU_, facedV_, by.yx, layers.y, FACED_WIDE_);
    let mean: vec2f = vec2f(look_u_looks(vec3f(0.5, 0.5, f32(layers.x)), 9.0).x, look_u_looks(vec3f(0.5, 0.5, f32(layers.y)), 9.0).x);
    tone = mix(broke.tone - mean.x, ate.tone - mean.y, eaten);
    climb = mix(broke.climb, 0.8 * ate.climb, eaten);
    if (r > 1.2) {
      let large: Side_ = sideOf_(o.at, o.dx, o.dy, facedU_, facedV_, by + 0.31, layers.x, 5.3);
      tone = 0.6 * tone + 0.8 * (large.tone - mean.x);
      climb = 0.75 * climb + 0.9 * large.climb;
    }
  }
  // (An edge is rubbed pale, a thin line that comes and goes.)
  var scoured_: f32 = 0.0;
  if (rim.wide > 0.0) {
    scoured_ = smoothstep(0.03, 0.14, 1.0 - dot(rim.face, rim.mid)) * (1.0 - smoothstep(0.004 * r, 0.02 * r + px, rim.off)) * smoothstep(0.35, 0.65, rockRelief(q + else_, 2.6 * much).x);
  }
  *n = normalize(rim.face - steps + 0.6 * (n0 - rim.face) - climb + rim.face * dot(rim.face, climb));
  // The years' beds, straight through it, in what stands.
  var bed: f32 = 0.0;
  if (stands) {
    bed = layer_(o.at.y + 0.09 * o.at.x + 0.05 * o.at.z, clamp(0.11 * r, 0.25, 1.1), 0.12, own, px).x;
  }
  var c: vec3f = mix(vec3f(0.33, 0.60, 0.70), vec3f(0.82, 0.88, 0.92), clamp(0.2 + 0.75 * eaten + 0.4 * bed + 0.2 * (wide.w - 0.5) + 0.9 * tone + 0.35 * scoured_, 0.0, 1.0));
  c *= (1.0 + 0.5 * tone) * stoneTold_(kind, 1).xyz / vec3f(0.78, 0.85, 0.90);
  var clear: f32 = mix(1.0, 0.35, eaten);
  if (old) {
    c = mix(c, vec3f(0.60, 0.61, 0.62), 0.55) * select(1.0, mix(0.62, 1.0, smoothstep(0.0, 0.7 * r, over)), stands);
    clear *= 0.55;
  }
  // What fell, of its ground; on what lies flat, its ground's dust on what fell, snow on what stands (the old: its frost).
  let ragged: f32 = 0.5 * (rockRelief(q + else_, 5.0).x - 0.5);
  if (!stands) {
    // (Less of a white one: they are its own ice, and on snow there was nothing left of them to see.)
    let of_: f32 = icedGround_(r) * (1.0 - 0.6 * smoothstep(0.55, 0.8, min(ground.x, ground.z)));
    c = mix(c, ground * (0.86 + 0.28 * eaten + 0.5 * tone), of_);
    let dusty: f32 = 1.37 * of_ * smoothstep(0.55, 0.85, up + ragged);
    c = mix(c, ground, dusty);
    clear *= (1.0 - 0.97 * of_) * (1.0 - dusty);
  } else {
    let flat_: f32 = smoothstep(0.55, 0.8, up + 0.5 * ragged);
    c = mix(c, select(vec3f(0.84, 0.88, 0.91), ground * 1.1, old), flat_);
    clear *= 1.0 - 0.8 * flat_;
  }
  facedHigh_ = clamp(0.5 + 1.2 * tone, 0.0, 1.0);
  return vec4f(max(c, vec3f(0.0)), clear);
}

// What light comes out of it there, besides what its face gives back: the star's, what is left of it after so much ice, blue the longer its way, where that star
// shines on the ice before it; the sky's, blue in its hollows; the sky's again off a face seen from low over it, the star itself off one that throws it to the eye.
// `n` its way out, bent; `out_` the way out of its side; `look` from the eye to it; `r` its half width, m; `edge_` how much of an edge it is; `left` how much light is left.
fn icedLight_(l: Falls_, clear: f32, at: vec3f, n: vec3f, out_: vec3f, look: vec3f, r: f32, edge_: f32, left: f32, open_: f32) -> vec3f {
  if (clear < 0.01) {
    return vec3f(0.0);
  }
  let deep: f32 = mix(0.1, min(0.55 * r, 4.0), smoothstep(0.5, -0.6, dot(mix(n, out_, 0.6), l.to))) * (1.0 - 0.75 * edge_);
  // (Asked from out of its own shade, past its own far side.)
  let there: f32 = openAt(at + l.to * max(deep + 0.4, 1.25 * r), l.to);
  let toward: f32 = max(dot(look, l.to), 0.0);
  let glow: vec3f = exp(-vec3f(1.15, 0.30, 0.22) * (deep + 0.35)) * (0.13 + 0.4 * toward * toward) * there * smoothstep(-0.02, 0.06, l.to.y);
  let low: f32 = pow(1.0 - clamp(-dot(n, look), 0.0, 1.0), 5.0);
  let star: f32 = 0.5 * pow(max(dot(n, normalize(l.to - look)), 0.0), 90.0) * open_;
  return clear * (l.direct * (glow * vec3f(0.55, 0.95, 1.0) + star) + l.ambient * (1.1 * (1.0 - left) * vec3f(0.03, 0.40, 0.62) + 0.35 * low * left));
}
