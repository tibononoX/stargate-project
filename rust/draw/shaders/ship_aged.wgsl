//! uses: falls/ship, made/flora, noised, ship, ship_scratches, soft

// The marks a ship keeps for good (the owner, 2026-12-29: "see it as wear & tear, so ships carry marks of their time"): `u_scars`, its paint faded, its edges rubbed bare, the stains water left, the
// scratches of what it struck, each 0 to 1 (world/src/moment/ship_aged.rs).
// Made anew on 2026-12-30 (the owner: "redo the hull's scratches, edges and stains on both ships"), after photographs of worn painted metal: fine scuffs in patches, along the way it flies, a few deep
// ones to the metal; edges bare in ragged lobes, chips broken off beside them; stains straight down in many thin runs.

// How far a pixel is from its plate's edge, m; told by what draws the plate.
var<private> gapShip_: f32 = 1.0;
fn rubsAt_(gap: f32) { gapShip_ = min(gapShip_, abs(gap)); }

// Its scratches, each set all but one way: `ways` is half a turn, so that a set's `k` is its angle to the way it flies.
const SCUFFS_A_: LineSet_ = LineSet_(3.14159265, 0.0030, 0.10, 0.0008, 0.012, 0.03, 0.3, 5000);
const SCUFFS_B_: LineSet_ = LineSet_(3.14159265, 0.0050, 0.20, 0.0014, 0.012, 0.03, 0.3, 5100);
const SCUFFS_C_: LineSet_ = LineSet_(3.14159265, 0.0105, 0.42, 0.0022, 0.012, 0.03, 0.3, 5200);
// (These run every way, and are looked for only where they would shine.)
const SHINES_: LineSet_ = LineSet_(13.0, 0.0050, 0.08, 0.0003, 0.0045, 0.03, 0.3, 5300);
const CUTS_A_: LineSet_ = LineSet_(3.14159265, 0.075, 0.55, 0.004, 0.03, 0.012, 0.3, 5500);
const CUTS_B_: LineSet_ = LineSet_(3.14159265, 0.17, 0.30, 0.0026, 0.03, 0.012, 0.3, 5600);
const CUTS_C_: LineSet_ = LineSet_(3.14159265, 0.12, 0.40, 0.0032, 0.03, 0.012, 0.3, 5700);

