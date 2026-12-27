//! uses: falls, metal, ship, teltak

// The light that falls on who stands in the Tel'tak's rooms (docs/TELTAK_PLAN.md, T5), at `at` on the chart, facing `n` there: its lamps' (`lamp`), and of the day what its windshield
// and its open hatch let in, as on its walls (made/pass_ship `teltakIn_`). The sun's is stopped by its hull as any shade is, by the sun's near map.
fn fallsTeltak_(at: vec3f, n: vec3f, lamp: ptr<function, vec3f>) -> Falls_ {
  let turn: mat3x3f = mat3x3f(shp.u_park[0].xyz, shp.u_park[1].xyz, shp.u_park[2].xyz);
  let p: vec3f = (at - shp.u_park[3].xyz) * turn - vec3f(0.0, shp.u_lift, 0.0);
  let its: vec3f = n * turn;
  *lamp = roomLit_(p, its, -its, shp.u_power.yx).falls * 318.3098861837907 * shp.u_cd;
  let by: f32 = shp.u_door * select(dayIn_(p, its, vec3f(-2.86, 3.03, 2.94), 2.9), 0.0, p.z < 0.198);
  let day: f32 = min(dayIn_(p, its, vec3f(0.0, 4.88, 9.79), 2.2) + by, 1.0);
  let l: Falls_ = fallsHere_();
  return Falls_(l.to, l.direct, l.ambient * day, l.ground * day);
}
