//! uses: apart, beds, bound, made/blocks, made/inputs, piece, ranAt, seaWaves, topped, world

// The water's top near the eye, moved by its own waves (docs/rust-plan/28-water, WA6; draw/src/waters.rs): seven squares one round the other, each with edges twice as long, on a net that
// stays where it is as the eye goes. A ring's last corners slide onto the next one's net, so that no edge opens between them; a wave under four edges long there is not moved, only lit.
const SIDE_: i32 = 48;
// How far a crest keeps from the eye: under it by so much, m, and by so much less a metre past the first two.
const KEEPS_: f32 = 0.25;

@vertex
fn corners(@builtin(vertex_index) n: u32, @builtin(instance_index) ring: u32) -> Topped {
  let edge: f32 = max(seaTold_.storm.w, 0.25) * exp2(f32(ring));
  let cell: vec2i = vec2i(vec2u(n % u32(2 * SIDE_ + 1), n / u32(2 * SIDE_ + 1))) - SIDE_;
  let eye: vec2f = fr.u_eyeAt.xz;
  let middle: vec2f = floor(eye / (2.0 * edge) + 0.5) * 2.0 * edge - eye;
  var at: vec2f = middle + vec2f(cell) * edge;
  // (On the next one's net from 46 edges off: its own edge is 47 to 49 off.)
  let far: f32 = max(abs(at.x), abs(at.y)) / edge;
  at -= vec2f(cell & vec2i(1)) * edge * smoothstep(34.0, 46.0, far);
  let bed: Bed_ = bedAt_(at);
  // (Where nothing is known of it, none of it is in view: level.)
  var rel: vec3f = vec3f(at.x, select(-eyeOver_(), bed.top, bed.is_), at.y);
  var lift: f32 = 0.0;
  let ran: Ran_ = ranAt_(at);
  if (bed.is_ && bed.sunk > 0.0 && (bed.here > 0.0 || ran.keep < 1.0) && rel.y < 0.0) {
    let off: f32 = max(abs(at.x), abs(at.y));
    let lake: f32 = select(0.0, 1.0, abs(rel.y + eyeOver_()) > 0.5);
    // (Near the eye the long ones by what is simulated, as much as it has of them, the short ones on it: ran.wgsl. Dry ground lies over it by a hand: the water's edge is the pixel's to find.)
    let fine: f32 = max(off / f32(SIDE_ / 2), edge);
    var moved: vec3f;
    if (ran.is_) {
      let deep: f32 = max(mix(ran.deep, bed.here, ran.keep), 0.0);
      moved = ran.keep * waveMovedOf_(at, fine, lake, deep, vec2i(0, 2)) + waveMovedOf_(at, fine, lake, deep, vec2i(2, 4));
      moved.y += ran.high - 0.3 * (1.0 - smoothstep(0.0, 0.02, deep));
      moved *= bed.sunk;
    } else {
      moved = bed.sunk * waveMoved_(at, fine, lake, bed.here);
    }
    lift = min(moved.y, max(-KEEPS_ + max(length(at) - 2.0, 0.0) - rel.y, 0.0));
    rel += vec3f(moved.x, lift, moved.z);
  }
  return Topped(placed(dr.u_see * vec4f(rel, 1.0)), rel, vec3f(at, lift));
}
// How high the eye is over its sea's level, m.
fn eyeOver_() -> f32 { return fr.u_eyeAt.y - fr.u_land.x; }
