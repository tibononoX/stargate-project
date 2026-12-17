// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, lattice, made/blocks, made/globe, made/pieces, made/turf, world

// Its way from the planet's middle (the gate's land's frame): what its map and the gate's country are read by.
var<private> v_way: vec3f;

// From the eye's point to this one's, where the land's own relief is read (relief.ts; u_cell and u_in the eye's).
var<private> v_q: vec3f;

var<private> v_out: vec3f;

var<private> v_color: vec3f;

var<private> v_rel: vec3f;

// Its depth, less how far turned into its parent: the debug view's tint.
var<private> v_depth: f32;

var<private> v_abk: vec3f;

var<private> v_along: vec3f;

// Its climate (pass 0): its warmth at the sea's level, °C, its rain, m a year; where it lies (relief.ts shapeFrom): a valley's floor, a ridge, a
// closed hollow's depth, m (to 64).
var<private> v_climate: vec2f;

var<private> v_shape: vec3f;

var<private> v_north: vec3f;

// How mountainous, how cut into hills and valleys, how high over its sea its map has it.
var<private> v_lie: vec3f;

// Turned as little as takes the way a to the way b.
fn carried(v: vec3f, a: vec3f, b: vec3f) -> vec3f {
  return v - (a + b) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v);
}

// Its water where its slopes were read last (terrain.ts WATER_KEPT_GLSL): how deep it is, m (under 0: how high the ground stands over it), what a river covers of it, its salt, its gravel.
var<private> pieceWater_: vec4f = vec4f(-60.0, 0.0, 0.0, 0.0);

// A dry world's craters where its slopes were read last (terrain.ts CRATERS_KEPT_GLSL): how high they lie, m, how fresh they are; 0 elsewhere.
var<private> pieceCraters_: vec2f = vec2f(0.0);

// Whether a river is near enough there for each pixel to draw it (riverPixels.ts).
var<private> riversBy_: bool = false;

fn slopesAt(slot: i32, t: vec2f) -> vec4f {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  let f: vec2f = clamp(t, vec2f(0.0), vec2f(64.0));
  let i: vec2i = min(vec2i(f), vec2i(63));
  let w: vec2f = f - vec2f(i);
  let a_: vec4u = fetch_u_slopes(base + i, 0);
  let b_: vec4u = fetch_u_slopes(base + i + vec2i(1, 0), 0);
  let c_: vec4u = fetch_u_slopes(base + i + vec2i(0, 1), 0);
  let e_: vec4u = fetch_u_slopes(base + i + vec2i(1, 1), 0);
  if (waterKept()) {
    var by_: vec4u = vec4u(a_.z, b_.z, c_.z, e_.z);
    if (any((by_ & vec4u(262144u)) != vec4u(0u))) {
      riversBy_ = true;
    }
    by_ &= vec4u(~507904u);
    pieceWater_ = mix(mix(waterFrom(by_.x), waterFrom(by_.y), w.x), mix(waterFrom(by_.z), waterFrom(by_.w), w.x), w.y);
  } else if (cratersKept()) {
    pieceCraters_ = mix(mix(cratersFrom(a_.z), cratersFrom(b_.z), w.x), mix(cratersFrom(c_.z), cratersFrom(e_.z), w.x), w.y);
  }
  let a: vec2u = a_.xy;
  let b: vec2u = b_.xy;
  let c: vec2u = c_.xy;
  let e: vec2u = e_.xy;
  return slopesFrom(mix(mix(slopesRaw(a), slopesRaw(b), w.x), mix(slopesRaw(c), slopesRaw(e), w.x), w.y));
}

// A point's two rivers, the first at its place, the second beside it (riverPixels.ts secondAt), and its water's number, which has the rest of which they are.
fn riversAt(slot: i32, p: vec2i) -> vec3u {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  let one: vec2u = fetch_u_slopes(base + 2 * p, 0).wz;
  return vec3u(one.x, fetch_u_slopes(base + select(vec2i(2 * (p.y % 32) + 1, select(3, 1, p.y < 32)), 2 * p + vec2i(1, 0), p.x < 32), 0).w, one.y);
}

fn octOf(n_in: vec3f) -> u32 {
  var n = n_in;
  n /= abs(n.x) + abs(n.y) + abs(n.z);
  let e: vec2f = select((1.0 - abs(n.yx)) * vec2f(select(-1.0, 1.0, n.x >= 0.0), select(-1.0, 1.0, n.y >= 0.0)), n.xy, n.z >= 0.0);
  return pack2x16snorm(e);
}

var<private> top_: vec2i;

fn wAt(p: vec2i) -> f32 {
  if (any((p < vec2i(0))) || any((p > top_))) {
    return 0.0;
  }
  return bitcast<f32>(fetch_u_w(p, 0).x);
}

