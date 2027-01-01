//! uses: bound, farPages, ground/cracks_near, kit, made/blocks, made/pieces, world

// The land's window sorted by tiles of eight pixels, each told what its colour needs: whether any of it is as the planet is from afar or is its sea, and
// which volcanoes reach it; and whether any of it is near, where the ground has its textures.

@group(3) @binding(30) var marks: texture_2d<u32>;

// A tile's place, its x then its y by 65536, and its volcanoes, a bit each: a list for each kind, one after another.
@group(3) @binding(33) var<storage, read_write> tiles: array<vec2u>;
// How each kind's squares are drawn: their four corners, so many of them.
struct Drawn { corners: u32, many: atomic<u32>, first: u32, from_: u32 }
@group(3) @binding(34) var<storage, read_write> drawn: array<Drawn, 14>;
// Each tile's volcanoes, by its place in the window; then the cracks each tile of clear ice may see, FOUND_ numbers a tile (ground/found.wgsl says which).
@group(3) @binding(36) var<storage, read_write> burning: array<u32>;

const PLANET = 1u;
const FIRES = 2u;
const NEAR = 4u;
const LAND = 8u;
// Whether any of it is neither open sea nor held whole by the pages baked for afar: a tile of none such is a kind of its own, the last (`open_sea.wgsl`).
const OTHER = 16u;
const SEA = 8u;
// Whether any of it is at one's feet (`feet.wgsl`). A near tile of none such, no volcano reaching it, is of two kinds more, after the sea's: far colours in it or not.
const FEET = 32u;
const PAST = 9u;
// Whether any of it is a glacier's bare ice near enough to be seen into (ground/ice_deep.wgsl): a kind of its own, but where a volcano reaches it.
const ICE = 64u;
const INTO = 11u;
// Whether any of it is a lake or a river that may be frozen, near or far (ground/lake_deep.wgsl): a kind of its own too, whatever ice lies beside it.
const LAKE = 128u;
const FROZEN = 12u;
// Whether any of it may be a wall of rock, near and with no volcano by: listed once more, last, for the pass that lays its paint (pass/walls.wgsl). No kind of its own.
const ROCK = 256u;
const WALLS = 13u;

const FOUND_ = 32u;
const FOUND_OWN_ = 255u;
// Only as bare as clear ice begins, 0.12 of world/rules/ice.wgsl `ICE_CLEARS_`, told at four metres of water for the whole, and a little less: a white glacier looks for no crack.
const ICE_FROM_ = -60.4;
// Clear ice in a square of four pixels: the least and the most of where it is (x, z) and of how far one sees along it for each metre down; of a pixel's width. None: the least over the most.
var<workgroup> iceLeast: array<vec4f, 16>;
var<workgroup> iceMost: array<vec4f, 16>;
var<workgroup> iceWide: array<vec2f, 16>;
// The cells of its three sizes of crack, as many each way as one pixel looks through and one more: 7, 5 and 5 a side; which of each one's its pixels may see.
const CELLS = 99u;
var<workgroup> cells: array<u32, 99>;

