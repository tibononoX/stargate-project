//! uses: cube, noise, sums, tileNumbers, tilePlates, tileRivers, tileShapes

// A cell of a finer level of the planet's map: its land, its water, the rivers beside it. One rule, so that a tile is the same whoever makes it.

const NOISE_COUNT: i32 = 9;
// The noises of a place's land: its plates' edges' three, its crust, its continents' insides, its ocean floors, how its belts stray; with one
// crust, its swells and its rough land. Each: from a radius over so much, so many sizes, its salt, which of `finer` it goes on by.
const NOISES: array<vec4f, 9> = array<vec4f, 9>(vec4f(2.2, 3.0, 41.0, 0.0), vec4f(2.2, 3.0, 42.0, 0.0), vec4f(2.2, 3.0, 43.0, 0.0), vec4f(2.4, 5.0, 51.0, 1.0), vec4f(4.0, 3.0, 52.0, 2.0), vec4f(6.0, 2.0, 53.0, 3.0), vec4f(12.0, 2.0, 55.0, 4.0), vec4f(1.6, 5.0, 0.0, 5.0), vec4f(5.0, 3.0, 31.0, 6.0));

// The means of what shows only where cells are small enough: its loess's gullies (of `net`, 0.82 to 0.95, over the noise), its scablands' channels (0.55 to
// 0.75), its inselbergs (m, where all of them stand), a stepped slope's treads (of a step, under the slope they are cut from).
const GULLIES: f32 = 0.226;
const CHANNELS: f32 = 0.624;
const DOMES: f32 = 2.1;
const TREADS: f32 = -0.375;

// What a cell answers: height, warmth, rain, mountains; its water's surface, its river, its salt, its gravel; three rivers beside it.
var<private> land_: vec4f;
var<private> water_: vec4f;
var<private> beside_: array<vec4f, 3>;
// How each of these runs (runsKept), nought where there is none; its fourth how much of a canyon it lies in (canyons.wgsl).
var<private> runs_: vec4f;

// The ground at a place, as `groundAt` leaves it.
var<private> g_h: f32;
var<private> g_mount: f32;
var<private> g_lat: f32;
var<private> g_river: f32;
var<private> g_gravel: f32;
var<private> g_sea: bool;
var<private> g_lake: vec3f;
var<private> g_still: f32;
var<private> g_rise: f32;
var<private> g_rough: f32;

fn latitudeOf(d: vec3f) -> f32 {
  return 57.29577951308232 * asin_(clamp(select(d.y, dot(d, tile_.sunward.xyz), tile_.sunward.w > 0.5), -1.0, 1.0));
}

// As its plates and its volcanoes made it, worn down towards its sea, then by its glaciers.
fn madeAt(d: vec3f, stands: f32) {
  var who: vec4i = vec4i(0, 0, 0, -1);
  var off: vec4f = vec4f(BIG);
  var N: array<f32, 9>;
  for (var q: i32 = 0; q < NOISE_COUNT; q++) { N[q] = 0.5; }
  for (var q: i32 = select(7, 0, tile_.plates > 0); q < select(NOISE_COUNT, 7, tile_.plates > 0); q++) {
    N[q] = fbm(d, NOISES[q].x, i32(NOISES[q].y), select(tile_.own + i32(NOISES[q].z), tile_.saltN, q == 7), tile_.finer[i32(NOISES[q].w)].x);
  }
  if (tile_.plates > 0) { roundOf(d, N, &who, &off); }
  let F: vec4f = plane(SHELVES_, d);
  var raw: f32 = 0.0;
  var mount: f32 = 0.0;
  landAt(d, N, who, off, F.w, &raw, &mount);
  g_mount = mount;
  var rise_: f32 = 0.0;
  var rough: f32 = 0.0;
  for (var n: i32 = 0; n < tile_.volcanoes.y; n++) { volcano(tile_.volcanoes.x + n * 3, d, &rise_, &rough, &raw); }
  g_rise = rise_;
  g_rough = rough;
  g_lat = latitudeOf(d);
  // (A small moon's has no sea, nor insides that settle: its shape alone.)
  g_h = select(standsAt(raw - tile_.level, g_rise, stands, F.xyz), raw - tile_.level, tile_.rock.w > 0.0) - g_rise;
  if (g_h > 300.0 && tile_.ice.y > 0.5) {
    let summer: f32 = summers[clamp(i32(floor((g_lat + 90.0) * 10.0 + 0.5)), 0, 1800)] - tile_.ice.x;
    let cap: f32 = max(0.0, (summer / tile_.lapse) * 1000.0) + 300.0;
    let cut: f32 = select(0.0, 0.75 * (g_h - cap), g_h > cap);
    g_h -= cut;
    g_mount *= 1.0 - 0.6 * smooth_(0.0, 1500.0, cut);
  }
}