// (A line of four: whether its middle step, inside the square, is a jump.)
fn jump(a: f32, b: f32, c: f32, d: f32) -> bool {
  if (b <= 0.0 || c <= 0.0) {
    return true;
  }
  let side: f32 = max(select(0.0, abs(b - a), a > 0.0), select(0.0, abs(d - c), d > 0.0));
  return abs(c - b) > 4.0 * side + 1e-4 * max(b, c);
}

// (Its footprint and its slopes' normal, G's.)
var<private> g_L: f32;

var<private> g_n: vec3f;

// (How its map has it: how mountainous, how cut, how high over its sea.)
var<private> g_lie: vec3f;

fn octTo(u: u32) -> vec3f {
  let e: vec2f = unpack2x16snorm(u);
  var n: vec3f = vec3f(e, 1.0 - abs(e.x) - abs(e.y));
  if (n.z < 0.0) {
    let t1_: vec2f = (1.0 - abs(e.yx)) * vec2f(select(-1.0, 1.0, e.x >= 0.0), select(-1.0, 1.0, e.y >= 0.0));
    n.x = t1_.x;
    n.y = t1_.y;
  }
  return normalize(n);
}

// Each cover's share of the spot, one float each (the card keeps them as it keeps any other, not as an array): cw0_ ice to cw9_ desert, COVERS' order.
var<private> cw0_: f32;

var<private> cw1_: f32;

var<private> cw2_: f32;

var<private> cw3_: f32;

var<private> cw4_: f32;

var<private> cw5_: f32;

var<private> cw6_: f32;

var<private> cw7_: f32;

var<private> cw8_: f32;

var<private> cw9_: f32;

var<private> cw10_: f32;

var<private> cw11_: f32;

var<private> cw12_: f32;

var<private> cw13_: f32;

var<private> cw14_: f32;

var<private> cw15_: f32;

var<private> cw16_: f32;

var<private> cw17_: f32;

var<private> cw18_: f32;

var<private> cw19_: f32;

var<private> cw20_: f32;

var<private> cw21_: f32;

var<private> cw22_: f32;

var<private> cw23_: f32;

var<private> cw24_: f32;

var<private> cw25_: f32;

var<private> cw26_: f32;

var<private> cw27_: f32;

var<private> cw28_: f32;

var<private> cw29_: f32;

var<private> cw30_: f32;

var<private> cw31_: f32;

// Its rolling uplands and lowlands over some tens of km, m (globe.ts midAt); over: how high over the sea the map has it there; px: a pixel there, m.
fn midAt(d: vec3f, px: f32, over: f32) -> f32 {
  var sum: f32 = 0.0;
  var k: f32 = world_.midK_;
  var a: f32 = 700.0;
  // (Its loops to so many + u_zero: kept loops, their bodies compiled once, lib/glProgram.ts ZERO_GLSL; copied out, the land's shader took a minute.)
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let gone: f32 = lost(px, world_.R_ / k);
    if (gone >= 1.0) {
      break;
    }
    sum += a * (same3(d * k + world_.midAt_, 60 + i) - 0.5) * (1.0 - gone);
    k *= 2.1;
    a *= 0.5;
  }
  return sum;
}

fn shadowAt_sunMap2(q: vec3f, texel: f32, bias: f32) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_sunMap2(vec3f(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) * texel, q.z - bias));
  }
  return sum;
}

fn shadowAt_sunMap(q: vec3f, texel: f32, bias: f32) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_sunMap(vec3f(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) * texel, q.z - bias));
  }
  return sum;
}

fn shadowAt_sunMap3(q: vec3f, texel: f32, bias: f32) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_sunMap3(vec3f(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) * texel, q.z - bias));
  }
  return sum;
}

fn one(i: vec2i, n: i32) -> f32 {
  return f32(mix_(i.x, i.y, n)) / 4294967296.0;
}

const RING1: array<vec2i, 8> = array<vec2i, 8>(vec2i(-1, -1), vec2i(0, -1), vec2i(1, -1), vec2i(-1, 0), vec2i(1, 0), vec2i(-1, 1), vec2i(0, 1), vec2i(1, 1));

const RING2: array<vec2i, 16> = array<vec2i, 16>(vec2i(-2, -2), vec2i(-1, -2), vec2i(0, -2), vec2i(1, -2), vec2i(2, -2), vec2i(-2, -1), vec2i(2, -1), vec2i(-2, 0), vec2i(2, 0), vec2i(-2, 1), vec2i(2, 1), vec2i(-2, 2), vec2i(-1, 2), vec2i(0, 2), vec2i(1, 2), vec2i(2, 2));

var<private> p_: vec2i;

var<private> z_: f32;

var<private> dz_: vec2f;

var<private> best_: f32;

var<private> at_: vec2i;

fn tryAt(o: vec2i) {
  let q: vec2i = clamp(p_ + o, vec2i(0), top_);
  let d: f32 = fetch_u_onceDepth(q, 0).x;
  let e: f32 = select(1e9, abs(d - (z_ + f32(o.x) * dz_.x + f32(o.y) * dz_.y)), d < 1.0);
  if (e < best_) {
    best_ = e;
    at_ = q;
  }
}
