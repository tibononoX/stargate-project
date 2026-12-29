//! uses: falls/ship, made/flora, ship

// A thin polished line, so far from its middle, m.
fn arris_(off: f32, px: f32) -> f32 {
  let half_: f32 = 0.0013;
  return smoothstep(half_ + 0.6 * px, half_ - 0.6 * px, abs(off)) * min(1.0, 2.0 * half_ / px);
}
// The edge of a ship's thick windshield as one sees it in the glass itself (forms::jumper::windshield `edge`: told how far in from the outer face, how thick the pane is, m). Ground, and set in its frame: a
// dark green the day comes into by the outer face, less further in; what is out there given back in it, the more the flatter one looks along it; its two arrises, polished, thin lines of the sky. Further in
// than the pane is thick, the dark seal it is set in.
fn glassEdge_(c: vec3f, n_in: vec3f) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let n: vec3f = select(n_in, -n_in, dot(n_in, v) < 0.0);
  let f: Falls_ = fallsShip_();
  let in_: f32 = v_local_ship.x;
  let thick: f32 = v_local_ship.y;
  let px: f32 = max(fwidth(in_), 1e-5);
  let seal: f32 = smoothstep(-0.6 * px, 0.6 * px, in_ - thick);
  let all: vec3f = open__ship(n) + wideShip_(n) + besideShip_(n) + lamps_(n) + f.direct * max(dot(n, f.to), 0.0) * sunShip_;
  // (It comes through the glass from everywhere, mixed: little of the land's own colour is left in it.)
  let falls: vec3f = mix(vec3f(dot(all, vec3f(0.2126, 0.7152, 0.0722))), all, 0.25);
  let ground: vec3f = reflects(c) * falls * mix(0.16, 1.0, exp(-in_ / 0.016));
  let flat_: f32 = pow(1.0 - max(dot(n, v), 0.0), 3.0);
  let seen: vec3f = sky_ship(reflect(-v, n), 0.25) * vec3f(0.62, 0.86, 0.78);
  let line: f32 = max(arris_(in_ - 0.0013, px), 0.7 * arris_(in_ - thick + 0.0013, px));
  let glass: vec3f = ground + seen * mix(mix(0.04, 0.26, flat_) * mix(0.3, 1.0, exp(-in_ / 0.02)), 0.6, line);
  return seen__ship(mix(glass, reflects(vec3f(0.07)) * falls * 0.4, seal), 1.0);
}