// How high it stands over its stream's bed, 0 to 1; the mean of that where its streams are not known.
var<private> g_over: f32 = 1.0;
const OVERS: f32 = 0.75;
// The same, m: no more than its mountains' own sides climb on the mean where its streams, or its own, are not known.
var<private> g_under: f32 = 0.0;
fn underBy(foot: f32, known: bool) -> f32 {
  return max(0.0, select(min(g_h, 120.0 + 1080.0 * min(1.0, g_mount)), g_h - foot, known));
}

// What the steps of a slope that are not shown take from it, as a mean: `shown` how much of them is, each so high, so much ground over their foot.
fn unshown(shown: f32, high: f32, over: f32) -> f32 {
  return select(0.0, (1.0 - shown) * max(TREADS * high, -over), tile_.meant > 0);
}

// How far its summits stand over its mean, so high (m) and so mountainous: today's ridges; a world's own land's by its streams (map/valleys.rs
// `summit_over`, the same).
fn summitOver(d: vec3f, h: f32, mount: f32) -> f32 {
  if (h <= 0.0) { return 0.0; }
  let relief: f32 = 300.0 + 2700.0 * min(1.0, mount);
  let bank: f32 = min(12.0, 3.0 * h) + h;
  if (tile_.meant <= 0) { return min(relief / 2.0, bank); }
  let by: f32 = 1.0 + 0.35 * (2.0 * noise3(d * (tile_.radiusKm / 26.0), 2091) - 1.0) + 0.15 * (2.0 * noise3(d * (tile_.radiusKm / 9.0), 2092) - 1.0);
  return min(0.65 * relief * by, bank);
}

