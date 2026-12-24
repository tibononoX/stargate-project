// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, kit, lattice, made/blocks, made/crowns, made/globe, made/groundPaint, made/pieces, made/rivers, made/turf, meres, sums, world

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

// A place's water between points some of which are a glacier's ice: `raw`, all of them mixed, the ice's own "how far across" left out of their salt; `told`, what
// its ice tells (how bare, how far across) by how much of it there is, and that. Mixed with the wet ground beside it, whose water is told a few metres under it
// where the ice's is 60 and more, the ice was bare no farther than a step from its own point: white teeth all along it. So it stays told by its own points, less
// and less bare over the last quarter of the way to where it has none.
fn besideIce_(raw: vec4f, told: vec3f) -> vec4f {
  let bare: f32 = smoothstep(0.0, 0.25, told.z) * (-60.0 - told.x / max(told.z, 1e-6));
  if (bare < 0.08 || raw.x >= -0.5) {
    return raw;
  }
  return vec4f(-60.0 - bare, 0.0, told.y / told.z, raw.w);
}
fn ofIce_(a: vec4f, by: f32) -> vec3f { return select(vec3f(0.0), by * vec3f(a.x, a.z, 1.0), a.x < -60.02); }
fn noSalt_(a: vec4f) -> vec4f { return vec4f(a.xy, select(a.z, 0.0, a.x < -60.02), a.w); }
// Of two places' waters, `k` of the second: a piece's and its parent's.
fn waterBetween_(a: vec4f, b: vec4f, k: f32) -> vec4f {
  return besideIce_(mix(noSalt_(a), noSalt_(b), k), ofIce_(a, 1.0 - k) + ofIce_(b, k));
}
// Of a cell's four points, `w` the way across it.
fn waterIn_(by_: vec4u, w: vec2f) -> vec4f {
  let a: vec4f = waterFrom(by_.x);
  let b: vec4f = waterFrom(by_.y);
  let c: vec4f = waterFrom(by_.z);
  let d: vec4f = waterFrom(by_.w);
  if (!any((by_ >> vec4u(19u)) <= vec4u(ICE_PACKED_))) {
    return mix(mix(a, b, w.x), mix(c, d, w.x), w.y);
  }
  let raw: vec4f = mix(mix(noSalt_(a), noSalt_(b), w.x), mix(noSalt_(c), noSalt_(d), w.x), w.y);
  let v: vec2f = 1.0 - w;
  return besideIce_(raw, ofIce_(a, v.x * v.y) + ofIce_(b, w.x * v.y) + ofIce_(c, v.x * w.y) + ofIce_(d, w.x * w.y));
}
// How much deeper its water is from one pixel to the next, m: how soft its edge is drawn. None where a glacier's ice ends, told 60 m under it: its flank was wet there.
fn waterStep_() -> f32 {
  // (Kept by a name first: the slope of two bare numbers' choice is a double's to the card's compiler, which it has none of.)
  let iced: f32 = select(0.0, 1.0, pieceWater_.x < -60.02);
  return select(fwidth(pieceWater_.x), 0.0, fwidth(iced) > 0.0);
}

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
    by_ &= vec4u(~RIVER_BITS_);
    pieceWater_ = waterIn_(by_, w);
  } else if (cratersKept()) {
    pieceCraters_ = mix(mix(cratersFrom(a_.z), cratersFrom(b_.z), w.x), mix(cratersFrom(c_.z), cratersFrom(e_.z), w.x), w.y);
  }
  let a: vec2u = a_.xy;
  let b: vec2u = b_.xy;
  let c: vec2u = c_.xy;
  let e: vec2u = e_.xy;
  return slopesFrom(mix(mix(slopesRaw(a), slopesRaw(b), w.x), mix(slopesRaw(c), slopesRaw(e), w.x), w.y));
}

// How deep the water is over a place of a piece (its points twice as fine as its mesh's), m, none under 0.
fn deepOn(slot: i32, t: vec2f) -> f32 {
  let kept: vec4f = pieceWater_;
  _ = slopesAt(slot, t);
  let deep: f32 = clamp(pieceWater_.x, 0.0, DEEPEST_);
  pieceWater_ = kept;
  return deep;
}

