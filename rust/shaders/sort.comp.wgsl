// The land's window sorted by tiles of eight pixels, each told what its colour needs (docs/WEBGPU_PLAN.md section 4, item 1): whether any of it is coloured as
// the planet is from afar or is its sea (glTrial.ts `planet`), and which volcanoes reach it (fire.ts fireAt: the same test). Each kind is then coloured by
// a program with only that in it. Written by hand; after land.wgsl, in the same text.

@group(3) @binding(2) var u_g: texture_2d_array<u32>;
@group(3) @binding(30) var marks: texture_2d<u32>;

// A tile's place, its x then its y by 65536, and its volcanoes, a bit each: a list for each kind, one after another.
@group(3) @binding(33) var<storage, read_write> tiles: array<vec2u>;
// How many of each kind; then how each kind's program is started: 256 groups by as many rows as they need.
struct Counts { many: array<atomic<u32>, 4> }
struct Start { across: u32, rows: atomic<u32>, one: u32 }
@group(3) @binding(34) var<storage, read_write> counts: Counts;
@group(3) @binding(35) var<storage, read_write> starts: array<Start, 4>;
// Each tile's volcanoes, by its place in the window.
@group(3) @binding(36) var<storage, read_write> burning: array<u32>;

const PLANET = 1u;
const FIRES = 2u;
const LAND = 4u;

var<workgroup> needs: atomic<u32>;
var<workgroup> fires: atomic<u32>;

@compute @workgroup_size(4, 4)
fn cs(@builtin(global_invocation_id) square: vec3u, @builtin(workgroup_id) tile: vec3u, @builtin(local_invocation_index) i: u32) {
  // (One pixel of each square of four: a square is coloured whole here, or not at all.)
  let at = 2u * square;
  let p = vec2i(at.xy);
  // (Coloured here only where it crosses no edge: those squares are marked 2, glLandOnce.ts FS_CLASSIFY.)
  if (all(at.xy < textureDimensions(marks)) && textureLoad(marks, p, 0).x == 1u) {
    let a = textureLoad(u_g, p, 0, 0);
    let q = bitcast<vec3f>(a.xyz);
    let high = bitcast<f32>(textureLoad(u_g, p, 1, 0).x);
    var mine = LAND;
    // (The same as the colour's own test, a little wider, for the square's other pixels: `home`'s 210 km along the ground, `px`'s 300 m, the sea's level.)
    let wide = bitcast<f32>(a.w);
    let far = distance(normalize(fr.u_up + q / world_.R_), fr.u_origin[1]) * world_.R_ > 205000.0;
    if (far || 0.7 * wide > 250.0 || high < fr.u_land.x + 0.51 + wide) { mine |= PLANET; }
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
  let kind = all_ & 3u;
  burning[tile.y * ((textureDimensions(marks).x + 7u) / 8u) + tile.x] = atomicLoad(&fires);
  let n = atomicAdd(&counts.many[kind], 1u);
  if (n % 256u == 0u) { atomicAdd(&starts[kind].rows, 1u); }
  tiles[kind * (arrayLength(&tiles) / 4u) + n] = vec2u(tile.x | (tile.y << 16u), atomicLoad(&fires));
}