// Its rivers' valleys cut into it, their sides in steps where their treads are as wide as its cells. The way to them wanders, so that none runs straight.
fn asideOf(d: vec3f) -> vec3f {
  var aside: vec3f = vec3f(0.0);
  for (var i: i32 = 0; i < select(select(3, 6, tile_.cellM < 10000.0), 9, tile_.cellM < 3000.0); i++) {
    let k: f32 = select(select(tile_.radiusKm / 2.5, tile_.radiusKm / 8.0, i < 6), tile_.radiusKm / 30.0, i < 3);
    aside[i % 3] += select(select(1.2, 4.0, i < 6), 12.0, i < 3) * (noise3(vec3f(d.x * k + f32(i), d.y * k - f32(i), d.z * k + 2.0 * f32(i)), 2053 + i) - 0.5);
  }
  return aside / tile_.radiusKm;
}
// The lake round a place (`lakeRound`); the way its rivers are read by.
var<private> g_round: vec4f;
fn rimAt(wd: vec3f) {
  g_round = lakeRound(wd);
  v_rim = select(-BIG, g_round.y, g_round.x > 0.1);
  v_out = vec3f(BIG, 0.0, 0.0);
}
// A range's crests rise and fall into summits and passes (rust-plan/18, A8), so many km from one to the next, by so much of its relief either way: all of it on a crest, nothing on a
// stream's bed (`high`: how far up from the one to the other, 0 to 1), none where its cells are too wide to show it.
const PASSES_: array<vec2f, 2> = array<vec2f, 2>(vec2f(5.2, 0.2), vec2f(2.7, 0.1));
fn passesAt(d: vec3f, h: f32, high: f32) -> f32 {
  var by: f32 = 0.0;
  for (var i: i32 = 0; i < 2; i++) {
    let p: vec2f = PASSES_[i];
    if (tile_.meant <= 0 || tile_.cellM > 400.0 * p.x) { continue; }
    by += p.y * (2.0 * noise3(TURN[(5 * i + 3) % 24] * d * (tile_.radiusKm / p.x), 2101 + i) - 1.0);
  }
  // (By the sea no more than it stands over it: no island of it, no bay.)
  return by * min(300.0 + 2700.0 * min(1.0, g_mount), max(0.0, h)) * high * sqrt(high) * smooth_(0.05, 0.3, g_mount);
}
// Its side valleys' depth is not the same all along a slope: so wide a country at a time, km, from so much of it to so much.
const UNEVEN_: vec3f = vec3f(6.5, 0.35, 1.45);
fn unevenAt(d: vec3f) -> f32 {
  if (tile_.meant <= 0) { return 1.0; }
  return mix(UNEVEN_.y, UNEVEN_.z, smooth_(0.2, 0.8, noise3(d * (tile_.radiusKm / UNEVEN_.x), 2103)));
}
// How much of a canyon it lies in: none on its rim, whole a step under it.
var<private> g_canyon: f32;
fn carvedAt(d: vec3f) {
  g_canyon = 0.0;
  let wd: vec3f = unit(d + asideOf(d));
  nearWay_ = wd;
  var side: i32 = tile_.size;
  if (tile_.meant > 0) { rimAt(wd); }
  for (var l: i32 = 0; l <= tile_.streams; l++) {
    valleys(listOf(l, cellIn(wd, side)), wd, tile_.cellM, g_h);
    side *= 4;
    // (The map's own rivers alone lead out of a lake.)
    v_rim = -BIG;
  }
  g_under = underBy(v_foot, v_low < 1.0e20 && tile_.streams >= 2);
  if (v_low >= g_h) { return; }
  let cut: f32 = g_h - v_low;
  // (On its stream's bed nothing, from half way up to its summits all; as a mean where its cells are too wide for its finest streams.)
  g_over = smooth_(0.0, 0.5, (v_low - v_foot) / max(1.0, g_h - v_foot)) * select(1.0, OVERS, tile_.streams < 2);
  let passes: f32 = passesAt(d, v_low, clamp((v_low - v_foot) / max(1.0, g_h - v_foot), 0.0, 1.0));
  g_under = max(0.0, g_under + v_low - g_h) * unevenAt(d);
  g_h = v_low + passes;
  let s: f32 = abs(v_stepHigh);
  g_canyon = select(0.0, smooth_(0.0, max(1.0, 0.4 * s), cut), v_stepHigh < 0.0);
  if (s > 0.0 && g_h > v_bed) {
    let rel: f32 = g_h - v_bed;
    let low: f32 = select(1.0, 1.0 - smooth_(3.0 * s, 4.0 * s, rel), v_stepHigh > 0.0);
    let shown: f32 = smooth_(0.5 * tile_.cellM, 1.5 * tile_.cellM, s / v_slope);
    let k: f32 = shown * smooth_(0.0, s, cut) * low;
    g_h += k * (v_bed + stepped(rel, s) - g_h) + smooth_(0.0, s, cut) * low * unshown(shown, s, rel);
  }
}