// The same on a piece as it is drawn, as far as it has turned into its parent its parent's (slots, abk: v_slots, v_abk).
fn bedUnder(slot: i32, slots: vec4i, abk: vec3f) -> f32 {
  let own: f32 = deepOn(slot, 2.0 * abk.xy);
  if (slots.y < 0 || abk.z <= 0.0) {
    return own;
  }
  return mix(own, deepOn(slots.y, vec2f(slots.zw) * 32.0 + abk.xy), abk.z);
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

// How dense its rings are rho of its radii from its middle, and how bright the ringlet there is.
fn ringsAt(rho: f32) -> vec2f {
  if (rho < fr.u_rings.x || rho > fr.u_rings.y) {
    return vec2f(0.0, 1.0);
  }
  let x: f32 = (rho - fr.u_rings.x) / max(fr.u_rings.y - fr.u_rings.x, 1e-6);
  var o_: vec2f = vec2f(0.0, 1.0);
  for (var i: i32 = 0; i < 10; i++) {
    if (f32(i) >= fr.u_rings.z) {
      break;
    }
    let l: vec4f = fr.u_ringlets[i];
    let inside: f32 = smoothstep(l.x - 0.003, l.x + 0.003, x) * (1.0 - smoothstep(l.y - 0.003, l.y + 0.003, x));
    if (inside * l.z > o_.x) {
      o_ = vec2f(inside * l.z, l.w);
    }
  }
  return o_;
}

fn midHere(x: vec3f, px: f32) -> f32 {
  var sum: f32 = 0.0;
  var k: f32 = world_.midK_;
  var a: f32 = 700.0;
  // (Its loops to so many + u_zero: kept loops, their bodies compiled once, lib/glProgram.ts ZERO_GLSL; copied out, the land's shader took a minute.)
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let gone: f32 = lost(px, world_.R_ / k);
    if (gone >= 1.0) {
      break;
    }
    sum += a * (same3In(fr.u_wideCell[i], fr.u_wideIn[i] + x * (k / world_.R_), 60 + i) - 0.5) * (1.0 - gone);
    k *= 2.1;
    a *= 0.5;
  }
  return sum;
}

// None: its sea's level alone where no finer tile is, and on a world without water: its land never drawn under that.
fn noWater() -> Water_ {
  var w: Water_;
  w.whose = vec4f(0.0);
  w.a = vec4f(0.0);
  w.calm = 1.0;
  for (var k: i32 = 0; k < 4; k++) {
    w.r[k] = vec4f(0.0);
    w.threads[k] = 0.0;
    w.mate[k] = 0.0;
  }
  return w;
}

