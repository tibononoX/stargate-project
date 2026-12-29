//! uses: made/flora, nooks, ship

// Where the jumper's own grids are (forms::jumper::nooks `FIELDS`, held to them by `forms/tests/nooks.rs`): its hull, all of it shut, the ground under it; its sides, its pods and its weapon bays out; its rooms.
const NOOKS_SHUT_: Nook_ = Nook_(vec3f(0.0, -0.37, -4.95), 0.045, vec3f(44.0, 72.0, 214.0), vec2f(0.0, 0.0));
const NOOKS_OUT_: Nook_ = Nook_(vec3f(0.855, -0.46, -4.95), 0.045, vec3f(62.0, 74.0, 160.0), vec2f(88.0, 0.0));
const NOOKS_CABIN_: Nook_ = Nook_(vec3f(-1.72, 0.04, -3.95), 0.04, vec3f(86.0, 66.0, 203.0), vec2f(0.0, 74.0));
// Aft of here its sides are by its pods, before it by its weapon bays, m (`PARTS_AT`; what follows is there too).
const PARTS_AT_: f32 = 0.75;
// How much of its rooms' lamps' light goes with it: more than the Tel'tak's (`NOOK_LAMPS_`), a quarter of what those overhead give being told as from all round (`lamps`).
const NOOK_CABIN_: f32 = 0.5;

// How far up a place of its hull is asked how much of the sky it sees, how far down how much of the ground: what is dark is what stands under something, the foot of a wall that hides nothing
// but the ground is not.
const UPWARD_: vec3f = vec3f(0.0, 0.7, 0.0);

// How much further out of its hull, shut, that is asked, m: over its slots and its seams, that are no deeper than a place or two of the grid and would show it, in smudges. (What is dark in them is in its paint.)
const OVER_SLOTS_: f32 = 0.0675;

// How open it is where a pixel of it is, to what comes from above; how much of the ground's light is left there; how open it is to that: worked out once for whichever part of it that is.
var<private> jumperNook_: vec3f = vec3f(1.0);
// The same of a face in one of its grids.
fn hullIn_(f: Nook_, p: vec3f, n: vec3f) -> vec3f {
  let by: By_ = nookBy_(f, p, n);
  return vec3f(nookTo_(by, n, n + UPWARD_), mix(1.0, by.ahead.w, by.told), nookTo_(by, n, n - UPWARD_));
}
// Its hull's, its two sides alike, between the two as far as what is by it is out.
fn sideNook_(p: vec3f, n: vec3f) -> vec3f {
  let side: vec3f = vec3f(select(-1.0, 1.0, p.x > 0.0), 1.0, 1.0);
  let q: vec3f = p * side;
  var all: vec3f = hullIn_(NOOKS_SHUT_, q + OVER_SLOTS_ * n * side, n * side);
  let out: f32 = smoothstep(0.0, 1.0, mix(shp.u_stood.z, shp.u_stood.w, smoothstep(PARTS_AT_ - 0.05, PARTS_AT_ + 0.05, q.z))) * smoothstep(0.95, 1.05, q.x);
  if (out > 0.0) {
    let there: vec3f = hullIn_(NOOKS_OUT_, q, n * side);
    all = vec3f(mix(all.x, there.x, out), all.y, mix(all.z, there.z, out));
  }
  return vec3f(all.x, mix(1.0, all.y, shp.u_stood.y), all.z);
}
// What it is for a material of its: its rooms', its ramp's, that is in them and out of them, its hull's; what is lit by itself has none.
fn jumperNooks_(mat: i32, n: vec3f) {
  let within: bool = mat == 4 || mat == 6 || mat == 10;
  let ramp: bool = mat >= 11 && mat <= 13;
  if (within || ramp) {
    let room: f32 = nookIn_(NOOKS_CABIN_, v_hull, n).x;
    jumperNook_ = vec3f(room, 1.0, room);
  }
  if (ramp) {
    jumperNook_ = mix(jumperNook_, sideNook_(v_hull, n), smoothstep(-0.06, 0.06, onRear(v_hull).z));
  }
  if (mat == 0 || mat == 2 || mat == 8 || (mat >= 14 && mat <= 16)) {
    jumperNook_ = sideNook_(v_hull, n);
  }
}