// How much of a lake there is where its water ends: a little out from its cells' edge.
const SHORE_: f32 = 0.42;
// How far its bays and its capes go in and out, by how much of it there is: four sizes of them, each some third of the one before; so many to a cell of the map.
const BAYS_: array<vec2f, 4> = array<vec2f, 4>(vec2f(0.5, 0.4), vec2f(1.6, 0.16), vec2f(5.0, 0.05), vec2f(15.0, 0.016));
fn baysAt(d: vec3f) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    let k: f32 = BAYS_[i].x * f32(tile_.size);
    if (tile_.cellM * k > 700.0 * tile_.radiusKm) { continue; }
    let p: vec3f = TURN[(3 * i + 5) % 24] * d;
    sum += BAYS_[i].y * (2.0 * noise3(p * k + vec3f(f32(i)), 2095 + i) - 1.0);
  }
  return sum;
}
// A lake's shore is its land's (docs/rust-plan/24, RW6): it goes in and out by bays and capes, up its valleys and round its ridges, islands off it; its floor comes up to its level there, and the
// land stands over it from there on as high as it stands, by degrees.
fn shoredAt(d: vec3f) {
  let lake: vec4f = g_round;
  g_lake = vec3f(max(0.0, lake.x - 0.1), lake.y, 0.0);
  if (g_lake.x <= 0.0) { return; }
  let level: f32 = lake.y;
  let known: bool = v_low < 1.0e20;
  // (A river that leads down from it, but for one in its own middle: it runs in a gorge through the lake's rim, as wide as its floor; the lake ends short of it, the land between stands over them both.)
  let leads: f32 = smooth_(1.0, 4.0, level - v_out.y) * select(0.0, 1.0, v_out.x < 1.0e20);
  let gorge: f32 = max(v_out.z, max(500.0, 1.5 * tile_.cellM));
  let dry: f32 = leads * (1.0 - smooth_(2.5 * gorge, 4.0 * gorge, v_out.x)) * (1.0 - smooth_(0.6, 0.7, lake.x));
  let kept: f32 = (1.0 - smooth_(gorge, 2.5 * gorge, v_out.x)) * (1.0 - smooth_(0.5, 0.6, lake.x));
  let by: f32 = baysAt(d) + 0.2 * (OVERS - select(OVERS, g_over, known));
  var much: f32 = lake.x + smooth_(0.1, 0.3, lake.x) * by;
  much = mix(much, max(much, SHORE_ + 0.14), lake.w);
  much = mix(much, min(much, 0.0), dry);
  let out: f32 = clamp((SHORE_ - much) / (SHORE_ - 0.1), 0.0, 1.0);
  let floor_: f32 = -lake.z * smooth_(0.0, 0.25, much - SHORE_);
  let land: f32 = 20.0 * out + max(0.0, g_h - level) * smooth_(0.0, 0.25, out);
  let near: f32 = smooth_(0.1, SHORE_ - 0.15, max(lake.x, much));
  // (Nor any land by that river lower than its bed: a deep's floor, where its line crosses one.)
  g_h += near * (1.0 - smooth_(2.5 * gorge, 4.0 * gorge, v_out.x)) * max(0.0, v_out.y - g_h);
  let more: f32 = near * (level + select(land, floor_, much > SHORE_) - g_h);
  // (All of it alike, its streams' beds too, which are laid after it: tiles/beds.rs `Bare`. Let be by how high it stood over its own stream, it was cut in squares where that is another one.)
  g_h += more * (1.0 - kept * leads);
  // (Its shore is held to no parent's mean, whichever way it goes: tiles/levels.rs `free`. Its rim was let down under its water.)
  g_lake.x = max(g_lake.x, 0.3 * near);
  g_lake.y -= select(0.0, 600.0, much < SHORE_ - 0.12);
}

// Under a lake's water never higher than its floor; its surface falling away under its land at its end; the sea held back from a hollow lower than it.
fn filledAt(d: vec3f, settled: f32) {
  g_lake = lakeAt(d);
  g_still = -30000.0;
  if (tile_.meant > 0) {
    let seas: f32 = g_lake.z;
    shoredAt(d);
    g_lake.z = seas;
    g_still = select(-30000.0, g_lake.y, g_lake.x > 0.0);
  } else if (g_lake.x > 0.0) {
    // (Towards the lake whole, and wherever its stream is down at its level: it ran on through the shallows between banks of its own. Further off its streams' beds stay where they run.)
    let down: f32 = g_lake.x * min(0.0, settled - g_h);
    g_h += down * mix(letCut_(-down), 1.0, max(smooth_(0.3, 0.7, g_lake.x), 1.0 - smooth_(0.0, 2.0, v_foot - g_lake.y)));
    g_lake.y -= 600.0 * (1.0 - smooth_(0.0, 0.1, g_lake.x));
    g_h = max(g_h, g_lake.y + 2.0 - 1000.0 * smooth_(0.15, 0.3, g_lake.x));
    g_still = g_lake.y;
  }
  let seas: f32 = g_lake.z * (1.0 - smooth_(0.0, 0.1, g_lake.x));
  if (seas > 0.0) {
    let top: f32 = -600.0 * (1.0 - smooth_(0.0, 0.1, seas));
    if (seas < 0.3) { g_h = max(g_h, top + 6.0 - 20000.0 * smooth_(0.15, 0.3, seas)); }
    g_still = max(g_still, top);
  }
}