// Its water there (lod.ts waterWhole, the same; globeMap.ts WET and NEAR): its surface, its salt and its gravel between the four cells round it; its rivers (none asked for: whether
// there are any) smoothed over nine (a quadratic B-spline: a straight line kept, no kink at a cell's edge), each by its number (nearWater.ts KNOWN).
fn waterThere(rivers: bool) -> Water_ {
  var w: Water_ = noWater();
  met_ = false;
  meresCleared(rivers);
  if (read_ < 0 || isDry() > 0.5) {
    return w;
  }
  let z: i32 = read_ + 128;
  w.a = mix(mix(fetch_u_tiles(vec3i(readAt_, z), 0), fetch_u_tiles(vec3i(readAt_ + vec2i(1, 0), z), 0), readIn_.x), mix(fetch_u_tiles(vec3i(readAt_ + vec2i(0, 1), z), 0), fetch_u_tiles(vec3i(readAt_ + vec2i(1, 1), z), 0), readIn_.x), readIn_.y);
  let mid: vec2i = clamp(readAt_ + vec2i(step(vec2f(0.5), readIn_)), vec2i(1), vec2i(64));
  let t: vec2f = vec2f(readAt_ - mid) + readIn_;
  let wx: vec3f = vec3f(0.5 * (0.5 - t.x) * (0.5 - t.x), 0.75 - t.x * t.x, 0.5 * (0.5 + t.x) * (0.5 + t.x));
  let wy: vec3f = vec3f(0.5 * (0.5 - t.y) * (0.5 - t.y), 0.75 - t.y * t.y, 0.5 * (0.5 + t.y) * (0.5 + t.y));
  // (Those near, each once, up to eight, four to a vector: no array written by a number worked out as it runs, which Windows' compiler takes minutes over, 2026-12-16. Each's number; by its
  // mouth, the one it runs into there, under 0 by its right; its sums over the cells that know of it: how many, its off, its width, its bed, how much of a river, its threads.)
  var calm: f32 = 0.0;
  var stem0: vec4i = vec4i(0);
  var stem1: vec4i = vec4i(0);
  var into0: vec4f = vec4f(0.0);
  var into1: vec4f = vec4f(0.0);
  var known0: vec4f = vec4f(0.0);
  var known1: vec4f = vec4f(0.0);
  var off0: vec4f = vec4f(0.0);
  var off1: vec4f = vec4f(0.0);
  var wide0: vec4f = vec4f(0.0);
  var wide1: vec4f = vec4f(0.0);
  var bed0: vec4f = vec4f(0.0);
  var bed1: vec4f = vec4f(0.0);
  var full0: vec4f = vec4f(0.0);
  var full1: vec4f = vec4f(0.0);
  var thread0: vec4f = vec4f(0.0);
  var thread1: vec4f = vec4f(0.0);
  for (var k: i32 = 0; k < 27 + fr.u_zero; k++) {
    var b: i32 = k % 3;
    let o: vec2i = vec2i((k / 3) % 3, k / 9);
    let v: vec4f = fetch_u_tiles(vec3i(mid + o - 1, z + (b + 1) * 128), 0);
    let by: f32 = wx[o.x] * wy[o.y];
    if (b == 0) {
      calm += by * (v.z - 64.0 * floor(v.z / 64.0)) / 63.0;
    }
    meresRead(rivers, b, o, by, v.z);
    let told: i32 = i32(v.w);
    let stem: i32 = told & 2047;
    if (stem == 0) {
      continue;
    }
    met_ = true;
    if (!rivers) {
      continue;
    }
    var m0: vec4f = vec4f((stem0 == vec4i(stem)));
    var m1: vec4f = vec4f((stem1 == vec4i(stem)));
    if (dot(m0 + m1, vec4f(1.0)) < 0.5) {
      if (stem0.x == 0) {
        stem0.x = stem;
        m0.x = 1.0;
      } else if (stem0.y == 0) {
        stem0.y = stem;
        m0.y = 1.0;
      } else if (stem0.z == 0) {
        stem0.z = stem;
        m0.z = 1.0;
      } else if (stem0.w == 0) {
        stem0.w = stem;
        m0.w = 1.0;
      } else if (stem1.x == 0) {
        stem1.x = stem;
        m1.x = 1.0;
      } else if (stem1.y == 0) {
        stem1.y = stem;
        m1.y = 1.0;
      } else if (stem1.z == 0) {
        stem1.z = stem;
        m1.z = 1.0;
      } else if (stem1.w == 0) {
        stem1.w = stem;
        m1.w = 1.0;
      }
    }
    let into: f32 = f32((told >> 11u) & 1023) * select(1.0, -1.0, ((told >> 21u) & 1) == 0);
    if (into != 0.0) {
      into0 = mix(into0, vec4f(into), m0);
      into1 = mix(into1, vec4f(into), m1);
    }
    let wide: f32 = floor(v.y / 128.0);
    m0 *= by;
    m1 *= by;
    known0 += m0;
    known1 += m1;
    off0 += m0 * v.x;
    off1 += m1 * v.x;
    wide0 += m0 * 0.1 * wide;
    wide1 += m1 * 0.1 * wide;
    bed0 += m0 * (floor(v.z / 64.0) / 8.0 + -12000.0);
    bed1 += m1 * (floor(v.z / 64.0) / 8.0 + -12000.0);
    full0 += m0 * ((v.y - 128.0 * wide) / 127.0);
    full1 += m1 * ((v.y - 128.0 * wide) / 127.0);
    thread0 += m0 * f32((told >> 22u) - 1);
    thread1 += m1 * f32((told >> 22u) - 1);
  }
  w.calm = calm;
  if (stem0.x == 0) {
    return w;
  }
  known0 = max(known0, vec4f(1e-9));
  off0 /= known0;
  wide0 /= known0;
  bed0 /= known0;
  full0 /= known0;
  thread0 /= known0;
  let there0: vec4f = min(vec4f(1.0), known0 / 0.5);
  full0 *= there0 * there0 * (3.0 - 2.0 * there0);
  var ends0: vec4f = vec4f(1.0);
  let short0: vec4f = vec4f(stem0 & vec4i(1023));
  known1 = max(known1, vec4f(1e-9));
  off1 /= known1;
  wide1 /= known1;
  bed1 /= known1;
  full1 /= known1;
  thread1 /= known1;
  let there1: vec4f = min(vec4f(1.0), known1 / 0.5);
  full1 *= there1 * there1 * (3.0 - 2.0 * there1);
  var ends1: vec4f = vec4f(1.0);
  let short1: vec4f = vec4f(stem1 & vec4i(1023));
  // (Each that runs into another here: past it, its valley no more; its water: keepOf.)
  if (into0.x != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into0.x)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into0.x)))) * vec4f((stem1 > vec4i(0)));
    ends0.x = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, 450.0, -sign(into0.x) * (dot(a, off0) + dot(b, off1)));
  }
  if (into0.y != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into0.y)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into0.y)))) * vec4f((stem1 > vec4i(0)));
    ends0.y = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, 450.0, -sign(into0.y) * (dot(a, off0) + dot(b, off1)));
  }
  if (into0.z != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into0.z)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into0.z)))) * vec4f((stem1 > vec4i(0)));
    ends0.z = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, 450.0, -sign(into0.z) * (dot(a, off0) + dot(b, off1)));
  }
  if (into0.w != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into0.w)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into0.w)))) * vec4f((stem1 > vec4i(0)));
    ends0.w = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, 450.0, -sign(into0.w) * (dot(a, off0) + dot(b, off1)));
  }
  if (into1.x != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into1.x)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into1.x)))) * vec4f((stem1 > vec4i(0)));
    ends1.x = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, 450.0, -sign(into1.x) * (dot(a, off0) + dot(b, off1)));
  }
  if (into1.y != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into1.y)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into1.y)))) * vec4f((stem1 > vec4i(0)));
    ends1.y = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, 450.0, -sign(into1.y) * (dot(a, off0) + dot(b, off1)));
  }
  if (into1.z != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into1.z)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into1.z)))) * vec4f((stem1 > vec4i(0)));
    ends1.z = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, 450.0, -sign(into1.z) * (dot(a, off0) + dot(b, off1)));
  }
  if (into1.w != 0.0) {
    var a: vec4f = vec4f((short0 == vec4f(abs(into1.w)))) * vec4f((stem0 > vec4i(0)));
    var b: vec4f = vec4f((short1 == vec4f(abs(into1.w)))) * vec4f((stem1 > vec4i(0)));
    ends1.w = 1.0 - (dot(a, full0) + dot(b, full1)) * smoothstep(0.0, 450.0, -sign(into1.w) * (dot(a, off0) + dot(b, off1)));
  }
  full0 *= ends0;
  full1 *= ends1;
  // (The nearest alone, in their order; its width as much of it as it is yet. Never blended with 1e9 by mix: its 32 bits left their distances in steps of 64 m, and two as near came out as one.)
  let has0: vec4f = vec4f((stem0 > vec4i(0)));
  var far0: vec4f = has0 * (abs(off0) - wide0 + (1.0 - full0) * 3000.0) + (1.0 - has0) * 1e9;
  let has1: vec4f = vec4f((stem1 > vec4i(0)));
  var far1: vec4f = has1 * (abs(off1) - wide1 + (1.0 - full1) * 3000.0) + (1.0 - has1) * 1e9;
  var whose: vec4f = vec4f(-1.0);
  var runs: vec4f = vec4f(0.0);
  {
    let least: f32 = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      var a: vec4f = vec4f((far0 == vec4f(least)));
      var b: vec4f = vec4f((far1 == vec4f(least)));
      let one: f32 = dot(a + b, vec4f(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4f((a > vec4f(0.0)));
      far1 += 1e9 * vec4f((b > vec4f(0.0)));
      let full: f32 = dot(a, full0) + dot(b, full1);
      w.r[0] = vec4f(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[0] = dot(a, thread0) + dot(b, thread1);
      whose[0] = dot(a, short0) + dot(b, short1);
      runs[0] = dot(a, into0) + dot(b, into1);
    }
  }
  {
    let least: f32 = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      var a: vec4f = vec4f((far0 == vec4f(least)));
      var b: vec4f = vec4f((far1 == vec4f(least)));
      let one: f32 = dot(a + b, vec4f(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4f((a > vec4f(0.0)));
      far1 += 1e9 * vec4f((b > vec4f(0.0)));
      let full: f32 = dot(a, full0) + dot(b, full1);
      w.r[1] = vec4f(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[1] = dot(a, thread0) + dot(b, thread1);
      whose[1] = dot(a, short0) + dot(b, short1);
      runs[1] = dot(a, into0) + dot(b, into1);
    }
  }
  {
    let least: f32 = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      var a: vec4f = vec4f((far0 == vec4f(least)));
      var b: vec4f = vec4f((far1 == vec4f(least)));
      let one: f32 = dot(a + b, vec4f(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4f((a > vec4f(0.0)));
      far1 += 1e9 * vec4f((b > vec4f(0.0)));
      let full: f32 = dot(a, full0) + dot(b, full1);
      w.r[2] = vec4f(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[2] = dot(a, thread0) + dot(b, thread1);
      whose[2] = dot(a, short0) + dot(b, short1);
      runs[2] = dot(a, into0) + dot(b, into1);
    }
  }
  {
    let least: f32 = min(min(min(far0.x, far0.y), min(far0.z, far0.w)), min(min(far1.x, far1.y), min(far1.z, far1.w)));
    if (least < 1e8) {
      var a: vec4f = vec4f((far0 == vec4f(least)));
      var b: vec4f = vec4f((far1 == vec4f(least)));
      let one: f32 = dot(a + b, vec4f(1.0));
      a /= one;
      b /= one;
      far0 += 1e9 * vec4f((a > vec4f(0.0)));
      far1 += 1e9 * vec4f((b > vec4f(0.0)));
      let full: f32 = dot(a, full0) + dot(b, full1);
      w.r[3] = vec4f(dot(a, off0) + dot(b, off1), (dot(a, wide0) + dot(b, wide1)) * full, dot(a, bed0) + dot(b, bed1), full);
      w.threads[3] = dot(a, thread0) + dot(b, thread1);
      whose[3] = dot(a, short0) + dot(b, short1);
      runs[3] = dot(a, into0) + dot(b, into1);
    }
  }
  // (Which of these each runs into, by which side.)
  if (runs[0] != 0.0) {
    w.mate[0] = sign(runs[0]) * dot(vec4f((whose == vec4f(abs(runs[0])))), vec4f(1.0, 2.0, 3.0, 4.0));
  }
  if (runs[1] != 0.0) {
    w.mate[1] = sign(runs[1]) * dot(vec4f((whose == vec4f(abs(runs[1])))), vec4f(1.0, 2.0, 3.0, 4.0));
  }
  if (runs[2] != 0.0) {
    w.mate[2] = sign(runs[2]) * dot(vec4f((whose == vec4f(abs(runs[2])))), vec4f(1.0, 2.0, 3.0, 4.0));
  }
  if (runs[3] != 0.0) {
    w.mate[3] = sign(runs[3]) * dot(vec4f((whose == vec4f(abs(runs[3])))), vec4f(1.0, 2.0, 3.0, 4.0));
  }
  w.whose = max(whose, vec4f(0.0));
  return w;
}

fn rockyOf(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.5, i == 31), 0.15, i == 30), 0.3, i == 29), 0.02, i == 28), 0.02, i == 27), 0.1, i == 26), 0.05, i == 25), 0.05, i == 24), 1.0, i == 23), 1.4, i == 22), 1.3, i == 21), 1.0, i == 20), 0.8, i == 19), 0.8, i == 18), 1.8, i == 17), 0.1, i == 16), 0.05, i == 15), 0.3, i == 14), 1.8, i == 13), 1.0, i == 12), 1.4, i == 11), 1.0, i == 10), 1.0, i == 9), 1.0, i == 8), 1.0, i == 7), 1.0, i == 6), 1.0, i == 5), 1.0, i == 4), 1.0, i == 3), 1.5, i == 2), 1.5, i == 1), 0.12, i == 0);
}

