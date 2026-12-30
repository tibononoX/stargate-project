//! uses: jumper_lit, made/flora, metal, noised, ship, ship_aged, wear

// What a ship bears of the places it stood in (the owner, 2026-12-29: "sand worn ships, icy ones iced ships, jungle one with moss marks"): a green film, moss, dust or sand, rime, snow, on the
// outside of its hull alone; told by desk/src/ships_worn.rs. It lies as the ship stood, in the ship's own frame: banked, its snow stays where it fell.
var<private> shipGrains_: WearGrains_;
var<private> shipBears_: f32 = 0.0;
// (Its noise worked out at one place for whichever part of the hull a pixel is: it is most of the cost, and of the program's text.)
fn wearsShip_(px: f32) {
  shipBears_ = shp.u_worn[0].w + shp.u_worn[1].w + shp.u_worn[2].w + shp.u_worn[3].x + shp.u_worn[3].y + dot(shp.u_scars, vec4f(1.0));
  if (shipBears_ > 0.0) {
    let n: vec3f = normalize(v_normal);
    let v: vec3f = normalize(shp.u_shipEye - v_world);
    let c: f32 = dot(v, n);
    shipGrains_ = wearGrains_(v_at + shp.u_worn[3].w, (v - n * c) / max(c, 0.35), px, shp.u_worn[0].w + shp.u_worn[2].w + shp.u_scars.z > 0.0);
  }
}
// `n`: the way out of it, in the ship's frame; `hollow`: how shut in it is; `takes`: how much of it all it takes.
fn wornShip_(c: vec3f, n: vec3f, hollow: f32, takes: f32, px: f32) -> Wears_ {
  if (shipBears_ <= 0.0) {
    return Wears_(c, 0.0, vec3f(0.0));
  }
  // (Under it all, what the ship keeps for good.)
  let old: Scars_ = scarred_(c, n, hollow, shipGrains_.big, shipGrains_.small, shipGrains_.runs, px);
  var w: Wears_ = Wears_(mix(c, old.colour, takes), old.dull * (1.0 - old.bare) * takes, vec3f(0.0));
  // (Smooth, its slopes let go of what falls on them long before a rough stone's would.)
  let up: f32 = n.y - 0.9 * max(n.y, 0.0) * (1.0 - max(n.y, 0.0));
  let over: f32 = max(v_hull.y, 0.0);
  let l: Lies_ = Lies_(shp.u_worn[0], shp.u_worn[1], shp.u_worn[2], shp.u_worn[3]);
  let p: WearAt_ = WearAt_(up, dot(n, wearSide_(l.cold.w)), hollow, 1.0 - smoothstep(0.2, 3.5, over), takes, wearSoft_(px));
  if (l.film.w + l.moss.w > 0.0) {
    // (No plant climbs it: its moss holds by itself.)
    w = wearGreen_(w, l, shipGrains_, p, 0.6 * hollow + 0.2 * max(up, 0.0) + 0.2 * p.low + 0.14 * p.side, l.film.w);
  }
  if (l.dust.w > 0.0) {
    w = wearDust_(w, l, shipGrains_, p, smoothstep(0.1, 0.85, n.y), over, 0.44);
  }
  if (l.cold.x + l.cold.y > 0.0) {
    w = wearCold_(w, l, shipGrains_, p);
  }
  return w;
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