// Low coasts never flat at the sea's level: a metre or two up and down, each size only where the cells show it.
fn wobbled(d: vec3f) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    let size: vec2f = select(select(select(vec2f(0.45, 4.0), vec2f(1.3, 3.0), i == 2), vec2f(4.0, 2.0), i == 1), vec2f(12.0, 1.0), i == 0);
    if (tile_.cellM >= size.x * 400.0) { continue; }
    let n: i32 = i32(size.y);
    let p: vec3f = TURN[(n + 7) % 24] * d;
    let k: f32 = tile_.radiusKm / size.x;
    sum += noise3(vec3f(p.x * k + size.y, p.y * k - size.y, p.z * k), 2070 + n) - 0.5;
  }
  return sum;
}

// How much of what is cut in its land once its streams are laid, so deep (m), is let be: on their beds nothing, all from half as high again over them. (Old shorelines, a megaflood's
// channels, a lake's hollow cut under them: a stream was left up to 60 m over the ground round it, on a dike. A cut of nothing is measured against 1 m: against none it is no number.)
fn letCut_(deep: f32) -> f32 {
  return select(1.0, smooth_(0.0, max(1.0, 1.5 * deep), g_h - v_foot), tile_.meant > 0 && v_low < 1.0e20);
}

// Benches, scablands, its volcanoes over all, inselbergs, low coasts.
fn markedAt(d: vec3f, E: vec4f) {
  let radiusM: f32 = tile_.radiusKm * 1000.0;
  let D: vec4f = plane(BENCHES_, d);
  if (D.x > 0.0) {
    let own: vec4f = cell(BENCHES_, cellIn(d, tile_.size));
    if (own.w > 0.0 && g_h > own.y && g_h < own.z) {
      let much: f32 = smooth_(0.5, 1.0, D.x) * (1.0 - smooth_(0.2, 0.5, g_mount)) * letCut_(own.w);
      let shown: f32 = 1.0 - smooth_(2000.0, 6000.0, tile_.cellM);
      g_h += much * shown * (own.y + stepped(g_h - own.y, own.w) - g_h) + much * unshown(shown, own.w, g_h - own.y);
    }
  }
  if (E.z > 0.0 && g_h > 0.0) {
    // (None by a lake: its rim was cut through under its level.)
    let deep: f32 = E.z * 60.0 * letCut_(60.0) * (1.0 - select(0.0, smooth_(0.0, 0.05, g_lake.x), tile_.meant > 0));
    if (tile_.cellM < 2400.0) {
      g_h -= deep * net(noise3(d * (radiusM / 6000.0), 2083), 0.55, 0.75);
    } else if (tile_.meant > 0) {
      g_h -= deep * CHANNELS;
    }
    g_gravel = max(g_gravel, 0.7 * E.z);
  }
  g_h += g_rise;
  if (E.y > 0.0 && g_h > 5.0 && !g_sea) { g_h += E.y * select(domesAt(d, tile_.cellM, radiusM), DOMES, tile_.meant > 0 && tile_.cellM >= 1500.0); }
  let low: f32 = 1.0 - smooth_(1.5, 6.0, abs(g_h));
  if (low > 0.0) { g_h += low * 4.0 * wobbled(d); }
  g_mount = max(g_mount, g_rough);
}

// Its hollows filled by its rivers' rock (B); brought down to its great rivers; its loess, so deep, cut by gullies; its ridges over its mean as far as its valleys go under it.
fn laidAt(d: vec3f, loess: f32, B: vec4f) {
  if (B.x > 0.0) { g_h += B.x * max(0.0, B.y - g_h); }
  // (map/graded.rs `MOST`, the same: never down to its sea for it.)
  g_h -= min(plane(LOWERED_, d).x, 0.75 * max(0.0, g_h));
  if (loess > 0.0 && g_h > 0.0) {
    g_mount *= 1.0 - 0.6 * smooth_(0.0, 150.0, loess);
    var gullied: f32 = select(0.0, 0.5 * GULLIES, tile_.meant > 0);
    if (tile_.cellM < 1600.0) { gullied = 0.5 * net(noise3(d * (tile_.radiusKm * 1000.0 / 4000.0), 2081), 0.82, 0.95); }
    g_h += loess * (1.0 - gullied);
  }
  g_h += summitOver(d, g_h, g_mount);
}

