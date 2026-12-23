//! uses: bound, world

// The land's window sorted by tiles of eight pixels, each told what its colour needs: whether any of it is as the planet is from afar or is its sea, and
// which volcanoes reach it; and whether any of it is near, where the ground has its textures.

@group(3) @binding(30) var marks: texture_2d<u32>;

// A tile's place, its x then its y by 65536, and its volcanoes, a bit each: a list for each kind, one after another.
@group(3) @binding(33) var<storage, read_write> tiles: array<vec2u>;
// How each kind's squares are drawn: their four corners, so many of them.
struct Drawn { corners: u32, many: atomic<u32>, first: u32, from_: u32 }
@group(3) @binding(34) var<storage, read_write> drawn: array<Drawn, 8>;
// Each tile's volcanoes, by its place in the window.
@group(3) @binding(36) var<storage, read_write> burning: array<u32>;

const PLANET = 1u;
const FIRES = 2u;
const NEAR = 4u;
const LAND = 8u;

var<workgroup> needs: atomic<u32>;
var<workgroup> fires: atomic<u32>;

@compute @workgroup_size(4, 4)
fn tiles_(@builtin(global_invocation_id) square: vec3u, @builtin(workgroup_id) tile: vec3u, @builtin(local_invocation_index) i: u32) {
  // (One pixel of each square of four tells what its tile needs: the first that is land, so that a square half sky at a ridge is not left out. Land is
  // marked 1; the coarsest pieces 1 and 128.)
  let at = 2u * square;
  var p = vec2i(at.xy);
  var land = false;
  for (var k = 0u; k < 4u && !land; k++) {
    let c = at.xy + vec2u(k & 1u, k >> 1u);
    if (all(c < textureDimensions(marks)) && (textureLoad(marks, vec2i(c), 0).x & 3u) == 1u) {
      p = vec2i(c);
      land = true;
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
    if (far || 0.7 * wide > 250.0 || high < fr.u_land.x + 0.51 + wide) { mine |= PLANET; }
    // (As near as its ground's textures reach, and a pixel's width more: from its land, so high over the ball it is told on. Without that, land far under
    // or over the gate's was never near, and black round the eye, where the far land's colours leave the near ground's to it.)
    // (No more than as far again: a pixel at the horizon is kilometres wide, and tiles of it drawn as near, whose program sums the far air in few steps, stood
    // out as notches of sky.)
    if (distance(q + high * way, fr.u_lift) < fr.u_nearTo + min(2.0 * wide, fr.u_nearTo)) { mine |= NEAR; }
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
  let kind = all_ & 7u;
  burning[tile.y * ((textureDimensions(marks).x + 7u) / 8u) + tile.x] = atomicLoad(&fires);
  let n = atomicAdd(&drawn[kind].many, 1u);
  tiles[kind * (arrayLength(&tiles) / 8u) + n] = vec2u(tile.x | (tile.y << 16u), atomicLoad(&fires));
}
