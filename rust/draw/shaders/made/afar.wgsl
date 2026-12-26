// Made from the game's shaders by tools/today/modules.mjs.
//! uses: afar, bound, made/airNear, made/blocks, made/crowns, made/flora, falls/lamps

var<private> v_look_afar: vec4f;

// Its leaves' tint, how high over it its neighbours' shade begins (canopy.ts SHADE).
var<private> v_own: vec4f;

var<private> v_air_afar: vec4f;

var<private> v_shine_afar: vec4f;

var<private> cover__afar: f32 = 1.0;

// How wide a spray of its leaves is, m, and how far they are told apart: not where one is less than a pixel.
var<private> spray_afar: f32;
var<private> sprigs_afar: f32 = 0.0;

// How many of its leaves it bears, those that are flowers among them: its pictures were made with as many (desk/src/pool.rs `want`).
var<private> leaved_afar: f32 = 1.0;

// What its pictures say is covered there, as it is.
var<private> whole_afar: f32 = 1.0;

// How far the next pixel across, and the next down, are on its square, in its tree's frame.
var<private> along_afar: vec3f;
var<private> down_afar: vec3f;

fn yearColour(at: i32, is: i32, k: f32) -> vec3f {
  return select(fa.u_kindYears[at * 2].xyz * (0.86 + 0.2 * fract(k * 61.7)), fa.u_kindYears[at * 2 + 1].xyz * (0.82 + 0.36 * fract(k * 97.3)), is == 2);
}

fn octOf_afar(d_in: vec3f) -> vec2f {
  var d = d_in;
  d.y = max(d.y, 0.0);
  d /= abs(d.x) + abs(d.y) + abs(d.z);
  return vec2f(d.x + d.z, d.x - d.z);
}

fn impostorAt_colours_surfaces(layer: f32, radius: f32, p: vec3f, toward: vec3f, col: ptr<function, vec3f>, n: ptr<function, vec3f>, depth: ptr<function, f32>, foliage: ptr<function, f32>, ao: ptr<function, f32>) -> bool {
  let N: f32 = 12.0;
  along_afar = dpdx(p);
  down_afar = dpdy(p);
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
  // (Near, each spray of its leaves read off one of the three, by how near each is: blended, they were a soft lump where they tell a bough a little apart.)
  if (sprigs_afar > 0.0) {
    let pick: f32 = fract(sin(dot(floor(p / spray_afar), vec3f(12.9898, 78.233, 37.719)) + layer * 7.13) * 43758.5453);
    w = mix(w, select(select(vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), pick < w.x + w.y), vec3f(1.0, 0.0, 0.0), pick < w.x), sprigs_afar);
  }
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
  cover__afar = mix(min(1.0, colour.w * 1.15), smoothstep(0.42, 0.62, colour.w), smoothstep(0.12, 0.3, bareness) * smoothstep(0.5, 1.0, leaved_afar));
  whole_afar = colour.w;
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
  // (By its square's own steps, not by where each pixel is read: from one bough to the next that jumps, and the card would take a coarser picture there.)
  let x: vec2f = 0.5 * vec2f(dot(along_afar, right), dot(along_afar, up)) / (radius * N);
  let y: vec2f = 0.5 * vec2f(dot(down_afar, right), dot(down_afar, up)) / (radius * N);
  let a0: vec2f = (cell + 0.5 + 0.5 * clamp(f, vec2f(-0.995), vec2f(0.995))) / N;
  let c0: f32 = lookFine_u_colours(vec3f(a0, layer), x, y).w;
  if (c0 > 0.05) {
    let z: f32 = lookFine_u_surfaces(vec3f(a0, layer), x, y).z / c0 * 2.0 - 1.0;
    let q: vec3f = p + toward * ((z * radius - dot(p, d)) / max(dot(toward, d), 0.3));
    f = vec2f(dot(q, right), dot(q, up)) / radius;
  }
  if (abs(f.x) > 0.995 || abs(f.y) > 0.995) {
    return;
  }
  let at: vec2f = (cell + 0.5 + 0.5 * f) / N;
  let c: vec4f = lookFine_u_colours(vec3f(at, layer), x, y);
  let s: vec4f = lookFine_u_surfaces(vec3f(at, layer), x, y);
  if (c.w < 0.004) {
    return;
  }
  let xy: vec2f = (s.xy / c.w) * 2.0 - 1.0;
  let n: vec3f = right * xy.x + up * xy.y + d * sqrt(max(0.0, 1.0 - dot(xy, xy)));
  *colour += w * c;
  *way += w * c.w * n;
  *rest += w * s.zw;
}