struct IceTile_ { p: vec2f, along: vec2f, more: vec2f, px: vec2f, any_: bool }
// What a tile's pixels look through, from their middle: how far off it any of them begins, and how much farther apart they are a metre down.
fn iceTile_() -> IceTile_ {
  var a = vec4f(1e9);
  var b = vec4f(-1e9);
  var w = vec2f(1e9, 0.0);
  for (var i = 0u; i < 16u; i++) {
    a = min(a, iceLeast[i]);
    b = max(b, iceMost[i]);
    w = vec2f(min(w.x, iceWide[i].x), max(w.y, iceWide[i].y));
  }
  let mid = 0.5 * (a + b);
  return IceTile_(mid.xy, mid.zw, vec2f(0.5 * length(b.xy - a.xy) + 0.005, 0.5 * length(b.zw - a.zw)), w, w.y > 0.0);
}
fn iceSize_(which: u32, px: vec2f) -> Cracks_ {
  // (By its finest pixel: forks and short ones where any of them tells them.)
  return sizeOf_(which, toldBy_(px.x), smallBy_(px.x));
}
fn iceFrom_(t: IceTile_, which: u32) -> vec2f { return t.p + select(0.0, 1.1, which == 2u) * t.along; }
fn iceMiddle_(t: IceTile_, which: u32) -> vec2i {
  let all_ = iceSize_(which, t.px);
  return vec2i(floor((iceFrom_(t, which) + 0.5 * all_.deep * t.along) / all_.wide));
}
// How much farther than the middle's any pixel's sight may pass a crack of that size.
fn iceMore_(t: IceTile_, which: u32) -> f32 { return t.more.x + (select(0.0, 1.1, which == 2u) + iceSize_(which, t.px).deep) * t.more.y; }
// The `n`th cell of all: its size, and how far from the middle one.
fn iceCell_(n: u32) -> vec3i {
  if (n < 49u) { return vec3i(0, i32(n % 7u) - 3, i32(n / 7u) - 3); }
  let m = n - 49u;
  return vec3i(1 + i32(m / 25u), i32(m % 5u) - 2, i32((m % 25u) / 5u) - 2);
}
fn iceAsked_(t: IceTile_, n: u32) -> u32 {
  let c = iceCell_(n);
  let which = u32(c.x);
  if (which == 1u && smallBy_(t.px.x) <= 0.0) { return 0u; }
  let slant = max(length(t.along), 1e-4);
  return cellNear_(iceMiddle_(t, which) + c.yz, iceFrom_(t, which), t.along / slant, slant, iceSize_(which, t.px), vec2f(1.0, 0.0),
    t.px.y + select(0.0, 0.02, which == 2u), iceMore_(t, which));
}
// All that was found for the tile, told for its pixels (ground/found.wgsl).
fn iceFound_(t: IceTile_, tile: u32) {
  let from_ = arrayLength(&burning) / (FOUND_ + 1u) + FOUND_ * tile;
  // (A tile that spans more than a short one's cell: a ridge of ice before farther ice. Its pixels look for themselves.)
  if (!t.any_ || max(iceMore_(t, 0u), max(iceMore_(t, 1u), iceMore_(t, 2u))) > 0.75) {
    burning[from_] = select(0u, FOUND_OWN_, t.any_);
    return;
  }
  var many = 0u;
  var two = 0u;
  for (var n = 0u; n < CELLS; n++) {
    let those = cells[n];
    if (those == 0u) { continue; }
    let c = iceCell_(n);
    for (var f = 0u; f < 5u; f++) {
      if ((those & (1u << f)) == 0u) { continue; }
      if (many >= 2u * (FOUND_ - 7u)) {
        burning[from_] = FOUND_OWN_;
        return;
      }
      let one = u32(c.x) | (f << 2u) | (u32(c.y + 4) << 5u) | (u32(c.z + 4) << 9u);
      two = select(two | (one << 16u), one, (many & 1u) == 0u);
      burning[from_ + 7u + many / 2u] = two;
      many++;
    }
  }
  for (var which = 0u; which < 3u; which++) {
    let m = bitcast<vec2u>(iceMiddle_(t, which));
    burning[from_ + 1u + 2u * which] = m.x;
    burning[from_ + 2u + 2u * which] = m.y;
  }
  burning[from_] = many;
}
// The clear ice of a square of four pixels, for its tile: where each is and how one sees into it, as `fromG` has them (made/near_kept.wgsl `v_at`, `v_rel`; clear.wgsl).
fn iceSquare_(at: vec2u, i: u32, icy: bool) {
  var a = vec4f(1e9);
  var b = vec4f(-1e9);
  var w = vec2f(1e9, 0.0);
  for (var k = 0u; k < 4u && icy; k++) {
    let c = at + vec2u(k & 1u, k >> 1u);
    if (any(c >= textureDimensions(marks)) || (textureLoad(marks, vec2i(c), 0).x & 3u) != 1u) { continue; }
    let one = textureLoad(u_g, vec2i(c), 0, 0);
    let two = textureLoad(u_g, vec2i(c), 1, 0);
    let px = max(0.7 * bitcast<f32>(one.w), 0.0005);
    if (px > 0.12 || waterFrom(two.y).x >= ICE_FROM_) { continue; }
    let q = bitcast<vec3f>(one.xyz);
    let in_ = wayIn_((q + bitcast<f32>(two.x) * normalize(fr.u_up + q / world_.R_) - fr.u_lift) * fr.u_eyeFrame);
    let its = vec4f(fr.u_eyeAt.xz + (q * fr.u_eyeFrame).xz, in_.xy * in_.z);
    a = min(a, its);
    b = max(b, its);
    w = vec2f(min(w.x, px), max(w.y, px));
  }
  iceLeast[i] = a;
  iceMost[i] = b;
  iceWide[i] = w;
}