fn soilOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.45, i == 31), 1.0, i == 29), 1.0, i == 28), 1.0, i == 27), 1.0, i == 26), 1.0, i == 25), 1.0, i == 24), 1.0, i == 23), 1.0, i == 22), 1.0, i == 21), 1.0, i == 20), 1.0, i == 19), 1.0, i == 18), 1.0, i == 9), 1.0, i == 8), 1.0, i == 7), 1.0, i == 6), 1.0, i == 5), 1.0, i == 4), 1.0, i == 3), 1.0, i == 2);
}

fn woodedOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.4, i == 31), 0.6, i == 29), 1.0, i == 27), 0.12, i == 26), 0.7, i == 25), 0.5, i == 24), 1.0, i == 23), 0.02, i == 22), 0.35, i == 21), 1.0, i == 20), 0.1, i == 16), 1.0, i == 8), 0.25, i == 7), 1.0, i == 4), 1.0, i == 3);
}

fn shrubsOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(0.0, 0.3, i == 31), 0.3, i == 26), 0.2, i == 19), 0.15, i == 4), 1.0, i == 3), 0.6, i == 2);
}

fn lichenOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(0.0, 0.35, i == 31), 0.2, i == 26), 0.3, i == 22), 0.1, i == 21), 0.1, i == 19), 0.1, i == 18), 0.6, i == 17), 1.0, i == 3), 0.5, i == 2), 0.3, i == 1);
}