// The land a river told to run by q crosses, before any valley is cut in it, m (g_h): there, or where the way aside leads back from (tiles/beds.rs). Round a lake it comes down to
// that lake's floor, as it does once cut; where water stands, its level.
fn bareAt(q: vec3f) {
  var d: vec3f = q;
  for (var n: i32 = 0; n < 2; n++) { d = unit(q - asideOf(d)); }
  let E: vec4f = plane(MANTLE_, d);
  madeAt(d, E.w);
  let B: vec4f = plane(WATERS_, d);
  laidAt(d, E.x, B);
  v_low = BIG;
  if (tile_.meant > 0) { rimAt(q); }
  v_rim = -BIG;
  filledAt(d, B.y);
  // (Its volcanoes are over that: one that stands on its sea's floor had its rivers told from its sea's top up, 2,900 m over its sides, ticket 214.)
  g_h = max(g_h, g_still - g_rise);
}

// The ground at a place, before its lake district's lakes.
fn groundAt(d: vec3f) {
  let radiusM: f32 = tile_.radiusKm * 1000.0;
  for (var j: i32 = 0; j < 3; j++) {
    nearOff_[j] = BIG;
    nearest_[j] = vec2i(0);
  }
  let E: vec4f = plane(MANTLE_, d);
  madeAt(d, E.w);
  // (A small moon's ground is its shape alone, as made: no rivers, no loess, no marks.)
  let rock: bool = tile_.rock.w > 0.0;
  let B: vec4f = plane(WATERS_, d);
  if (!rock) { laidAt(d, E.x, B); }
  g_river = 0.0;
  g_gravel = 0.0;
  g_sea = false;
  v_low = BIG;
  v_foot = 0.0;
  g_over = select(1.0, OVERS, tile_.streams < 2);
  g_under = underBy(0.0, false);
  v_bed = 0.0;
  v_off = BIG;
  v_floor_ = 0.0;
  v_wide = 0.0;
  v_phase = 0.0;
  v_side = 1.0;
  v_pattern = 0;
  v_stepHigh = 0.0;
  v_slope = 1.0;
  if (rock) {
    g_lake = vec3f(0.0);
    g_still = -30000.0;
    return;
  }
  // Its fans, its rivers through them, its lakes, then its mouths: one loop, so that a compiler pastes `shaped` in once.
  for (var turn: i32 = 0; turn < 2; turn++) {
    let laid: vec2i = select(tile_.mouths, tile_.fans, turn == 0);
    var h: f32 = g_h;
    var river: f32 = g_river;
    var gravel: f32 = g_gravel;
    var sea: bool = g_sea;
    for (var n: i32 = 0; n < laid.y; n++) { shaped(laid.x + n * 6, d, radiusM, tile_.cellM, &h, &river, &gravel, &sea); }
    g_h = h;
    g_river = river;
    g_gravel = gravel;
    g_sea = sea;
    if (turn == 0) {
      carvedAt(d);
      filledAt(d, B.y);
    }
  }
  markedAt(d, E);
}

fn rainUp(over: f32, lat: f32) -> f32 {
  if (over <= 0.0) { return 1.0; }
  let top: f32 = 1250.0 + 1250.0 * smooth_(tile_.tropics - 5.0, tile_.tropics + 5.0, abs(lat));
  return select(max(0.6, 1.6 - (0.5 * (over - top)) / top), 1.0 + (0.6 * over) / top, over < top);
}

fn climb(high: f32, upwind: f32) -> f32 { return select(0.0, clamp((high - upwind) / 1500.0, 0.0, 2.0), high > 0.0); }