var<workgroup> needs: atomic<u32>;
var<workgroup> fires: atomic<u32>;

fn pagesHold(way: vec3f) -> bool {
  var page: Page_;
  return bakedGround(way, &page) >= 0.9995;
}
// Whether the water that stands at a pixel, so high, may be ice: its summer or its season now cold enough, with some 3 °C to spare for how its place lies (`iceNear`, in
// world/rules/fromHigh.wgsl, says it). Its climate as the land's pieces keep it (`fromG`).
fn mayFreeze_(p: vec2i, high: f32) -> bool {
  let half_ = unpack2x16float(textureLoad(u_g, p, 2, 0).x).x;
  let summer = bitcast<f32>(textureLoad(u_g, p, 1, 0).z) + half_ - fr.u_land.z * (high - fr.u_land.x);
  let north = smoothstep(-0.05, 0.05, unpack2x16float(textureLoad(u_g, p, 3, 0).z).x);
  return summer < 9.5 || summer - half_ + half_ * mix(-fr.u_season, fr.u_season, north) < 5.6;
}
// The way to the land at a pixel; its square's own where there is none.
fn wayAt(p: vec2u) -> vec3f {
  return normalize(fr.u_up + bitcast<vec3f>(textureLoad(u_g, vec2i(p), 0, 0).xyz) / world_.R_);
}
// Which volcanoes light or smoke over a place, a pixel so wide, a bit each.
fn firesBy_(q: vec3f, wide: f32) -> u32 {
  var burn = 0u;
  for (var n = 0; n < fr.u_fireCount; n++) {
    let A = fr.u_fires[21 * n];
    let to = q - A.xyz;
    let r = length(vec2f(dot(to, fr.u_fires[21 * n + 1].xyz), dot(to, fr.u_fires[21 * n + 2].xyz)));
    if (r > 1.35 * abs(A.w) + 900.0 + wide || (r > 1000.0 && dot(to, to) > 1.15 * r * r)) { continue; }
    burn |= 1u << u32(n);
  }
  return burn;
}

// What a square of four pixels tells of its land: the pixel that speaks for it, the lowest and the highest of them, whether any is an ice's water, the shallowest water
// of them, whether the sea reaches them all.
struct Lands4_ { p: vec2i, land: bool, low: f32, top: f32, icy: bool, shallow: f32, reached: bool }
// (One pixel of each square of four tells what its tile needs: the first that is land, so that a square half sky at a ridge is not left out. Land is marked 1; the
// coarsest pieces 1 and 128. And how low the lowest of the four lies: a sliver of sea in another of them, its tile told none, was coloured as land under water, some
// 200 pixels along a shore.)
fn fourOf_(at: vec2u) -> Lands4_ {
  var f = Lands4_(vec2i(at), false, 1e9, -1e9, false, 1e9, true);
  for (var k = 0u; k < 4u; k++) {
    let c = at + vec2u(k & 1u, k >> 1u);
    if (all(c < textureDimensions(marks)) && (textureLoad(marks, vec2i(c), 0).x & 3u) == 1u) {
      f.p = select(vec2i(c), f.p, f.land);
      f.land = true;
      let two = textureLoad(u_g, vec2i(c), 1, 0);
      f.low = min(f.low, bitcast<f32>(two.x));
      f.top = max(f.top, bitcast<f32>(two.x));
      let its = waterFrom(two.y);
      f.icy = f.icy || its.x < ICE_FROM_;
      f.shallow = min(f.shallow, its.x);
      f.reached = f.reached && its.w >= -0.5;
    }
  }
  return f;
}

