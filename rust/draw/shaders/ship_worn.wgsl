//! uses: made/flora, ship, wear

// What a ship bears of the places it stood in (the owner, 2026-12-29: "sand worn ships, icy ones iced ships, jungle one with moss marks"): the gate's own paint (wear.wgsl), on the outside of
// its hull alone; told by desk/src/ships_worn.rs. It lies as the ship stood, in the ship's own frame: banked, its snow stays where it fell.
// (The noise worked out at one place, `wearsShip_`, for whichever part of the hull a pixel is: its six sizes are most of the cost, and of the program's text.)
var<private> shipGrains_: WearGrains_;
var<private> shipBears_: f32 = 0.0;
fn wearsShip_(px: f32) {
  shipBears_ = shp.u_worn[0].w + shp.u_worn[1].w + shp.u_worn[2].w + shp.u_worn[3].x + shp.u_worn[3].y;
  if (shipBears_ > 0.0) {
    shipGrains_ = wearGrains_(v_at + shp.u_worn[3].w, px);
  }
}
// `n`: the way out of it, in the ship's frame; `hollow`: how shut in it is; `takes`: how much of it all it takes.
fn wornShip_(c: vec3f, n: vec3f, hollow: f32, takes: f32, px: f32) -> Wears_ {
  if (shipBears_ <= 0.0) {
    return Wears_(c, 0.0, vec3f(0.0));
  }
  return wearsBy_(Lies_(shp.u_worn[0], shp.u_worn[1], shp.u_worn[2], shp.u_worn[3]), shipGrains_, c, n.y, hollow, max(v_hull.y, 0.0), 0.0, takes, px);
}
// The jumper's paint with that on it, lit; `was`: its colour before its seams and its walls' feet were darkened, which tells how shut in it is there.
fn paintWorn_(was: vec3f, c: vec3f, n: vec3f, sheen: f32) -> vec3f {
  if (shipBears_ <= 0.0) {
    return paint_ship(c, n, sheen);
  }
  let grey: vec3f = vec3f(0.3, 0.55, 0.15);
  let hollow: f32 = clamp(1.7 * (1.0 - dot(c, grey) / max(dot(was, grey), 0.01)), 0.0, 1.0);
  let w: Wears_ = wornShip_(c, n, hollow, 1.0, pixel());
  return paint_ship(w.colour, metalOut_(n, w.slope), sheen * (1.0 - w.over));
}
