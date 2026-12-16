// The land's pieces (terrainGlsl.ts TERRAIN_VS).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: land.wgsl.

struct Draw { u_see: mat4x4f }

@group(3) @binding(0) var<uniform> dr: Draw;

var<private> gl_Position: vec4f;

var<private> a_grid: vec2f;

// Its patch: its middle on the cube (the gate's land's frame) and its depth; a quad's step along and which quarter; across and how far faded in;
// from the eye to its middle on the planet's sphere (m) and its square of the atlas.
var<private> a_middle: vec4f;

var<private> a_along: vec4f;

var<private> a_across: vec4f;

var<private> a_from: vec4f;

var<private> v_at: vec3f;

// Its way from the planet's middle (the gate's land's frame): what its map and the gate's country are read by.
var<private> v_way: vec3f;

// From the eye's point to this one's, where the land's own relief is read (relief.ts; u_cell and u_in the eye's).
var<private> v_q: vec3f;

var<private> v_out: vec3f;

var<private> v_color: vec3f;

var<private> v_rel: vec3f;

// Its depth, less how far turned into its parent: the debug view's tint.
var<private> v_depth: f32;

// Its slopes' places (terrain.ts SLOPES): its slot, its parent's (-1: none), where it lies in its parent; its grid point and how far it has turned
// into its parent; its grid's way along (the gate's land's frame: its slopes' frame, terrain.ts slopeFrame).
var<private> v_slots: vec4i;

// Which of its volcanoes lie on its piece (fire.ts), a bit each.
var<private> v_fires: i32;

var<private> v_abk: vec3f;

var<private> v_along: vec3f;

// Its climate (pass 0): its warmth at the sea's level, °C, its rain, m a year; where it lies (relief.ts shapeFrom): a valley's floor, a ridge, a
// closed hollow's depth, m (to 64).
var<private> v_climate: vec2f;

var<private> v_shape: vec3f;

var<private> v_k: vec3f;

var<private> v_north: vec3f;

fn climateKept(k: vec2u) -> vec2f {
  return vec2f(f32(k.x & 1048575u) / 2048.0 + -200.0, f32(k.y & 1048575u) / 65536.0);
}

fn shapeKept(k: vec2u) -> vec3f {
  let lie: f32 = ((f32(k.y >> 20u) - 2048.0)) / 2047.0;
  return vec3f(max(lie, 0.0), max(-lie, 0.0), f32(k.x >> 20u) / 64.0);
}

fn atanOf(t_in: f32) -> f32 {
  var t = t_in;
  let big: bool = t > 1.0;
  if (big) {
    t = 1.0 / t;
  }
  let c: f32 = floor(t * 4.0 + 0.5) * 0.25;
  let u: f32 = ((t - c)) / ((1.0 + t * c));
  let u2: f32 = u * u;
  var a: f32 = u * ((1.0 - u2 * ((1.0 / 3.0 - u2 * ((0.2 - u2 * ((1.0 / 7.0 - u2 / 9.0))))))));
  a += select(select(select(select(0.7853981633974483, 0.6435011087932844, c < 0.875), 0.4636476090008061, c < 0.625), 0.24497866312686414, c < 0.375), 0.0, c < 0.125);
  return select(a, 1.5707963267948966 - a, big);
}

// atan(r, y), r not under 0.
fn angleOf(r: f32, y: f32) -> f32 {
  var t2_: f32;
  if (y > 0.0) {
    t2_ = atanOf(r / y);
  } else {
    var t1_: f32;
    if (y < 0.0) {
      t1_ = 3.141592653589793 - atanOf(r / -y);
    } else {
      t1_ = 1.5707963267948966;
    }
    t2_ = t1_;
  }
  return t2_;
}

fn one3(i: vec3i, n: i32) -> f32 {
  var h: u32 = ((((u32(i.x) * 374761393u)) ^ ((u32(i.y) * 668265263u))) ^ ((u32(i.z) * 2246822519u))) ^ ((u32(n) * 1274126177u));
  h = ((h ^ ((h >> 13u)))) * 1103515245u;
  return f32(h ^ ((h >> 16u))) / 4294967296.0;
}

