//! uses: falls, falls/ship, made/flora, metal, ship, teltak_room

// The light that falls on who stands in the Tel'tak's rooms (docs/TELTAK_PLAN.md, T5), at `at` on the chart, facing `n` there: its lamps' (`lamp`), and of the day what its windshield
// and its open hatch let in, as on its walls (`teltak_lit`, `roomed_`), the sun's where it falls in (`hills`: no hill's shade), wherever it flies.
fn fallsTeltak_(at: vec3f, n: vec3f, hills: f32, lamp: ptr<function, vec3f>) -> Falls_ {
  let turn: mat3x3f = mat3x3f(shp.u_park[0].xyz, shp.u_park[1].xyz, shp.u_park[2].xyz);
  let p: vec3f = (at - shp.u_park[3].xyz) * turn - vec3f(0.0, shp.u_lift, 0.0);
  let its: vec3f = n * turn;
  // (Straight from them and off the walls; what a polished face would give back is none of it.)
  let room: RoomLit_ = roomLit_(p, its, its, 1.0, shp.u_power.yx);
  let golden: vec3f = golden_(p) * max(dot(its, normalize(GOLDEN_ - p)), 0.0);
  let console: vec3f = emberFalls_(p, its) + rose_(p, its) + orbFalls_(p, its) * hoodOpen_();
  *lamp = (room.falls + room.round_ + dimmed_(podFalls_(p, its)) * grouped_(3) + golden * grouped_(0) + console * grouped_(1)) * 318.3098861837907 * shp.u_cd;
  let by: f32 = shp.u_door * select(dayIn_(p, its, HATCH_), 0.0, p.z < HOLD_);
  let day: f32 = min(dayIn_(p, its, WINDOW_) + by, 1.0);
  let l: Falls_ = fallsShip_();
  return Falls_(turn * l.to, l.direct * (sunny_ship(p + 0.014 * its, its) * shipOpen_(p, at, hills)), dayOf_(l.ambient) * day, dayOf_(l.ground) * day);
}
