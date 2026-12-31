//! uses: bound, farPages, kit, made/blocks, made/pieces, world

// The land's window sorted by tiles of eight pixels, each told what its colour needs: whether any of it is as the planet is from afar or is its sea, and
// which volcanoes reach it; and whether any of it is near, where the ground has its textures.

@group(3) @binding(30) var marks: texture_2d<u32>;

// A tile's place, its x then its y by 65536, and its volcanoes, a bit each: a list for each kind, one after another.
@group(3) @binding(33) var<storage, read_write> tiles: array<vec2u>;
// How each kind's squares are drawn: their four corners, so many of them.
struct Drawn { corners: u32, many: atomic<u32>, first: u32, from_: u32 }
@group(3) @binding(34) var<storage, read_write> drawn: array<Drawn, 14>;
// Each tile's volcanoes, by its place in the window.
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

@compute @workgroup_size(4, 4)
fn tiles_(@builtin(global_invocation_id) square: vec3u, @builtin(workgroup_id) tile: vec3u, @builtin(local_invocation_index) i: u32, @builtin(local_invocation_id) in_: vec3u) {
  let local = in_.xy;
  // (One pixel of each square of four tells what its tile needs: the first that is land, so that a square half sky at a ridge is not left out. Land is
  // marked 1; the coarsest pieces 1 and 128. And how low the lowest of the four lies: a sliver of sea in another of them, its tile told none, was coloured
  // as land under water, some 200 pixels along a shore.)
  let at = 2u * square;
  var p = vec2i(at.xy);
  var land = false;
  var low = 1e9;
  for (var k = 0u; k < 4u; k++) {
    let c = at.xy + vec2u(k & 1u, k >> 1u);
    if (all(c < textureDimensions(marks)) && (textureLoad(marks, vec2i(c), 0).x & 3u) == 1u) {
      p = select(vec2i(c), p, land);
      land = true;
      low = min(low, bitcast<f32>(textureLoad(u_g, vec2i(c), 1, 0).x));
    }
  }
  if (land) {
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
    if (far || held > 0.0 || 0.7 * wide > 250.0 || low < fr.u_land.x + 0.51 + wide) { mine |= PLANET; }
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
    let sea = waterKept() && !drowned() && !lamps && deep.w >= -0.5 && deep.x > 3.0 + 0.2 * wide && high < fr.u_land.x + 0.4;
    // (Or held whole by its pages baked for afar, at this pixel and at the tile's corner on its side, so that no edge of a page crosses it unseen.)
    if (!(plain && (sea || (held >= 0.9995 && pagesHold(wayAt(at.xy + select(vec2u(1u), vec2u(0u), local < vec2u(2u)))))))) { mine |= OTHER; }
    // (An ice's water is told more than 60 m under it, the more the barer: world/rules/glaciers.wgsl iceTold_.)
    // (A lake's stands over the sea's level, or under it: the sea's ice is not seen into.)
    if (waterKept() && 0.7 * wide < 0.12 && deep.x < -60.02) { mine |= ICE; }
    if (waterKept() && deep.x > 0.0 && abs(high - fr.u_land.x) > 1.0 && mayFreeze_(p, high)) { mine |= LAKE; }
    // (As a pixel tells it, a little wider: rockWalls.wgsl `rockForm_` by its points, `rockWall_` by its slope.)
    // (One in two of them asked. What is missed is painted as it is lit.)
    // (And all ground past the rings, whose paint is kept as the walls' is (near_kept.wgsl): but the sea's, a deep lake's, and what the pages baked for afar hold.)
    let dry = !waterKept() || deep.x <= 0.0 || (deep.x < 3.0 && high > fr.u_land.x + 0.5);
    if (0.7 * wide > 1.3 && 0.7 * wide < 250.0 && held < 0.9995 && dry) { mine |= ROCK; }
    if (((in_.x + in_.y) & 1u) == 0u && 0.7 * wide <= 1.3) {
      let form = formOf_(textureLoad(u_g, p, 1, 0).zw);
      let own = textureLoad(u_onceN, p, 0).x;
      let up = octTo(select(textureLoad(u_g, p, 3, 0).x, own, own != 0u));
      if (form.x - form.y > 0.1 || form.y > 0.3 || length(up.xz) > 1.1 * up.y) { mine |= ROCK; }
    }
    var burn = 0u;
    for (var n = 0; n < fr.u_fireCount; n++) {
      let A = fr.u_fires[21 * n];
      let to = q - A.xyz;
      let r = length(vec2f(dot(to, fr.u_fires[21 * n + 1].xyz), dot(to, fr.u_fires[21 * n + 2].xyz)));
      if (r > 1.35 * abs(A.w) + 900.0 + wide || (r > 1000.0 && dot(to, to) > 1.15 * r * r)) { continue; }
      burn |= 1u << u32(n);
    }
    if (burn != 0u) { mine |= FIRES; }
    atomicOr(&needs, mine);
    atomicOr(&fires, burn);
  }
  workgroupBarrier();
  if (i != 0u) { return; }
  let all_ = atomicLoad(&needs);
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