// How much of the paint is scuffed pale; how much is cut to the metal; what they send of the light.
struct Scratched_ {
  pale: f32,
  cut: f32,
  lit: f32,
}
fn scuffed_(was: Scratched_, s: LineSet_, p: vec2f, h: vec2f, turn: f32, share: f32, pale: f32, px: f32) -> Scratched_ {
  let l: OneLine_ = strand_(s, p, h, turn, min(share, 0.5), px);
  return Scratched_(max(was.pale, pale * l.much), was.cut, was.lit + l.lit);
}
fn cutIn_(was: Scratched_, s: LineSet_, p: vec2f, h: vec2f, turn: f32, share: f32, px: f32) -> Scratched_ {
  let l: OneLine_ = strand_(s, p, h, turn, min(share, 0.5), px);
  return Scratched_(was.pale, max(was.cut, l.much), was.lit + 1.2 * l.lit);
}
// `p`: a place on the hull, the way it flies first; `h`: along it, the way to the eye and the way to the light, added; `much`: how scratched it is; `rub`: how much of the fine ones there is here.
fn hullScratches_(p: vec2f, h: vec2f, much: f32, rub: f32, px: f32) -> Scratched_ {
  var s: Scratched_ = Scratched_(0.0, 0.0, 0.0);
  if (px < 0.005 && rub > 0.0) {
    s = scuffed_(s, SCUFFS_A_, p, h, -0.03, 0.75 * much * rub, 0.45, px);
    s = scuffed_(s, SCUFFS_B_, p, h, 0.07, 0.6 * much * rub, 0.6, px);
    s = scuffed_(s, SCUFFS_C_, p, h, -0.12, 0.42 * much * rub, 0.8, px);
  }
  if (px < 0.0025) {
    let shines: f32 = fract(atan2(h.x, -h.y) / 3.14159265 + 1.0) * SHINES_.ways;
    let k: f32 = floor(shines);
    let one: OneLine_ = strand_(SHINES_, p, h, k, 0.45 * much * (0.2 + 0.8 * rub), px);
    let next: OneLine_ = strand_(SHINES_, p, h, select(k + 1.0, 0.0, k + 1.0 >= SHINES_.ways), 0.45 * much * (0.2 + 0.8 * rub), px);
    s.lit += 0.8 * mix(one.lit, next.lit, shines - k);
    s.pale = max(s.pale, 0.25 * mix(one.much, next.much, shines - k));
  }
  if (px < 0.014) {
    s = cutIn_(s, CUTS_A_, p, h, 0.04, 0.3 * much, px);
    s = cutIn_(s, CUTS_B_, p, h, 0.62, 0.16 * much, px);
    s = cutIn_(s, CUTS_C_, p, h, -0.33, 0.22 * much, px);
  }
  return s;
}
// How far a place is inside a chip in its paint, m (under nought: out of any): so far apart, a share of the cells with one; most small, a few as wide as they may be, their rims in lobes. None is ever cut
// by the edge of its cell.
fn chipIn_(p: vec2f, apart: f32, share: f32, own: i32) -> f32 {
  let cell: vec2f = floor(p / apart);
  let r: vec3f = roundWay_(vec3i(vec2i(cell), own));
  if (r.z < 1.0 - 2.0 * min(share, 0.5)) {
    return -1.0;
  }
  let m: f32 = fract(23.7 * r.z + 7.0);
  let d: vec2f = (p / apart - cell - 0.5 - 0.14 * r.xy) * apart * vec2f(1.0, 1.3 + 0.3 * r.x);
  let a: f32 = atan2(d.y, d.x);
  let wide: f32 = apart * (0.03 + 0.22 * m * m * m * m * m);
  return wide * (1.0 + 0.28 * sin(2.0 * a + 9.0 * r.x) + 0.18 * sin(3.0 * a + 7.0 * r.y) + 0.12 * sin(7.0 * a + 20.0 * r.x)) - length(d);
}
// How far a place is inside the metal laid bare, m. `much`: how rubbed the ship is; `flock`: how many chips there are here for themselves.
fn bareIn_(q: vec2f, much: f32, flock: f32, big: vec4f, small: vec3f, px: f32) -> f32 {
  let ragged: f32 = 0.0035 * (small.y - 0.5) + 0.0012 * (small.z - 0.5);
  var in_: f32 = -1.0;
  if (gapShip_ < 0.05) {
    in_ = 0.0008 + much * (0.022 * smoothstep(0.52, 1.0, 0.55 * big.w + 0.45 * big.z) * smoothstep(0.3, 0.9, small.x) + 0.004 * (small.x - 0.35)) + ragged - gapShip_;
  }
  let beside: f32 = exp(-gapShip_ / 0.03);
  if (px < 0.012) {
    in_ = max(in_, chipIn_(q + vec2f(0.0, 0.3), 0.037, much * (0.38 * beside + 0.15 * flock), 62) + 0.8 * ragged);
  }
  if (px < 0.005) {
    in_ = max(in_, chipIn_(q + vec2f(0.4, 0.0), 0.013, much * (0.42 * beside + 0.12 * flock * flock), 61) + 0.5 * ragged);
  }
  if (px < 0.002) {
    in_ = max(in_, chipIn_(q, 0.0048, much * (0.35 * beside + 0.12 * flock * flock * flock), 63) + 0.2 * ragged);
  }
  return in_;
}
// A place of its hull told on the plane it faces the most.
fn facing_(p: vec3f, n: vec3f) -> vec2f {
  let a: vec3f = abs(n);
  if (a.y > a.x && a.y > a.z) { return p.zx; }
  return select(p.xy, p.zy, a.x > a.z);
}
// What a way is along that plane for what runs on the hull itself, leaning as it does.
fn acrossHull_(h: vec3f, n: vec3f) -> vec2f {
  let a: vec3f = abs(n);
  if (a.y > a.x && a.y > a.z) { return h.zx - n.zx * (h.y / n.y); }
  if (a.x > a.z) { return h.zy - n.zy * (h.x / n.x); }
  return h.xy - n.xy * (h.z / n.z);
}
struct Scars_ {
  colour: vec3f,
  // How dull it has become, how bare: 0 to 1.
  dull: f32,
  bare: f32,
}
// `c`: its own paint; `n`: the way out; `hollow`: how shut in it is; `lies`, `big`, `small`, `runs`: the noise its place's marks lie by (ship_worn.wgsl).
fn scarred_(c: vec3f, n: vec3f, hollow: f32, big: vec4f, small: vec3f, runs: f32, px: f32) -> Scars_ {
  let s: vec4f = shp.u_scars;
  let light: f32 = dot(c, vec3f(0.3, 0.55, 0.15));
  let low: f32 = 1.0 - smoothstep(0.2, 2.6, max(v_hull.y, 0.0));
  // Faded: paler and greyer where the day falls, more here than there.
  let faded: f32 = s.x * (0.35 + 0.65 * max(n.y, 0.0)) * smoothstep(0.1, 0.75, 0.55 * big.y + 0.4 * (1.0 - big.z) + 0.05 * small.x);
  var d: vec3f = mix(c, vec3f(1.03, 1.0, 0.94) * (1.22 * light + 0.03), 0.6 * faded);
  // Stained: brown and dark in its seams, down from them in many thin runs, along its foot.
  var thin: f32 = 0.5;
  // (Only where some of it would show; read on a slant to the hull, or the same runs come back along it.)
  let foot: f32 = 0.4 * low * smoothstep(0.35, 0.8, big.z);
  if (s.z > 0.0 && px < 0.02 && runs + foot > 0.0) {
    let finer: f32 = softNoise_(vec3f(25.6 * v_at.x - 8.5 * v_at.z, 0.5 * v_at.y, 25.6 * v_at.z + 8.5 * v_at.x), 27.0 * px).w;
    let finest: f32 = softNoise_(vec3f(83.0 * v_at.z - 29.0 * v_at.x, 1.1 * v_at.y + 7.0, 83.0 * v_at.x + 29.0 * v_at.z), 88.0 * px).w;
    thin = mix(0.55 * smoothstep(0.42, 0.7, finer) + mix(0.25, 0.6 * smoothstep(0.48, 0.74, finest), smoothstep(0.006, 0.002, px)), 0.5, smoothstep(0.008, 0.02, px));
  }
  let stain: f32 = s.z * clamp(1.5 * runs * thin * (1.0 - abs(n.y)) + 0.55 * hollow * (0.6 + 0.8 * small.x) + foot * (0.4 + 1.2 * thin), 0.0, 1.0);
  d *= mix(vec3f(1.0), vec3f(0.56, 0.47, 0.37), 0.8 * stain);
  let q: vec2f = facing_(v_at, n);
  let ahead: f32 = max(n.z, 0.0);
  // Rubbed and chipped: bare in lobes along its edges, in chips beside them, and in flocks of them low down and on what goes first through the air.
  let metal_: vec3f = mix(1.55 * c + 0.03, vec3f(0.56, 0.51, 0.41), 0.5);
  let flock: f32 = smoothstep(0.5, 0.9, 0.6 * big.z + 0.4 * big.w) * (0.45 + 0.35 * low + 0.6 * ahead);
  let in_: f32 = bareIn_(q, s.y, flock, big, small, px);
  let soft: f32 = max(0.5 * px, 0.0002);
  let there: f32 = 1.0 - smoothstep(0.3, 0.8, hollow);
  let bare: f32 = smoothstep(-soft, soft, in_) * there;
  // (The paint is as thick as it is: a pale lip along what is broken off an edge, a thin shade within; round a chip's own they were rings.)
  let lip: f32 = 0.35 * smoothstep(0.03, 0.015, gapShip_) * smoothstep(-0.0009, -0.0003, in_) * (1.0 - bare) * there * min(1.0, 0.0008 / px);
  d = mix(d, vec3f(0.52, 0.49, 0.42), lip);
  d = mix(d, metal_ * (0.78 + 0.3 * small.y + 0.15 * small.z), 0.92 * bare);
  d *= 1.0 - 0.3 * bare * smoothstep(0.0007, 0.0002, in_) * smoothstep(0.03, 0.015, gapShip_) * min(1.0, 0.0008 / px);
  // Scratched: scuffed along the way it flies, in patches; more low down and about its nose.
  var cut: f32 = 0.0;
  let much: f32 = s.w * clamp(0.75 + 0.25 * low + 0.25 * ahead, 0.0, 1.0);
  let rub: f32 = smoothstep(0.3, 0.75, 0.6 * big.z + 0.4 * big.w);
  // (What is too fine to be seen one by one: a patch of them is paler, from afar too.)
  d = mix(d, 1.3 * d + 0.03, 0.4 * much * rub * (1.0 - bare));
  if (much > 0.0 && px < 0.014) {
    // (Never quite straight, by the widest noise there is: by a finer one they were worms.)
    let p: vec2f = q + 0.06 * (big.xy - 0.5);
    let to: vec3f = fallsShip_().to;
    let l: Scratched_ = hullScratches_(p, acrossHull_(normalize(shp.u_shipEye - v_world) + to, n), much, rub, px);
    d = mix(d, 1.6 * d + 0.05, 0.8 * l.pale * (1.0 - bare));
    d = mix(d, metal_, 0.85 * l.cut);
    // (Dull but where they catch the light: the owner, 2026-12-29: "a scratch should be visible under specific light".)
    d += metal_ * 1.6 * min(l.lit, 1.5) * sunShip_ * step(0.0, dot(n, to));
    cut = l.cut;
  }
  return Scars_(d, 0.5 * faded + 0.4 * stain, max(0.92 * bare, cut));
}
