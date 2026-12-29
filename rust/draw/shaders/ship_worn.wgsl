//! uses: made/flora, noised, ship, wear

// What a ship bears of the places it stood in (the owner, 2026-12-29: "sand worn ships, icy ones iced ships, jungle one with moss marks"): the gate's own paint (wear.wgsl), on the outside of
// its hull alone; told by desk/src/ships_worn.rs. It lies as the ship stood, in the ship's own frame: banked, its snow stays where it fell.
// (The noise worked out at one place, `wearsShip_`, for whichever part of the hull a pixel is: its six sizes are most of the cost, and of the program's text.)
var<private> shipGrains_: WearGrains_;
var<private> shipBears_: f32 = 0.0;
fn wearsShip_(px: f32) {
  shipBears_ = shp.u_worn[0].w + shp.u_worn[1].w + shp.u_worn[2].w + shp.u_worn[3].x + shp.u_worn[3].y;
  if (shipBears_ > 0.0) {
    let at: vec3f = v_at + shp.u_worn[3].w;
    shipGrains_ = wearGrains_(at, px);
    // (Its hull is wide and smooth: patches a metre wide were a camouflage on it. Fainter, and drawn down its sides in streaks, as the rain runs there.)
    let runs: f32 = roundNoise_(vec3f(2.3 * at.x + 0.7 * at.z, 0.24 * at.y, 2.3 * at.z - 0.7 * at.x)).w - 0.5;
    shipGrains_.lies = 0.5 + 0.55 * (shipGrains_.lies - 0.5) + 0.5 * runs;
    // (The wind drives the dust on to its sides, most of it low: without this its walls, which hold none, were clean in a desert.)
    shipGrains_.drifts = 0.22 + 0.2 * (1.0 - smoothstep(0.3, 3.5, v_hull.y));
  }
}
// `n`: the way out of it, in the ship's frame; `hollow`: how shut in it is; `takes`: how much of it all it takes.
fn wornShip_(c: vec3f, n: vec3f, hollow: f32, takes: f32, px: f32) -> Wears_ {
  if (shipBears_ <= 0.0) {
    return Wears_(c, 0.0, vec3f(0.0));
  }
  // (Smooth, its slopes let go of what falls on them long before a rough stone's would.)
  let up: f32 = n.y - 0.9 * max(n.y, 0.0) * (1.0 - max(n.y, 0.0));
  let over: f32 = max(v_hull.y, 0.0);
  // (No plant climbs it: its moss holds by itself, in patches, more on what faces the sky and low down.)
  let holds: f32 = 0.38 + 0.2 * max(n.y, 0.0) + 0.2 * (1.0 - smoothstep(0.2, 3.5, over));
  let mossy: f32 = shp.u_worn[1].w * clamp(holds + 1.5 * (shipGrains_.lies - 0.5), 0.0, 1.0);
  return wearsBy_(Lies_(shp.u_worn[0], shp.u_worn[1], shp.u_worn[2], shp.u_worn[3]), shipGrains_, c, up, hollow, over, mossy, takes, px);
}
// The jumper's paint with that on it, lit; `was`: its colour before its seams and its walls' feet were darkened, which tells how shut in it is there.
fn paintWorn_(was: vec3f, c: vec3f, n: vec3f, sheen: f32, takes: f32) -> vec3f {
  if (shipBears_ <= 0.0 || takes <= 0.0) {
    return paint_ship(c, n, sheen);
  }
  let grey: vec3f = vec3f(0.3, 0.55, 0.15);
  let hollow: f32 = clamp(1.7 * (1.0 - dot(c, grey) / max(dot(was, grey), 0.01)), 0.0, 1.0);
  let w: Wears_ = wornShip_(c, n, hollow, takes, pixel());
  return paint_ship(w.colour, metalOut_(n, w.slope), sheen * (1.0 - w.over));
}