// (p counted from a whole cell of its lattice, c: worked out so from a place near by, p stays small, exact however far the lattice goes.)
fn same3In(c: vec3i, p: vec3f, n: i32) -> f32 {
  // (One floor for the cell and the place in it: the card's fract() and floor() could disagree on a point all but on a cell's edge, and the noise
  // jumped a whole cell there: the map read 110 km aside, the owner's spikes, 2026-12-10.)
  let cell: vec3f = floor(p);
  let i: vec3i = c + vec3i(cell);
  var f: vec3f = p - cell;
  f = f * f * ((3.0 - 2.0 * f));
  var a: vec4f = vec4f(one3(i, n), one3(i + vec3i(1, 0, 0), n), one3(i + vec3i(0, 1, 0), n), one3(i + vec3i(1, 1, 0), n));
  let b: vec4f = vec4f(one3(i + vec3i(0, 0, 1), n), one3(i + vec3i(1, 0, 1), n), one3(i + vec3i(0, 1, 1), n), one3(i + vec3i(1, 1, 1), n));
  a = mix(a, b, f.z);
  return mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y);
}

fn same3(p: vec3f, n: i32) -> f32 {
  return same3In(vec3i(0), p, n);
}

// Its map read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight (globeMap.ts aside); q in the map's frame.
fn asideOf(q: vec3f) -> vec3f {
  let k: vec3f = q * world_.warpK_;
  let aside: vec3f = vec3f(same3(k, 72), same3(k + 7.0, 73), same3(k + 15.0, 74)) - 0.5;
  return normalize(q + 0.03 * aside);
}

fn poleOf() -> vec3f {
  return select(vec3f(fr.u_toMap[0][1], fr.u_toMap[1][1], fr.u_toMap[2][1]), transpose(fr.u_toMap) * world_.sunward_, world_.locked_ > 0.5);
}

fn northBy(lat: f32) -> f32 {
  return select(lat, -sqrt(max(0.0, 1.0 - lat * lat)) * smoothstep(-0.1, 0.05, lat), world_.locked_ > 0.5);
}

fn carried(v: vec3f, a: vec3f, b: vec3f) -> vec3f {
  return v - ((a + b)) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v);
}

// Its way, and how far that is from its middle's (terrain.ts wayOf).
fn offOf(ab: vec2f, d: ptr<function, vec3f>) -> vec3f {
  let m: vec3f = a_middle.xyz;
  let x: vec3f = ((ab.x - 16.0)) * a_along.xyz + ((ab.y - 16.0)) * a_across.xyz;
  let L: f32 = length(m);
  let Lq: f32 = length(m + x);
  let off: vec3f = x / Lq - m * ((2.0 * dot(m, x) + dot(x, x))) / ((((L + Lq)) * L * Lq));
  *d = m / L + off;
  return off;
}

fn heightOf(at: vec2i, k: f32) -> f32 {
  let v: vec2u = fetch_u_atlas(at, 0).xy;
  return mix(bitcast<f32>(v.x), bitcast<f32>(v.y), k);
}

