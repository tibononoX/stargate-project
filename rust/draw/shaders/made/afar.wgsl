// Made from the game's shaders by tools/today/modules.mjs.
//! uses: afar, bound, made/airNear, made/blocks, made/crowns, made/flora, made/lamps

var<private> v_look_afar: vec4f;

// Its kind's place by its half of the planet (YEAR_PIXEL_GLSL).
var<private> v_year: i32;

var<private> v_squash: vec3f;

var<private> v_p: vec3f;

var<private> v_centre: vec3f;

var<private> v_radius: f32;

var<private> v_toward: vec3f;

var<private> v_gone: f32;

// How much higher its ground is there, under one that lies, m.
var<private> v_low: f32;

// Its leaves' tint, how high over it its neighbours' shade begins (canopy.ts SHADE).
var<private> v_own: vec4f;

var<private> v_air_afar: vec4f;

var<private> v_shine_afar: vec4f;

fn seenBig(radius: f32) -> f32 {
  return clamp(radius / 10.0, 0.4, 1.1);
}

fn landOpen_afar(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__afar(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_afar = airAt(at, way, off, 1.0, &through);
  v_shine_afar = vec4f(through, landOpen_afar(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

// A tree: how far under its top its neighbours' shade begins, m (n: its ground's way up; thick: how thick its wood is, 0 to 1; chance: its own, 0 to 1).
fn shadeUnder(n: vec3f, thick: f32, chance: f32) -> f32 {
  return steepOn(n, fr.u_sunTo) * (4.0 - (7.7 / max(thick, 0.02) - 4.0) * log(1.0 - 0.999 * chance));
}

// How much light is left on a far tree's stem and its boughs, under its own crown (near, the sun's maps shade them).
const STEM_AO: f32 = 0.55;

var<private> cover__afar: f32 = 1.0;

var<private> o_clip: vec4f;

fn yearPixel(at: i32, k: f32, leaves: f32) -> i32 {
  let bloom: vec4f = fa.u_kindYears[at * 2];
  let fruit: vec4f = fa.u_kindYears[at * 2 + 1];
  if (k < fruit.w) {
    return 2;
  }
  if (k < fruit.w + bloom.w) {
    return 1;
  }
  return select(-1, 0, k < leaves);
}

fn yearColour(at: i32, is: i32, k: f32) -> vec3f {
  return select(fa.u_kindYears[at * 2].xyz * (0.86 + 0.2 * fract(k * 61.7)), fa.u_kindYears[at * 2 + 1].xyz * (0.82 + 0.36 * fract(k * 97.3)), is == 2);
}

// Its leaves' colour with its flowers and its fruit among them, on the whole, as it is seen from where none is told from the next: each a pixel alone, they were
// white specks over the far crowns (the owner's video, 2026-12-15).
fn yearMean(at: i32, leaf: vec3f, leaves: f32) -> vec3f {
  let bloom: vec4f = fa.u_kindYears[at * 2];
  let fruit: vec4f = fa.u_kindYears[at * 2 + 1];
  let on: f32 = fruit.w + bloom.w;
  let all_: f32 = max(max(leaves, on), 1e-3);
  return (leaf * (all_ - on) + bloom.xyz * bloom.w * 0.96 + fruit.xyz * fruit.w) / all_;
}

fn octOf_afar(d_in: vec3f) -> vec2f {
  var d = d_in;
  d.y = max(d.y, 0.0);
  d /= abs(d.x) + abs(d.y) + abs(d.z);
  return vec2f(d.x + d.z, d.x - d.z);
}

fn wayOf(uv: vec2f) -> vec3f {
  let x: f32 = 0.5 * (uv.x + uv.y);
  let z: f32 = 0.5 * (uv.x - uv.y);
  return normalize(vec3f(x, 1.0 - abs(x) - abs(z), z));
}

fn frameOf(d: vec3f, right: ptr<function, vec3f>, up: ptr<function, vec3f>) {
  let r: vec3f = cross(vec3f(0.0, 1.0, 0.0), d);
  *right = select(normalize(r), vec3f(1.0, 0.0, 0.0), length(r) < 1e-4);
  *up = cross(d, (*right));
}

fn litLight_afar(col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = fr.u_ambient * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + fr.u_direct * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3f(1.12, 1.14, 0.7) + col * fr.u_direct * vec3f(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * fr.u_direct * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * fr.u_groundLight * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}

fn litBy_afar(col: vec3f, facing: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  return richer(litLight_afar(col, litFacing(facing, foliage), up, foliage, ao, through, open_));
}

fn litTree_afar(col: vec3f, n: vec3f, foliage: f32, ao: f32, way: vec3f, open_: f32) -> vec3f {
  return litBy_afar(col, dot(n, fr.u_sunTo), n.y, foliage, ao, max(dot(way, fr.u_sunTo), 0.0), open_);
}

fn lampsOn_1_afar(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return torchOn(rel, n, wrap) + gate + lavaLit(rel, n, wrap);
  }
  return torchOn(rel, n, wrap) + gate;
}

fn lampsOn_2_afar(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_afar(rel, n, wrap, gateLight_2(at, n));
}

fn impostorAt_colours_surfaces(layer: f32, radius: f32, p: vec3f, toward: vec3f, col: ptr<function, vec3f>, n: ptr<function, vec3f>, depth: ptr<function, f32>, foliage: ptr<function, f32>, ao: ptr<function, f32>) -> bool {
  let N: f32 = 12.0;
  let g: vec2f = (octOf_afar(toward) * 0.5 + 0.5) * (N - 1.0);
  let cell: vec2f = min(floor(g), vec2f(N - 2.0));
  let f: vec2f = g - cell;
  var colour: vec4f = vec4f(0.0);
  var way: vec3f = vec3f(0.0);
  var rest: vec2f = vec2f(0.0);
  // The three pictures round the eye's way, by how near each is: the nearest the most, the others only where the eye is between them (their weights cubed),
  // a gap between boughs in one not filled by the boughs of the other two.
  let lower: bool = f.x + f.y < 1.0;
  var w: vec3f = select(vec3f(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x), vec3f(1.0 - f.x - f.y, f.x, f.y), lower);
  w = w * w * w;
  w /= max(w.x + w.y + w.z, 1e-6);
  if (lower) {
    take_colours_surfaces(layer, radius, cell, w.x, p, toward, &colour, &way, &rest);
    take_colours_surfaces(layer, radius, cell + vec2f(f32(1), f32(0)), w.y, p, toward, &colour, &way, &rest);
    take_colours_surfaces(layer, radius, cell + vec2f(f32(0), f32(1)), w.z, p, toward, &colour, &way, &rest);
  } else {
    take_colours_surfaces(layer, radius, cell + vec2f(f32(1), f32(1)), w.x, p, toward, &colour, &way, &rest);
    take_colours_surfaces(layer, radius, cell + vec2f(f32(1), f32(0)), w.y, p, toward, &colour, &way, &rest);
    take_colours_surfaces(layer, radius, cell + vec2f(f32(0), f32(1)), w.z, p, toward, &colour, &way, &rest);
  }
  *col = vec3f(0.0);
  *n = vec3f(0.0, 1.0, 0.0);
  *depth = 0.0;
  *foliage = 0.0;
  *ao = 1.0;
  let bareness: f32 = rest.y / max(colour.w, 1e-4);
  cover__afar = mix(min(1.0, colour.w * 1.15), smoothstep(0.42, 0.62, colour.w), smoothstep(0.12, 0.3, bareness));
  if (cover__afar < 0.04) {
    return false;
  }
  *col = colour.xyz / colour.w;
  *n = normalize(way);
  *depth = rest.x / colour.w * 2.0 - 1.0;
  let kind: f32 = rest.y / colour.w;
  *foliage = select(0.0, 1.0, kind > 0.3);
  *ao = select(1.0, clamp((kind - 0.25) / 0.75, 0.0, 1.0), (*foliage) > 0.5);
  return true;
}

// One picture's share: its colour, its cover, the surface's way (in the tree's own frame), its depth and shade, each times its weight. Read where the eye's
// ray (along `toward`, through p on the middle plane) meets its surface by its own depth, not where it crosses the middle plane: its three pictures, some
// 16 degrees apart, then show a bough where the eye sees it, not a metre apart from one another, their blend crisp. Read on the middle plane, as they first
// were, a crown came out a soft lump and a spruce a cone (the owner saw them blocky, 2026-12-14).
fn take_colours_surfaces(layer: f32, radius: f32, cell: vec2f, w: f32, p: vec3f, toward: vec3f, colour: ptr<function, vec4f>, way: ptr<function, vec3f>, rest: ptr<function, vec2f>) {
  if (w <= 0.0) {
    return;
  }
  let N: f32 = 12.0;
  let d: vec3f = wayOf(-1.0 + 2.0 * cell / (N - 1.0));
  var right: vec3f;
  var up: vec3f;
  frameOf(d, &right, &up);
  var f: vec2f = vec2f(dot(p, right), dot(p, up)) / radius;
  let a0: vec2f = (cell + 0.5 + 0.5 * clamp(f, vec2f(-0.995), vec2f(0.995))) / N;
  let c0: f32 = lookHere_u_colours(vec3f(a0, layer)).w;
  if (c0 > 0.05) {
    let z: f32 = lookHere_u_surfaces(vec3f(a0, layer)).z / c0 * 2.0 - 1.0;
    let q: vec3f = p + toward * ((z * radius - dot(p, d)) / max(dot(toward, d), 0.3));
    f = vec2f(dot(q, right), dot(q, up)) / radius;
  }
  if (abs(f.x) > 0.995 || abs(f.y) > 0.995) {
    return;
  }
  let at: vec2f = (cell + 0.5 + 0.5 * f) / N;
  let c: vec4f = lookHere_u_colours(vec3f(at, layer));
  let s: vec4f = lookHere_u_surfaces(vec3f(at, layer));
  if (c.w < 0.004) {
    return;
  }
  let xy: vec2f = (s.xy / c.w) * 2.0 - 1.0;
  let n: vec3f = right * xy.x + up * xy.y + d * sqrt(max(0.0, 1.0 - dot(xy, xy)));
  *colour += w * c;
  *way += w * c.w * n;
  *rest += w * s.zw;
}
