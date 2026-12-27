//! uses: falls/ship, made/flora, metal, noised, teltak, teltak_room

// The light on the Tel'tak's surfaces (teltak.wgsl, teltak_room.wgsl), in and out: each as rough as it is and as much of a metal: what falls on it, and what it gives back of the lamps, of
// the star, of the sky and of the room round it.

// Its hull as the world lights it.
fn hullLit_(s: Skin_) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let f: Falls_ = fallsShip_();
  let c: vec3f = reflects(s.col);
  let f0: vec3f = mix(vec3f(0.045), min(1.5 * c, vec3f(1.0)), s.metal);
  let rough: f32 = rougher_(s.rough, s.n);
  let give: vec3f = mirrors_(f0, rough, clamp(dot(s.n, v), 0.03, 1.0));
  let falls: vec3f = (open__ship(s.n) + wideShip_(s.n) + besideShip_(s.n)) * s.open + f.direct * max(dot(s.n, f.to), 0.0) * sunShip_ * s.lit + lamps_(s.n);
  let shines: vec3f = f.direct * lobe_(s.n, v, f.to, max(rough, 0.24)) * sunShip_ * s.lit * f0 + sky_ship(reflect(-v, s.n), 1.0) * s.open * give;
  return seen__ship(c * (1.0 - 0.6 * s.metal) * falls + shines, 1.0);
}
// The same inside: its lamps' light, the day's through its windshield and its open hatch, the star's where it falls in.
fn roomed_(s: Skin_, n_in: vec3f, floor_: bool) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let c: vec3f = reflects(s.col);
  let f0: vec3f = mix(vec3f(select(0.045, 0.085, floor_)), min(1.5 * c, vec3f(1.0)), s.metal);
  let rough: f32 = rougher_(s.rough, s.n);
  let give: vec3f = mirrors_(f0, rough, clamp(dot(s.n, v), 0.03, 1.0));
  let open: f32 = s.open * roomOpen_(v_hull, n_in);
  let r: vec3f = reflect(-v, s.n);
  let hatch: f32 = select(shp.u_door, 0.0, v_hull.z < 0.198);
  let day: vec2f = vec2f(dayIn_(v_hull, s.n, vec3f(0.0, 4.97, 9.61), 3.4) + hatch * dayIn_(v_hull, s.n, vec3f(-2.86, 3.03, 2.94), 2.9), dayIn_(v_hull, r, vec3f(0.0, 4.97, 9.61), 3.4) + hatch * dayIn_(v_hull, r, vec3f(-2.86, 3.03, 2.94), 2.9));
  var back: f32 = min(day.y, 1.0);
  if (floor_) {
    // (Polished: the open hatch lies in it.)
    back = shp.u_door * hatchBack_(v_hull, r);
  }
  let nl: f32 = dot(s.n, fallsShip_().to);
  var sun: f32 = 0.0;
  if (nl > 0.0) {
    sun = sunny_ship(v_hull, n_in) * sunShip_ * s.lit;
  }
  let power: vec2f = shp.u_power.yx;
  let own: RoomLit_ = roomLit_(v_hull, s.n, v, rough, power);
  let lamp: f32 = 318.3098861837907 * shp.u_cd;
  let red: vec3f = emberFalls_(v_hull, s.n) * power.y;
  let falls: vec3f = open__ship(s.n) * min(day.x, 1.0) * open + fallsShip_().direct * sun * max(nl, 0.0) + (own.round_ * open + (own.falls + red) * s.lit) * lamp + lamps_(s.n);
  let shines: vec3f = (own.shines * s.lit * lamp + fallsShip_().direct * sun * lobe_(s.n, v, fallsShip_().to, max(rough, 0.24))) * f0;
  return seen__ship(c * (1.0 - 0.5 * s.metal) * falls + shines + give * open * (roomSeen_(v_hull, r, rough, power) * lamp + open__ship(r) * back), 1.0);
}
// A red ball: cloudy glass lit from within, brightest where one looks straight into it, its lamps' shine on it.
fn embers_(col: vec3f) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let p: vec3f = v_hull - ember_(v_hull);
  let n: vec3f = normalize(p);
  let into: f32 = clamp(dot(n, v), 0.0, 1.0);
  let cloud: f32 = smoothstep(0.32, 0.70, 0.65 * metalNoise_(p * 42.0 + 3.0).w + 0.35 * metalNoise_(p * 105.0 + 9.0).w);
  let c: vec3f = reflects(col) * mix(vec3f(1.0), vec3f(1.15, 3.2, 2.0), cloud * into);
  let glow: f32 = (0.22 + 1.05 * into * into) * mix(0.50, 1.35, cloud) * min(shp.u_power.x, 2.0);
  let own: RoomLit_ = roomLit_(v_hull, n, v, 0.20, shp.u_power.yx);
  return seen__ship(c * (0.15 * open__ship(n) + vec3f(6500.0 * glow * shp.u_cd)) + own.shines * 0.045 * 318.3098861837907 * shp.u_cd, 1.0);
}
// What is told by its material inside (forms::jumper::mesh::mat).
fn teltakIn_(mat: i32, col: vec3f, n: vec3f, m: Metal_, w: SkinWays_, px: f32) -> vec3f {
  if (mat == 28) {
    // (Lit by itself: out, as what is by it.)
    let power: f32 = select(shp.u_power.y, shp.u_power.x, v_hull.z > 4.95);
    // (Brightest in its middle, where it is told how large it is.)
    let size: vec2f = v_local_ship.zw;
    let off: vec2f = 2.0 * v_local_ship.xy / size - 1.0;
    let glow: f32 = select(1.0, 1.35 - 0.55 * dot(off, off), size.x < 900.0);
    return seen__ship(reflects(col) * (0.15 * open__ship(n) + vec3f(6500.0 * glow * min(power, 2.0) * shp.u_cd)), 1.0);
  }
  if (mat == 37) {
    return embers_(col);
  }
  if (mat == 25) {
    return roomed_(floored_(col, n, v_hull, m, px), n, true);
  }
  let carved: bool = mat == 27 || mat == 33 || mat == 36;
  var rim: SkinRim_ = SkinRim_(0.0, 0.0, vec2f(0.0));
  if (!carved) {
    rim = rim_(v_local_ship.xy, v_local_ship.zw, v_at, px);
  }
  if (mat == 31) {
    return roomed_(hewn_(col, n, v_at, m, rim, w, px), n, false);
  }
  if (mat == 30) {
    return roomed_(worked_(col, n, v_at, m, rim, w, px, vec3f(0.80, 0.77, 0.74), vec2f(0.36, 0.54)), n, false);
  }
  if (mat == 24 || mat == 32) {
    // (Dark, cloudy: a blue green here, a brown there. The cockpit's a glass of the same, rubbed dull.)
    let a: vec3f = skinSlant_(v_at);
    let hue: f32 = smoothstep(0.34, 0.68, 0.6 * metalNoise_(a * 0.9 + 12.0).w + 0.4 * metalNoise_(a * 3.1 + 7.0).w);
    let tone: vec3f = col * mix(vec3f(0.84, 1.06, 1.12), vec3f(1.14, 1.02, 0.88), hue);
    if (mat == 24) {
      return roomed_(worked_(tone, n, v_at, m, rim, w, px, vec3f(0.74, 0.80, 0.80), vec2f(0.40, 0.62)), n, false);
    }
    let s: Skin_ = worked_(tone * vec3f(0.94, 1.02, 1.04), n, v_at, m, rim, w, px, vec3f(1.24, 1.24, 1.18), vec2f(0.42, 0.60));
    return roomed_(Skin_(s.col, normalize(mix(n, s.n, 0.25)), s.rough, 0.0, 1.0, 1.0), n, false);
  }
  var s: Skin_ = worked_(col, n, v_at, m, rim, w, px, vec3f(0.72, 0.66, 0.58), vec2f(0.33, 0.52));
  if (carved) {
    let v: vec3f = normalize(shp.u_shipEye - v_world);
    let g: Relief_ = relief_(select(select(0, 1, mat == 33), 2, mat == 36), v_local_ship.xy, v_local_ship.zw, px, w, n, v, lampMost_(v_hull));
    let lean: vec2f = g.slope * smoothstep(0.03, 0.008, px);
    s.n = normalize(s.n - normalize(w.along + 1e-9 * n) * lean.x - normalize(w.up + 1e-9 * n) * lean.y);
    s.col *= mix(vec3f(0.52, 0.45, 0.36), vec3f(1.12), g.high);
    s.rough = mix(0.66, s.rough, g.high);
    s.metal *= mix(0.45, 1.0, g.high);
    s.open *= g.open;
    s.lit = g.lit;
  }
  return roomed_(s, n, false);
}
// Its hull, its gold and its signs as the light falls on them, or its inside.
fn teltak_(mat: i32, col: vec3f, n: vec3f) -> vec3f {
  let px: f32 = pixel();
  let m: Metal_ = metal_(0.7 * v_at + 5.0, 0.7 * px);
  let l: vec2f = v_local_ship.xy;
  let w: SkinWays_ = waysOf_(v_at, l);
  if (mat >= 24 && mat != 29 && (mat < 34 || mat > 35)) {
    return teltakIn_(mat, col, n, m, w, px);
  }
  if (mat == 21 || mat == 34) {
    var s: Skin_ = hullStone_(col, n, v_at, m, px);
    if (mat == 34) {
      s = skinRidge_(s, 2.0 * l.y / v_local_ship.w, w.up, px / (0.66 * v_local_ship.w));
    } else if (v_how_ship.y < -0.5) {
      // (A wall of what is let in: darker to its foot, little open.)
      s.col *= mix(0.5, 0.95, clamp(l.y / max(v_local_ship.w, 1e-4), 0.0, 1.0));
      s.open *= 0.5;
    }
    return hullLit_(s);
  }
  // (What is laid on its hull is told in the pictures' unit.)
  let fine: f32 = px / 1.32;
  let dull: vec3f = vec3f(0.70, 0.70, 0.66);
  if (mat == 35) {
    return hullLit_(worked_(col, n, v_at, m, rim_(l, v_local_ship.zw, v_at, px), w, px, dull, vec2f(0.34, 0.54)));
  }
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let look: vec2f = -shifts_(w, v, n);
  var s: Skin_ = worked_(col, n, v_at, m, SkinRim_(0.0, 0.0, vec2f(0.0)), w, px, dull, vec2f(0.36, 0.56));
  if (mat == 23) {
    // (Bars of gold over a dark pane: their tops, their sides where the look goes in past one, the pane.)
    let there: f32 = signs_(l, fine);
    var deep: f32 = 1.0;
    if (fine < 0.012) {
      deep = barsDeep_(l, fine, look);
    }
    var under: Skin_ = Skin_(vec3f(0.045, 0.05, 0.062), n, 0.30, 0.0, 0.8, 1.0);
    if (deep < 0.95) {
      under = Skin_(s.col * 0.42 * (1.0 - 0.6 * deep), s.n, 0.6, 0.3, 0.6 * (1.0 - 0.6 * deep), 0.6);
    }
    return mix(hullLit_(under), hullLit_(s), there);
  }
  var g: Inlay_;
  var at: vec2f = l;
  for (var k: i32 = 0; k < 2; k++) {
    if (mat == 29) {
      g = leaded_(at, fine);
    } else {
      g = inlay_(at, fine);
    }
    // (Close by, looked at once more where the look ends that goes in as deep as it is there.)
    if (k == 1 || fine > 0.005) { break; }
    at = l + look * 0.014 * (1.0 - g.high) * smoothstep(0.005, 0.0025, fine);
  }
  s.n = normalize(s.n + w.along * g.lean.x + w.up * g.lean.y);
  return hullLit_(agedGold_(col, g, s));
}