fn main_() {
  // (terrainGlsl.ts quarterCode and slotCode.)
  let code: i32 = i32(a_along.w);
  let quarter: i32 = code & 3;
  var ab: vec2f = a_grid + vec2f(f32(quarter & 1), f32(quarter >> 1u)) * 16.0;
  let slots: i32 = i32(a_from.w);
  let slot: i32 = slots % 1024;
  v_slots = vec4i(slot, slots / 1024 - 1, ((code >> 2u)) & 1, ((code >> 3u)) & 1);
  v_along = a_along.xyz;
  let at: vec2i = vec2i(slot % 32, slot / 32) * 35 + 1 + vec2i(ab);
  var d: vec3f;
  var off: vec3f = offOf(ab, &d);
  // (How far it has turned into its parent, by its distance at the eye's ground; a patch new fades in from its parent's.)
  let depth: i32 = i32(a_middle.w) & 63;
  v_fires = i32(a_middle.w) >> 6u;
  var k: f32 = 0.0;
  if (depth > 0) {
    let r: f32 = fr.u_range[depth].x;
    let from_: f32 = fr.u_start[depth].x * r;
    k = clamp(((length(a_from.xyz + world_.R_ * off + fr.u_terrain.x * d) - from_)) / ((r - from_)), 0.0, 1.0);
  }
  k = max(k, 1.0 - a_across.w);
  v_depth = f32(depth) - k;
  var h: f32 = heightOf(at, k);
  let near: vec4f = vec4f(heightOf(at + vec2i(1, 0), k), heightOf(at - vec2i(1, 0), k), heightOf(at + vec2i(0, 1), k), heightOf(at - vec2i(0, 1), k));
  // (Its quarter's outermost points a hair past its edges, on the land beside it: terrain.ts overlapAt; its grid's step as at its face's middle. So near that
  // its way there is a straight step.)
  var past: vec2f = step(vec2f(15.5), a_grid) - step(a_grid, vec2f(0.5));
  let bend: vec2f = abs(vec2f(near.x + near.y, near.z + near.w) - 2.0 * h);
  past *= min(0.03125, world_.bentBy_ * exp2(-f32(depth)) / max(bend.x + bend.y, 1e-6));
  h += abs(past.x) * ((select(near.y, near.x, past.x > 0.0) - h)) + abs(past.y) * ((select(near.w, near.z, past.y > 0.0) - h));
  ab += past;
  var by: vec3f = ((past.x * a_along.xyz + past.y * a_across.xyz)) / length(a_middle.xyz);
  by -= d * dot(d, by);
  off += by;
  d += by;
  v_abk = vec3f(ab, k);
  let kept_: vec4u = fetch_u_atlas(at, 0);
  v_climate = climateKept(kept_.zw);
  v_shape = shapeKept(kept_.zw);
  v_k = look_u_climate(asideOf(fr.u_toMap * d), 0.0).xyz;
  let pole_: vec3f = poleOf();
  let lat_: f32 = dot(pole_, d);
  let north_: vec3f = transpose(fr.u_origin) * carried(pole_ - d * lat_, d, fr.u_origin[1]);
  v_north = vec3f(north_.xz / max(length(north_.xz), 1e-6), northBy(lat_));
  v_q = a_from.xyz + world_.R_ * off + fr.u_lift;
  // (Where it is on the chart: near the eye from the eye, in small numbers, as exact as the land under it; far off, as the chart has its way.)
  let o_: vec3f = transpose(fr.u_origin) * d;
  let r_: f32 = length(o_.xz);
  var t1_: vec2f;
  if (r_ < 1e-9) {
    t1_ = vec2f(0.0);
  } else {
    t1_ = o_.xz / r_ * angleOf(r_, o_.y) * world_.R_;
  }
  let chart_: vec2f = t1_;
  let p: vec2f = mix(fr.u_eyeAt.xz + (v_q * fr.u_eyeFrame).xz, chart_, smoothstep(2000.0, 4000.0, length(v_q)));
  // (Where it is drawn, its sea's surface: how far under it a coarse piece's points lie (DIPS) is for where its shores run alone, v_at's height. Drawn down
  // there, the deep sea had more air before it than its coasts, from space: paler, 2026-12-12.)
  // (A hollow lower than the sea, further under it than that, as it lies.)
  let dips: f32 = 0.01 * max(0.0, 2.0 * world_.R_ * length(a_along.xyz) / length(a_middle.xyz) - 20.0);
  let rel: vec3f = a_from.xyz + world_.R_ * off + select(max(h, fr.u_terrain.y), h, h < fr.u_terrain.y - dips - 0.01) * d;
  // (No slope of its own: each pixel has its patch's, at twice its grid's resolution, glLandOnce.ts SLOPES_NORMAL_GLSL.)
  v_out = vec3f(0.0, 1.0, 0.0);
  v_at = vec3f(p.x, h, p.y);
  v_way = d;
  v_color = vec3f(0.0);
  v_rel = rel * fr.u_eyeFrame;
  gl_Position = dr.u_see * vec4f(v_rel, 1.0);
}

struct In {
  @builtin(vertex_index) vertex: u32,
  @location(0) a_grid: vec2f,
  @location(1) a_middle: vec4f,
  @location(2) a_along: vec4f,
  @location(3) a_across: vec4f,
  @location(4) a_from: vec4f,
}

struct Out {
  @invariant @builtin(position) at: vec4f,
  @location(2) v_at: vec3f,
  @location(14) v_way: vec3f,
  @location(10) v_q: vec3f,
  @location(9) v_out: vec3f,
  @location(4) v_color: vec3f,
  @location(11) v_rel: vec3f,
  @location(5) v_depth: f32,
  @location(13) @interpolate(flat) v_slots: vec4i,
  @location(6) @interpolate(flat) v_fires: i32,
  @location(0) v_abk: vec3f,
  @location(1) @interpolate(flat) v_along: vec3f,
  @location(3) v_climate: vec2f,
  @location(12) v_shape: vec3f,
  @location(7) v_k: vec3f,
  @location(8) v_north: vec3f,
}

@vertex
fn vs(in: In) -> Out {
  a_grid = in.a_grid;
  a_middle = in.a_middle;
  a_along = in.a_along;
  a_across = in.a_across;
  a_from = in.a_from;
  main_();
  // (The picture's first row is its lowest, as in WebGL: turned over when it is shown. Its depth from 0, not from -1.)
  return Out(vec4f(gl_Position.x, -gl_Position.y, 0.5 * (gl_Position.z + gl_Position.w), gl_Position.w), v_at, v_way, v_q, v_out, v_color, v_rel, v_depth, v_slots, v_fires, v_abk, v_along, v_climate, v_shape, v_k, v_north);
}