fn stoneOf_(i: i32) -> f32 {
  return select(select(0.0, 0.3, i == 17), 0.1, i == 1);
}

fn apartOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(0.0, 1.0, i == 31), 1.0, i == 30), 1.0, i == 29), 1.0, i == 26), 1.0, i == 24), 1.0, i == 22), 1.0, i == 21), 1.0, i == 19), 1.0, i == 16), 1.0, i == 9), 1.0, i == 7);
}

// Cells, period a side: the distance to the nearest point and to the next, the nearest's own random, the way to it (cells).
fn fainter_(w: f32, x: f32) -> f32 {
  let t: f32 = clamp(x / w, 0.0, 1.0);
  return t * (3.0 - 2.0 * t);
}

// Flat tones with a soft edge a texel or so wide (crisp, never photographic).
fn edged_(e: f32, v: f32) -> f32 {
  return smoothstep(e - 0.02, e + 0.02, v);
}

// A material's brightness and height there (its variant the second's own numbers). Its shapes small against the layer, eight or more a side and
// even over it: one shape the eye could pick out, once a repeat, is seen again in rows (the three sizes and the land's own noises vary it more
// broadly). Its heights in several sizes, each smaller one over the larger (the owner, 2026-12-13: "the painted heights need more details"), seen in
// depth near (GROUND_GLSL groundHeight); its tones as they were, a few broad ones.
fn painted(uv: vec2f) -> vec2f {
  let v: f32 = f32(fr.u_paint_variant);
  var rel: vec2f;
  if (fr.u_paint_material == 0) {
    // Grass: clumps and tufts in patches, greener and drier; blades lying every way over them, a fine thatch.
    let big: f32 = fbm(uv, 8 + 2 * fr.u_paint_variant, 1);
    let tuft: f32 = fbm(uv, 32, 5);
    let clump: f32 = edged_(0.5, big);
    let b1: vec3f = cells(uv, 40, 41, &rel);
    var blade: f32 = stick(rel, b1.z, 0.42, 0.07) * step(0.35, b1.z);
    let b2: vec3f = cells(uv + 0.37, 56, 43, &rel);
    blade = max(blade, 0.8 * stick(rel, b2.z, 0.4, 0.08) * step(0.45, b2.z));
    let thatch: f32 = fbm(uv, 64, 45);
    return vec2f(0.4 + 0.16 * clump + 0.14 * edged_(0.55, tuft) + 0.05 * (tuft - 0.5) + 0.04 * blade, 0.3 * big + 0.3 * tuft + 0.28 * blade + 0.12 * thatch);
  }
  if (fr.u_paint_material == 1) {
    // Earth: damper and drier patches, clods, pebbles and grit; its second variant dry, cracked here and there.
    let c: vec3f = cells(uv, 12 + 4 * fr.u_paint_variant, 1, &rel);
    let clod: f32 = dome(rel, 0.75);
    let s: vec3f = cells(uv, 40, 7, &rel);
    let stone: f32 = (1.0 - edged_(0.16 + 0.05 * s.z, s.x)) * step(0.8, s.z);
    let pebble: f32 = dome(rel, 0.18 + 0.06 * s.z) * step(0.7, s.z);
    let g: vec3f = cells(uv, 96, 15, &rel);
    let grit: f32 = dome(rel, 0.3) * step(0.4, g.z);
    let crack: f32 = v * (1.0 - fainter_(0.04, c.y - c.x)) * edged_(0.5, fbm(uv, 8, 17));
    let grain: f32 = fbm(uv, 10, 13);
    let fine: f32 = fbm(uv, 48, 19);
    return vec2f(0.46 + 0.14 * edged_(0.52, grain) + 0.04 * (c.z - 0.5) + 0.1 * stone - 0.16 * crack, 0.24 * clod + 0.3 * pebble + 0.12 * grit + 0.22 * grain + 0.12 * fine - 0.28 * crack);
  }
  if (fr.u_paint_material == 2) {
    // Litter: leaves and needles lying over one another, each its own tone, twigs over them, the soil's grain under.
    var b: f32 = 0.42;
    var h: f32 = 0.1 * fbm(uv, 24, 27);
    for (var k: i32 = 0; k < 3; k++) {
      let c: vec3f = cells(uv + 0.13 * f32(k), 20 + 6 * k, 20 + 5 * k, &rel);
      let a: f32 = 6.283 * c.z;
      let r: vec2f = vec2f(rel.x * cos_(a) + rel.y * sin_(a), rel.y * cos_(a) - rel.x * sin_(a));
      let leaf: f32 = 1.0 - edged_(0.32, length(r * vec2f(1.0, 2.2 + v)));
      // (A leaf curled up a little at its edges, not flat.)
      let curl: f32 = leaf * (0.75 + 0.25 * smoothstep(0.1, 0.32, length(r * vec2f(1.0, 2.2 + v))));
      b = mix(b, 0.3 + 0.45 * fract(c.z * 7.3), leaf);
      h = max(h, curl * (0.35 + 0.15 * f32(k)));
    }
    let n1: vec3f = cells(uv, 44, 35, &rel);
    let needle: f32 = stick(rel, n1.z, 0.4, 0.05) * step(0.3, n1.z);
    b = mix(b, 0.34, 0.6 * needle);
    h = max(h, 0.62 * needle);
    let t1: vec3f = cells(uv, 10, 37, &rel);
    let twig: f32 = stick(rel, t1.z, 0.45, 0.035) * step(0.62, fract(t1.z * 3.7));
    b = mix(b, 0.5, twig);
    return vec2f(b, max(h, 0.9 * twig));
  }
  if (fr.u_paint_material == 3) {
    // Rock: flat faces, each tilted its own way (seen in the light more than in its tone), smaller faces broken off them, pits, cracks in some places,
    // lichen in patches.
    let c: vec3f = cells(uv, 8 + 2 * fr.u_paint_variant, 1, &rel);
    let a: f32 = 6.283 * c.z;
    let face: f32 = 0.5 + 0.9 * dot(rel, vec2f(cos_(a), sin_(a))) * (0.4 + 0.6 * fract(c.z * 5.1));
    let crack: f32 = (1.0 - smoothstep(0.0, 0.07, c.y - c.x)) * edged_(0.55, fbm(uv, 8, 29));
    let small: vec3f = cells(uv, 24, 9, &rel);
    let chip: f32 = 0.5 + 0.5 * dot(rel, vec2f(0.6, 0.8)) * small.z;
    let f2: vec3f = cells(uv, 40, 31, &rel);
    let facet: f32 = 0.5 + 0.6 * dot(rel, vec2f(cos_(6.283 * f2.z), sin_(6.283 * f2.z)));
    let p: vec3f = cells(uv, 70, 33, &rel);
    let pit: f32 = (1.0 - edged_(0.14, p.x)) * step(0.6, p.z);
    let lichen: f32 = edged_(0.62, fbm(uv, 10, 21));
    return vec2f(0.48 + 0.06 * (c.z - 0.5) + 0.05 * (small.z - 0.5) + 0.12 * lichen - 0.22 * crack - 0.05 * pit, 0.5 * face + 0.2 * chip + 0.14 * facet + 0.06 * fbm(uv, 48, 39) - 0.16 * crack - 0.1 * pit);
  }
  if (fr.u_paint_material == 4) {
    // Scree: stones, each round with a rough top, smaller stones and gravel in the gaps between them, grit, dark gaps.
    let c: vec3f = cells(uv, 22 + 8 * fr.u_paint_variant, 1, &rel);
    let stone: f32 = sqrt(max(0.0, 1.0 - c.x * c.x / 0.36));
    let rough: f32 = fbm(uv, 64, 47);
    let m: vec3f = cells(uv + 0.29, 50, 49, &rel);
    let middle: f32 = dome(rel, 0.48);
    let g: vec3f = cells(uv, 64, 5, &rel);
    let gravel: f32 = sqrt(max(0.0, 1.0 - g.x * g.x / 0.3));
    let q: vec3f = cells(uv, 128, 53, &rel);
    let grit: f32 = dome(rel, 0.35);
    let gap: f32 = 1.0 - smoothstep(0.0, 0.08, c.y - c.x);
    var h: f32 = max(0.72 * stone + 0.08 * rough * stone, max(0.42 * middle, 0.24 * gravel)) + 0.05 * grit - 0.1 * gap;
    return vec2f(0.36 + 0.3 * c.z + 0.08 * (g.z - 0.5) - 0.2 * gap + 0.05 * (rough - 0.5) * stone, h);
  }
  if (fr.u_paint_material == 5) {
    // Snow: soft drifts, the wind's ripples on them, small scoops the wind took out, a fine crust; its second variant smaller drifts in their place
    // (ripples, laid metres apart, had shown from afar as a faint weave, 2026-12-12).
    let drift: f32 = fbm(uv, 8 + 2 * fr.u_paint_variant, 1);
    let w: f32 = fbm(uv, 5, 7);
    // (Across it a little, by whole turns over the layer: no seam where it meets itself.)
    var t1_: f32;
    if (fr.u_paint_variant > 0) {
      t1_ = fbm(uv, 22, 9);
    } else {
      t1_ = 0.5 + 0.5 * sin_(6.283 * (uv.y * 14.0 + 1.6 * w + uv.x));
    }
    let ripple: f32 = t1_;
    let s: vec3f = cells(uv, 26, 43, &rel);
    let scoop: f32 = dome(rel, 0.5) * step(0.65, s.z);
    let crust: f32 = fbm(uv, 64, 45);
    return vec2f(0.5 + 0.06 * edged_(0.55, drift) + 0.04 * (ripple - 0.5), 0.62 * drift + 0.12 * ripple + 0.08 * crust - 0.14 * scoop);
  }
  if (fr.u_paint_material == 6) {
    // Sand: ripples across it, bent, steeper on their lee side, a few pebbles in it, a fine grain; its second variant soft patches in their place (as
    // snow's).
    let w: f32 = fbm(uv, 3, 1);
    let x: f32 = fract(uv.y * 18.0 + 1.4 * w + uv.x * 2.0);
    var t2_: f32;
    if (fr.u_paint_variant > 0) {
      t2_ = fbm(uv, 12, 5);
    } else {
      t2_ = select((1.0 - x) / 0.3, x / 0.7, x < 0.7);
    }
    let ripple: f32 = t2_;
    let grain: f32 = rnd(vec2i(uv * SIDE), i32(SIDE), 31);
    let p: vec3f = cells(uv, 36, 51, &rel);
    let pebble: f32 = dome(rel, 0.2) * step(0.86, p.z);
    return vec2f(0.48 + 0.08 * edged_(0.5, ripple) + 0.06 * (grain - 0.5) + 0.06 * pebble, 0.72 * ripple + 0.05 * grain + 0.35 * pebble);
  }
  if (fr.u_paint_material == 7) {
    // Humus: dark soil where things rot, crumbs and clumps, thin roots across it, soft pads of moss; its second variant more of the roots and the moss.
    let c: vec3f = cells(uv, 16, 71, &rel);
    let clump: f32 = dome(rel, 0.6) * step(0.35, c.z);
    let crumb: f32 = fbm(uv, 40, 73);
    let r1: vec3f = cells(uv, 12, 75, &rel);
    let root: f32 = stick(rel, r1.z, 0.48, 0.03) * step(0.55 - 0.15 * v, fract(r1.z * 5.3));
    let moss: f32 = edged_(0.6 - 0.06 * v, fbm(uv, 10, 77));
    let fine: f32 = fbm(uv, 64, 79);
    return vec2f(0.42 + 0.08 * edged_(0.5, crumb) + 0.1 * root + 0.06 * moss - 0.05 * clump, 0.3 * clump + 0.3 * crumb + 0.25 * root + 0.12 * moss + 0.1 * fine);
  }
  if (fr.u_paint_material == 8) {
    // Gravel: small angular stones close together, flat-topped, a few larger pebbles among them, soil's grain between; its second variant coarser.
    let g: vec3f = cells(uv, 48 - 12 * fr.u_paint_variant, 81, &rel);
    let facet: f32 = 0.75 + 0.4 * dot(rel, vec2f(cos_(6.283 * g.z), sin_(6.283 * g.z)));
    let stone: f32 = min(1.0, 1.5 * dome(rel, 0.62)) * facet;
    let f: vec3f = cells(uv, 96, 83, &rel);
    let fine: f32 = dome(rel, 0.5);
    let p: vec3f = cells(uv, 18, 85, &rel);
    let pebble: f32 = dome(rel, 0.3) * step(0.78, p.z);
    let gap: f32 = 1.0 - fainter_(0.1, g.y - g.x);
    return vec2f(0.4 + 0.24 * g.z + 0.06 * (f.z - 0.5) - 0.14 * gap + 0.06 * pebble, max(0.55 * stone, max(0.25 * fine, 0.85 * pebble)) - 0.08 * gap + 0.05 * fbm(uv, 64, 87));
  }
  if (fr.u_paint_material == 9) {
    // Crust: a dry ground's skin in plates, cracked between them, their edges curled up a little, flakes off them, a few pebbles left on it (a desert's
    // pavement); its second variant smaller plates, more pebbles.
    let c: vec3f = cells(uv, 10 + 6 * fr.u_paint_variant, 91, &rel);
    let edge: f32 = c.y - c.x;
    let crack: f32 = 1.0 - smoothstep(0.0, 0.035, edge);
    let curl: f32 = 1.0 - smoothstep(0.02, 0.2, edge);
    let fl: vec3f = cells(uv, 44, 93, &rel);
    let flake: f32 = (1.0 - edged_(0.2, fl.x)) * step(0.72, fl.z);
    let p: vec3f = cells(uv, 30, 95, &rel);
    let pebble: f32 = dome(rel, 0.22) * step(0.82 - 0.1 * v, p.z);
    let grain: f32 = fbm(uv, 48, 97);
    return vec2f(0.5 + 0.05 * (c.z - 0.5) - 0.18 * crack + 0.05 * flake - 0.08 * pebble + 0.04 * (grain - 0.5), 0.45 + 0.12 * curl - 0.4 * crack + 0.08 * flake + 0.35 * pebble + 0.08 * grain);
  }
  // Mud: smooth, wetter (darker) hollows, lumps, dried cracks in its second variant.
  let m: f32 = fbm(uv, 8, 1);
  let c: vec3f = cells(uv, 12, 3, &rel);
  let crack: f32 = v * (1.0 - fainter_(0.05, c.y - c.x));
  let l: vec3f = cells(uv, 30, 61, &rel);
  let lump: f32 = dome(rel, 0.4) * step(0.5, l.z);
  let wet: f32 = 1.0 - edged_(0.42, m);
  return vec2f(0.52 - 0.18 * wet - 0.25 * crack + 0.05 * (c.z - 0.5), 0.8 * m + 0.15 * lump + 0.05 * fbm(uv, 48, 63) - 0.35 * crack);
}