// Its warmth, the first level's, cooler or warmer as it stands; its rain, but for its own height on a slope the wind climbs and on a range.
fn landOf(d: vec3f, m: vec4f, belts: f32) -> vec4f {
  let warmth: f32 = m.y + (tile_.lapse * (max(0.0, m.x) - max(0.0, g_h))) / 1000.0;
  let a: f32 = abs(g_lat);
  let from_: f32 = select(-tile_.spin, tile_.spin, a < tile_.tropics || tile_.lastJet < 0.0 || a > tile_.lastJet + 10.0);
  let windward: vec3f = select(unit(cross(vec3f(0.0, 1.0, 0.0), d)) * from_, unit(d * dot(d, tile_.sunward.xyz) - tile_.sunward.xyz), tile_.sunward.w > 0.5);
  let upwind: f32 = max(0.0, plane(CELLS_, unit(d + windward * tile_.step)).x);
  let rain: f32 = (m.z + belts * 0.3 * (climb(g_h, upwind) - climb(m.x, upwind))) * (rainUp(g_h, g_lat) / rainUp(m.x, g_lat));
  return vec4f(floor(g_h * 10.0 + 0.5) / 10.0, floor(warmth * 10.0 + 0.5) / 10.0, floor(max(0.0, rain) * 1000.0 + 0.5) / 1000.0, floor(g_mount * 1000.0 + 0.5) / 1000.0);
}

// Its water's surface, the river that covers so much of it by its pattern, its salt, its gravel.
fn waterOf(surface: f32, ponded: bool, salted: f32, over: f32) -> vec4f {
  let box: f32 = tile_.cellM;
  var stream: f32 = 0.0;
  if (v_pattern == 2) {
    let bend: f32 = sin_(v_phase + 0.9 * sin_(v_phase / 3.7)) * (0.75 + 0.25 * sin_(v_phase / 5.3));
    stream = channel(v_side * v_off - 5.0 * v_wide * bend, v_wide, box);
  } else if (v_pattern == 3) {
    let bed: f32 = channel(v_off, 2.5 * v_wide, box);
    stream = 0.4 * bed;
    g_gravel = max(g_gravel, 0.6 * bed);
  } else if (v_pattern == 4) {
    stream = 0.5 * channel(v_off, 2.0 * v_wide, box);
  } else {
    stream = channel(v_off, v_wide, box);
  }
  if (ponded && p_off < 0.0) { stream = 0.0; }
  // (None drawn under a lake it has come into.)
  if (tile_.meant > 0 && g_lake.x > 0.0) { stream *= 1.0 - smooth_(2.0, 8.0, surface - g_h); }
  let salt: f32 = select(salted, salted * (0.9 * (1.0 - smooth_(2.0, 20.0, over)) + 0.1 * (1.0 - smooth_(10.0, 150.0, over))), salted > 0.0);
  return vec4f(surface, floor(max(stream, g_river) * 1000.0 + 0.5) / 1000.0, floor(salt * 1000.0 + 0.5) / 1000.0, floor(g_gravel * 1000.0 + 0.5) / 1000.0);
}

// The rivers beside it, for the land near one; how far its land's relief is let be. (The first keeps that in its spare room, a 63rd at a time; the
// second its lake district's share of lake, the third its kind, for the land near one to draw its smallest lakes by: meres.wgsl, 9b q.)
fn besideOf(ponded: bool, share: f32, district: i32) {
  var calm: f32 = 1.0;
  if (ponded) { calm = smooth_(0.0, p_holds - 1.5 * tile_.cellM, p_off); }
  if (g_lake.x > 0.0) { calm = select(0.0, 1.0 - smooth_(0.0, 0.1, g_lake.x), tile_.meant > 0); }
  runs_ = vec4f(0.0);
  for (var k: i32 = 0; k < 3; k++) {
    let kept: f32 = select(select(calm, clamp(share / MERE_SHARE_KEPT, 0.0, 1.0), k == 1), f32(district) / 63.0, k == 2);
    beside_[k] = vec4f(5.0 * tile_.cellM, 0.0, 6144000.0 + floor(kept * 63.0 + 0.5), 0.0);
    if (nearest_[k].y != 0) { 
      beside_[k] = riverKept(nearest_[k].x, nearWay_, tile_.cellM, kept);
      runs_[k] = runsKept(nearest_[k].x, nearWay_);
    }
  }
  // (Past its mouth, as high as the one it runs into there.)
  let told: array<vec4f, 3> = beside_;
  for (var k: i32 = 0; k < 3; k++) {
    let past: vec2f = pastIt_(k, nearWay_, tile_.cellM);
    if (past.x >= 0.0 && tile_.meant > 0) {
      let full: f32 = told[k].y - 128.0 * floor(told[k].y / 128.0);
      let calmed: f32 = told[k].z - 64.0 * floor(told[k].z / 64.0);
      beside_[k].y = told[k].y - full + floor(full * past.y + 0.5);
      beside_[k].z = 64.0 * floor(told[i32(past.x)].z / 64.0) + calmed;
    }
  }
}
// The most of a district's share kept there (the ice's is 0.12 at most: map/shapes.rs GLACIAL_SHARE).
const MERE_SHARE_KEPT: f32 = 0.126;