@compute @workgroup_size(4, 4)
fn tiles_(@builtin(global_invocation_id) square: vec3u, @builtin(workgroup_id) tile: vec3u, @builtin(local_invocation_index) i: u32, @builtin(local_invocation_id) in_: vec3u) {
  let at = 2u * square;
  let four = fourOf_(at.xy);
  let p = four.p;
  iceSquare_(at.xy, i, four.icy && waterKept());
  if (four.land) {
    let a = textureLoad(u_g, p, 0, 0);
    let q = bitcast<vec3f>(a.xyz);
    let high = bitcast<f32>(textureLoad(u_g, p, 1, 0).x);
    var mine = LAND;
    // (The same as the colour's own test, a little wider, for the square's other pixels: `home`'s 210 km along the ground, `px`'s 300 m, the sea's level.)
    let wide = bitcast<f32>(a.w);
    let way = normalize(fr.u_up + q / world_.R_);
    let far = distance(way, fr.u_origin[1]) * world_.R_ > 205000.0;
    // (And wherever a page baked for afar holds any of it, by the pages' own measure of a pixel: they begin to come in, little by little, at the view's rim
    // from 100 km up before the land's measure passes 250 m, and tiles without them beside tiles with them cut the land into squares, ticket 87.)
    var page: Page_;
    let held = bakedGround(way, &page);
    if (far || held > 0.0 || 0.7 * wide > 250.0 || four.low < fr.u_land.x + 0.51 + wide) { mine |= PLANET; }
    // (As near as its ground's textures reach, and a pixel's width more: from its land, so high over the ball it is told on. Without that, land far under
    // or over the gate's was never near, and black round the eye, where the far land's colours leave the near ground's to it.)
    // (No more than as far again: a pixel at the horizon is kilometres wide, and tiles of it drawn as near, whose program sums the far air in few steps, stood
    // out as notches of sky.)
    if (distance(q + high * way, fr.u_lift) < fr.u_nearTo + min(2.0 * wide, fr.u_nearTo)) { mine |= NEAR; }
    if (distance(q + high * way, fr.u_lift) < 1.3 * fr.u_nearGround.y + min(2.0 * wide, fr.u_nearGround.y)) { mine |= FEET; }
    // (Open sea: so far under it that no shore, bank or reef comes out within the pixel; the map read for it, not its pages from afar, which hold coasts and all
    // (`bakedGround`: none for a pixel under a point of the finest, narrowest at the cube's corners). None where a lamp falls on it, nor with the eye under it.)
    let deep = waterFrom(textureLoad(u_g, p, 1, 0).y);
    // (On the chart: x, z, then how high.)
    let at_ = vec3f(fr.u_eyeAt.xz + (q * fr.u_eyeFrame).xz, high);
    let lamps = (torch_.torchAt_.w > 0.0 && distance(q + high * way, fr.u_lift) < torch_.torchTo_.w + wide) || (gate_.gateOn_.x >= 0.5 && length(at_) < 110.0 + wide) ||
      (gate_.lampsBy_.w > 0.5 && all(abs((at_.xy - gate_.lampsBy_.xy) * gate_.lampsBy_.z - 12.0) < vec2f(12.0 + wide * gate_.lampsBy_.z)));
    let plain = fr.u_globe.w >= 1.5 && fr.u_globe.w < 8.0 && fr.u_albedo == 0.0 && fr.u_tintLevels <= 0.0;
    // (Near, where the land's own points alone tell how deep it lies (openSea.wgsl `floorWhole_`, and less, for the square's other pixels), from where no land shows
    // through its coast (fromHigh.wgsl `shoreWide`: at the most 0.2 m and a twentieth of a pixel), every pixel of the square asked: a bank under less than 3 m was
    // painted with all its land, then the sea, 31 frames a second over one for 76. No farther: its map and its relief have land there here and there, cut in squares.)
    // (From as deep as a pixel beside it is the sea's floor whole, farPages.wgsl `seaFrom_`: by another number its tiles' edges were seen, in steps along every shore.)
    sunkRead_(a.w);
    let bank = four.reached && four.shallow >= max(seaFrom_() + 0.01, 0.2 + 0.05 * wide) && four.top < fr.u_land.x + 0.4 && gate_.lavaOn_.x <= 0.0 && distance(q + high * way, fr.u_lift) + 2.0 * wide < 490.0;
    let sea = waterKept() && !drowned() && !lamps && ((deep.w >= -0.5 && deep.x > 3.0 + 0.2 * wide && high < fr.u_land.x + 0.4) || bank);
    // (Or held whole by its pages baked for afar, at this pixel and at the tile's corner on its side, so that no edge of a page crosses it unseen.)
    if (!(plain && (sea || (held >= 0.9995 && pagesHold(wayAt(at.xy + select(vec2u(1u), vec2u(0u), in_.xy < vec2u(2u)))))))) { mine |= OTHER; }
    // (An ice's water is told more than 60 m under it, the more the barer: world/rules/glaciers.wgsl iceTold_.)
    // (A lake's stands over the sea's level, or under it: the sea's ice is not seen into.)
    if (waterKept() && 0.7 * wide < 0.12 && deep.x < -60.02) { mine |= ICE; }
    if (waterKept() && deep.x > 0.0 && abs(high - fr.u_land.x) > 1.0 && mayFreeze_(p, high)) { mine |= LAKE; }
    // (As a pixel tells it, a little wider: rockWalls.wgsl `rockForm_` by its points, `rockWall_` by its slope.)
    // (One in two of them asked, and only as near as its paint is dear: from farther most of it is lost in a pixel. What is missed is painted as it is lit.)
    if (((in_.x + in_.y) & 1u) == 0u && 0.7 * wide <= 1.3) {
      let form = formOf_(textureLoad(u_g, p, 1, 0).zw);
      let own = textureLoad(u_onceN, p, 0).x;
      let up = octTo(select(textureLoad(u_g, p, 3, 0).x, own, own != 0u));
      if (form.x - form.y > 0.1 || form.y > 0.3 || length(up.xz) > 1.1 * up.y) { mine |= ROCK; }
    }
    let burn = firesBy_(q, wide);
    if (burn != 0u) { mine |= FIRES; }
    atomicOr(&needs, mine);
    atomicOr(&fires, burn);
  }
  workgroupBarrier();
  let all_ = atomicLoad(&needs);
  // (Seen into: the cracks its pixels may meet, looked for once for them all, its cells shared out.)
  let into = (all_ & (NEAR | FIRES | LAKE | ICE)) == (NEAR | ICE);
  var ice: IceTile_;
  if (into) {
    ice = iceTile_();
    for (var n = i; n < CELLS && ice.any_; n += 16u) { cells[n] = iceAsked_(ice, n); }
  }
  workgroupBarrier();
  if (i != 0u) { return; }
  if (into) { iceFound_(ice, tile.y * ((textureDimensions(marks).x + 7u) / 8u) + tile.x); }
  if ((all_ & LAND) == 0u) { return; }
  var kind = all_ & 7u;
  if ((all_ & OTHER) == 0u) {
    kind = SEA;
  } else if ((all_ & (NEAR | FIRES | LAKE)) == (NEAR | LAKE)) {
    kind = FROZEN;
  } else if ((all_ & (NEAR | FIRES | ICE)) == (NEAR | ICE)) {
    kind = INTO;
  } else if ((all_ & (NEAR | FIRES | FEET)) == NEAR) {
    kind = PAST + (all_ & PLANET);
  }
  burning[tile.y * ((textureDimensions(marks).x + 7u) / 8u) + tile.x] = atomicLoad(&fires);
  if ((all_ & (ROCK | NEAR | FIRES)) == (ROCK | NEAR)) {
    let w = atomicAdd(&drawn[WALLS].many, 1u);
    tiles[WALLS * (arrayLength(&tiles) / 14u) + w] = vec2u(tile.x | (tile.y << 16u), 0u);
  }
  let n = atomicAdd(&drawn[kind].many, 1u);
  tiles[kind * (arrayLength(&tiles) / 14u) + n] = vec2u(tile.x | (tile.y << 16u), atomicLoad(&fires));
}