// The way to a cell of the tile, the first at -1 along and down it: past its face's edge, the next face's there.
fn cellWay(a: i32, b: i32) -> vec3f {
  let g: vec2f = vec2f(tile_.tile.zw * 64 - 1 + vec2i(a, b));
  return unit(faceVec(tile_.tile.y, 2.0 * ((g.x + 0.5) / tile_.G) - 1.0, 2.0 * ((g.y + 0.5) / tile_.G) - 1.0));
}

// The way up a cell's slope, rise over run on its map's frame, by how much higher it stands a cell on along it and down it (m); out of the ground, how high it
// stands over its stream's bed (under, m), in km.
var<private> uphill: vec3f;
fn uphillAt(a: i32, b: i32, along: f32, down: f32, under: f32) {
  let g: vec2f = vec2f(tile_.tile.zw * 64 - 1 + vec2i(a, b));
  let s: f32 = 2.0 * ((g.x + 0.5) / tile_.G) - 1.0;
  let t: f32 = 2.0 * ((g.y + 0.5) / tile_.G) - 1.0;
  let c: vec3f = faceVec(tile_.tile.y, 0.0, 0.0);
  let v: vec3f = faceVec(tile_.tile.y, s, t);
  let k: f32 = 0.5 * tile_.G * length(v) / (tile_.radiusKm * 1000.0);
  uphill = k * (along * (faceVec(tile_.tile.y, 1.0, 0.0) - c - s * c) + down * (faceVec(tile_.tile.y, 0.0, 1.0) - c - t * c)) + 0.001 * under * unit(v);
}

// The land of a cell whose height and mountains are told (tiles/levels.rs: held to its parent's): its warmth and its rain by them.
fn landHeld(a: i32, b: i32, h: f32, mount: f32) {
  let own: vec3f = cellWay(a, b);
  g_h = h;
  g_mount = mount;
  g_lat = latitudeOf(own);
  land_ = landOf(own, plane(CELLS_, own), plane(SALTS_, own).y);
  land_.x = h;
}

// A cell of the tile, one more all round it.
fn tileCell(a: i32, b: i32) {
  let own: vec3f = cellWay(a, b);
  let C: vec4f = plane(SALTS_, own);
  var district: i32 = 0;
  if (C.z > 0.0) { district = i32(cell(SALTS_, cellIn(own, tile_.size)).w + 0.5); }
  // (A world's own land's are laid once its tile is whole: tiles/lakes.rs.)
  districtLake(own, C.z, select(district, 0, tile_.meant > 0), tile_.cellM, tile_.radiusKm * 1000.0);
  // A lake district's lake by it stands at its ground's level at its own middle: worked out first, the same way.
  var level: f32 = -BIG;
  for (var turn: i32 = select(1, 0, p_here); turn < 2; turn++) {
    groundAt(select(own, p_at, turn == 0));
    if (turn == 0 && g_h > 2.0 && !g_sea && g_lake.x <= 0.0) { level = floor(g_h + 0.5); }
  }
  let ponded: bool = level > -1.0e20 && g_h > 2.0 && !g_sea && g_lake.x <= 0.0;
  if (ponded) { g_h = lakeGround(level, g_h); }
  let m: vec4f = plane(CELLS_, own);
  land_ = landOf(own, m, C.y);
  water_ = waterOf(select(floor(select(g_still, level, ponded) + 0.5), 0.0, g_sea), ponded, C.x, g_h - m.x);
  if (tile_.beside > 0) {
    besideOf(ponded, C.z, district);
    runs_.w = floor(g_canyon * 63.0 + 0.5) / 63.0;
  }
}
