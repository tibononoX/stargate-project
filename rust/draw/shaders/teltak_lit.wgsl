//! uses: falls/ship, made/flora, metal, nooks, noised, ship_worn, teltak, teltak_nooks, teltak_room

// The light on the Tel'tak's surfaces (teltak.wgsl, teltak_room.wgsl), in and out: each as rough as it is and as much of a metal: what falls on it, and what it gives back of the lamps, of
// the star, of the sky and of the room round it.

// How much of the day falls on it: all, but for its hatch's outside seen from its rooms, past an edge of its leaves: as much as those have parted. (Shut, each edge stood in the
// dark room as bright as the wood outside.)
fn dayPast_() -> f32 {
  let e: vec3f = shp.u_shipEye;
  let within: bool = abs(e.x) < 2.75 && e.y > 1.9 && e.y < 5.0 && e.z > -4.4 && e.z < 9.0;
  let d: vec3f = abs(v_hull - vec3f(-2.95, 3.1, HATCH_.z));
  return select(1.0, smoothstep(0.35, 0.75, shp.u_door), within && d.x < 0.65 && d.y < 1.5 && d.z < 1.3);
}
// Its hull with what it bears of the places it stood in (ship_worn.wgsl): dull, and no more a metal, where that lies.
fn skinWorn_(s: Skin_, px: f32) -> Skin_ {
  let w: Wears_ = wornShip_(s.col, s.n, clamp(1.2 * (1.0 - s.open), 0.0, 1.0), 1.0, px);
  return Skin_(w.colour, metalOut_(s.n, w.slope), mix(s.rough, 0.88, w.over), s.metal * (1.0 - w.over), s.open, s.lit);
}
// How much less of the star's or of a lamp's out there, then of its rooms' lamps', comes to a place little of the light all round gets to, by how open that is: its sheets' edges and its bays throw no shade of their own on it, but these.
const NOOK_STAR_: f32 = 0.5;
const NOOK_LAMPS_: f32 = 0.35;
// Its hull as the world lights it.
fn hullLit_(s: Skin_) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let f: Falls_ = fallsShip_();
  let c: vec3f = reflects(s.col);
  let f0: vec3f = mix(vec3f(0.045), min(1.5 * c, vec3f(1.0)), s.metal);
  let rough: f32 = rougher_(s.rough, s.n);
  let give: vec3f = mirrors_(f0, rough, clamp(dot(s.n, v), 0.03, 1.0));
  let nook: vec2f = hullNook_(v_hull, normalize(v_normal));
  let open: vec3f = s.open * nookHue_(nook.x, c);
  let star: f32 = sunShip_ * s.lit * mix(1.0, nook.x, NOOK_STAR_);
  let r: vec3f = reflect(-v, s.n);
  // (Under it the ground is as dark as little light gets there.)
  let under: vec3f = f.ground * (0.5 - 0.5 * s.n.y) * (1.0 - nook.y);
  let falls: vec3f = (open__ship(s.n) - under + wideShip_(s.n) + besideShip_(s.n)) * open + f.direct * max(dot(s.n, f.to), 0.0) * star + lamps_(s.n) * mix(1.0, nook.x, NOOK_STAR_);
  let shines: vec3f = f.direct * lobe_(s.n, v, f.to, max(rough, 0.24)) * star * f0 + sky_ship(r, 1.0) * mix(1.0, nook.y, smoothstep(0.15, -0.25, r.y)) * open * give;
  return seen__ship((c * (1.0 - 0.6 * s.metal) * falls + shines) * dayPast_(), 1.0);
}
// The same inside: its lamps' light, the day's through its windshield and its open hatch, the star's where it falls in.
fn roomed_(s: Skin_, n_in: vec3f, floor_: bool) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let c: vec3f = reflects(s.col);
  let f0: vec3f = mix(vec3f(select(0.045, 0.085, floor_)), min(1.5 * c, vec3f(1.0)), s.metal);
  let rough: f32 = rougher_(s.rough, s.n);
  let give: vec3f = mirrors_(f0, rough, clamp(dot(s.n, v), 0.03, 1.0));
  let nook: f32 = roomNook_(v_hull, n_in);
  let open: vec3f = s.open * nookHue_(nook, c);
  let lit: f32 = s.lit * mix(1.0, nook, NOOK_LAMPS_);
  let r: vec3f = reflect(-v, s.n);
  let hatch: f32 = select(shp.u_door, 0.0, v_hull.z < HOLD_);
  let day: vec2f = vec2f(dayIn_(v_hull, s.n, WINDOW_) + hatch * dayIn_(v_hull, s.n, HATCH_), dayIn_(v_hull, r, WINDOW_) + hatch * dayIn_(v_hull, r, HATCH_));
  var back: f32 = min(day.y, 1.0);
  if (floor_) {
    // (Polished: the open hatch lies in it.)
    back = shp.u_door * hatchBack_(v_hull, r);
  }
  let nl: f32 = dot(s.n, fallsShip_().to);
  var sun: f32 = 0.0;
  if (nl > 0.0) {
    // (From a little off the face: a pixel of the sun's picture is wider on this ship than on the jumper, and drew stripes on its window's frame.)
    sun = sunny_ship(v_hull + 0.014 * n_in, n_in) * sunShip_ * s.lit;
  }
  let power: vec2f = shp.u_power.yx;
  let own: RoomLit_ = roomLit_(v_hull, s.n, v, rough, power);
  let lamp: f32 = 318.3098861837907 * shp.u_cd;
  let golden: vec3f = golden_(v_hull) * grouped_(0);
  let down: vec3f = normalize(GOLDEN_ - v_hull);
  let near: vec3f = (emberFalls_(v_hull, s.n) + rose_(v_hull, s.n) + orbFalls_(v_hull, s.n) * hoodOpen_()) * grouped_(1) + dimmed_(podFalls_(v_hull, s.n)) * grouped_(3) + golden * max(dot(s.n, down), 0.0);
  let falls: vec3f = dayOf_(open__ship(s.n)) * min(day.x, 1.0) * open + fallsShip_().direct * sun * max(nl, 0.0) + (own.round_ * open + (own.falls + near) * lit) * lamp + lamps_(s.n);
  let shines: vec3f = ((own.shines + 0.5 * golden * lobe_(s.n, v, down, sqrt(rough * rough + 0.03))) * lit * lamp + fallsShip_().direct * sun * lobe_(s.n, v, fallsShip_().to, max(rough, 0.24))) * f0;
  return seen__ship(c * (1.0 - 0.5 * s.metal) * falls + shines + give * open * (roomSeen_(v_hull, r, rough, power) * lamp + dayOf_(open__ship(r)) * back), 1.0);
}
// A red ball: cloudy glass lit from within, brightest where one looks straight into it, its lamps' shine on it.
fn embers_(col: vec3f) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let p: vec3f = v_hull - ember_(v_hull);
  let n: vec3f = normalize(p);
  let into: f32 = clamp(dot(n, v), 0.0, 1.0);
  let cloud: f32 = smoothstep(0.32, 0.70, 0.65 * metalNoise_(p * 42.0 + 3.0).w + 0.35 * metalNoise_(p * 105.0 + 9.0).w);
  let c: vec3f = reflects(col) * mix(vec3f(1.0), vec3f(1.15, 3.2, 2.0), cloud * into);
  let glow: f32 = (0.22 + 1.05 * into * into) * mix(0.50, 1.35, cloud) * min(grouped_(1), 2.0);
  let own: RoomLit_ = roomLit_(v_hull, n, v, 0.20, shp.u_power.yx);
  return seen__ship(c * (0.15 * open__ship(n) + vec3f(6500.0 * glow * shp.u_cd)) + own.shines * 0.045 * 318.3098861837907 * shp.u_cd, 1.0);
}
// The green ball: dark glass, polished; lit from within once the ship is powered, deepest where one looks straight into it.
fn orb_(col: vec3f, n: vec3f) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let into: f32 = clamp(dot(n, v), 0.0, 1.0);
  let cloud: f32 = smoothstep(0.30, 0.72, metalNoise_(v_hull * 31.0 + 5.0).w);
  let glow: f32 = (0.24 + 1.10 * into * into) * mix(0.75, 1.20, cloud) * min(grouped_(1), 2.0);
  let own: RoomLit_ = roomLit_(v_hull, n, v, 0.13, shp.u_power.yx);
  let down: vec3f = normalize(GOLDEN_ - v_hull);
  let golden: vec3f = golden_(v_hull) * grouped_(0);
  let lamp: f32 = 318.3098861837907 * shp.u_cd;
  let c: vec3f = reflects(col);
  let falls: vec3f = 0.22 * (0.4 * open__ship(n) + (own.falls + own.round_ + golden * max(dot(n, down), 0.0)) * lamp);
  return seen__ship(c * (falls + vec3f(6500.0 * glow * shp.u_cd)) + (own.shines + golden * lobe_(n, v, down, 0.22)) * 0.05 * lamp, 1.0);
}
// Glass with a sign out of the walls' writing in it, told which it is with where on it a place is, and what (`v_local_ship.w`): 1, a window of the ring round it, red, three pale signs lit in it; 2, a key
// of the panels by its doors, one pale sign; 3, such a key's side.
fn pane_(col: vec3f, n: vec3f, px: f32) -> vec3f {
  let l: vec2f = v_local_ship.xy;
  let key: bool = v_local_ship.w > 1.5;
  let third_: f32 = select(floor(clamp(3.0 * l.x, 0.0, 2.99)), 0.0, key);
  let own: vec2f = floor(vec2f(16.0, 14.0) * inlayHash_(vec2f(3.0 * floor(v_local_ship.z + 0.5) + third_, select(31.0, 47.0, key))));
  // (A sign's place in the picture is 34 mm of this ring, square.)
  let cell: vec2f = select((vec2f(3.0 * l.x - third_, l.y) - 0.5) * vec2f(0.0457, 0.038) / 0.034, (l - 0.5) * vec2f(1.76, 1.08), key) + 0.5;
  let at: vec2f = (own + clamp(cell, vec2f(0.08, 0.02), vec2f(0.92, 0.98))) / vec2f(16.0, 14.0);
  let soft: f32 = 0.12 + 120.0 * px;
  let sign_: f32 = mix(0.30, smoothstep(0.55 - soft, 0.55 + soft, look_u_glyphs(at, log2(max(px * 4129.0, 1.0))).y), smoothstep(0.006, 0.002, px));
  let glass: Skin_ = Skin_(col * 0.62, n, 0.34, 0.0, 1.0, 1.0);
  let power: f32 = min(powered_(), 2.0);
  let none: vec3f = seen__ship(vec3f(0.0), 1.0);
  let lit: vec3f = roomed_(glass, n, false) + seen__ship(reflects(col) * vec3f(select(900.0, 330.0, key) * power * shp.u_cd), 1.0) - none;
  if (v_local_ship.w > 2.5) {
    return lit;
  }
  if (key) {
    let pale: Skin_ = Skin_(vec3f(0.34, 0.60, 0.30), n, 0.40, 0.0, 1.0, 1.0);
    return mix(lit, roomed_(pale, n, false) + seen__ship(vec3f(0.30, 0.72, 0.22) * (420.0 * power * shp.u_cd), 1.0) - none, sign_);
  }
  let white: Skin_ = Skin_(vec3f(0.62, 0.50, 0.44), n, 0.40, 0.0, 1.0, 1.0);
  return mix(lit, roomed_(white, n, false) + seen__ship(vec3f(0.95, 0.72, 0.62) * (1500.0 * power * shp.u_cd), 1.0) - none, sign_);
}
// What is told by its material inside (forms::jumper::mesh::mat).
fn teltakIn_(mat: i32, col: vec3f, n: vec3f, m: Metal_, w: SkinWays_, px: f32) -> vec3f {
  if (mat == 28) {
    // (Lit by itself: out, as what is by it.)
    let power: f32 = grouped_(litBy_(v_hull));
    // (Brightest in its middle, where it is told how large it is.)
    let size: vec2f = v_local_ship.zw;
    let off: vec2f = 2.0 * v_local_ship.xy / size - 1.0;
    // (But the cold strip over its front console's works: a glare from end to end.)
    let glow: f32 = select(select(1.0, 1.35 - 0.55 * dot(off, off), size.x < 900.0), 5.0, col.z > col.x);
    return seen__ship(reflects(col) * 0.15 * open__ship(n) + glowsLow_(reflects(col)) * (6500.0 * glow * min(power, 2.0) * shp.u_cd), 1.0);
  }
  if (mat == 37) {
    return embers_(col);
  }
  if (mat == 39) {
    return orb_(col, n);
  }
  if (mat == 38) {
    return pane_(col, n, px);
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
  if (mat == 41) {
    // (One dark tone, finely grained.)
    let by: Close_ = close_(v_at, px);
    let grain: f32 = 0.5 * mix(0.5, metalNoise_(v_at * 120.0 + 3.0).w, smoothstep(0.010, 0.004, px)) + 0.25 + 0.55 * by.high;
    let tone: vec3f = mix(col * (0.62 + 0.76 * grain) * (1.0 - 0.3 * rim.dirt), col * 1.7, 0.6 * rim.bare);
    return roomed_(Skin_(tone, normalize(metalOut_(n, 0.6 * m.slope + 0.07 * by.slope) + w.along * rim.lean.x + w.up * rim.lean.y), 0.58, 0.0, 1.0 - 0.3 * rim.dirt, 1.0), n, false);
  }
  if (mat == 40 || mat == 26) {
    // (Rubbed even: a fine grain on it, no patches. Its beams and their like are painted, duller.)
    let board: bool = mat == 26;
    let even: Metal_ = Metal_(mix(1.0, m.tones_, 0.30), m.rubs_, m.slope * 0.3);
    let s: Skin_ = worked_(col, n, v_at, even, SkinRim_(rim.bare, 0.35 * rim.dirt, rim.lean), w, px, vec3f(0.94, 0.92, 0.89), select(vec2f(0.38, 0.45), vec2f(0.46, 0.53), board));
    return roomed_(Skin_(s.col, s.n, s.rough, select(0.80, 0.62, board), s.open, 1.0), n, false);
  }
  if (mat == 42) {
    // (The hood over the green ball: old gold, polished, dark but where the light of the lamp over the console lies on it, broad and soft; lines engraved in it that catch that.)
    let toward: vec3f = normalize(shp.u_shipEye - v_world);
    let g: Relief_ = relief_(3, v_local_ship.xy, v_local_ship.zw, px, w, n, toward, lampMost_(v_hull));
    var s: Skin_ = worked_(col, n, v_at, Metal_(mix(1.0, m.tones_, 0.35), m.rubs_, 0.10 * m.slope), SkinRim_(0.0, 0.0, vec2f(0.0)), w, px, vec3f(0.88, 0.82, 0.72), vec2f(0.26, 0.34));
    s.n = normalize(mix(n, s.n, 0.6) - normalize(w.along + 1e-9 * n) * g.slope.x - normalize(w.up + 1e-9 * n) * g.slope.y);
    s.col *= mix(vec3f(0.36, 0.29, 0.21), vec3f(1.0), smoothstep(0.84, 1.0, g.high));
    let by: vec3f = GOLDEN_ - v_hull;
    let shine: f32 = 0.9 * lobe_(s.n, toward, normalize(by), 0.56);
    let glow: vec3f = golden_(v_hull) * grouped_(0) * shine * min(1.6 * reflects(s.col), vec3f(1.0));
    return roomed_(Skin_(s.col * 0.62, s.n, s.rough, 1.0, 0.7 * s.open, 1.0), n, false) + seen__ship(glow * 318.3098861837907 * shp.u_cd, 1.0) - seen__ship(vec3f(0.0), 1.0);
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
    let s: Skin_ = worked_(col * smoky_(skinSlant_(v_at * vec3f(1.0, 1.0, 0.34)), skinSlant_(v_at), px), n, v_at, Metal_(mix(1.0, m.tones_, 0.4), m.rubs_, m.slope), rim, w, px, vec3f(1.06), vec2f(0.44, 0.56));
    let line: f32 = lined_(v_hull, n, px);
    return roomed_(Skin_(mix(s.col, vec3f(0.36, 0.33, 0.22), line), normalize(mix(n, s.n, 0.25)), mix(s.rough, 0.6, line), 0.0, 1.0, 1.0), n, false);
  }
  // (The borders' gold is as even as the boards by them; the writing's walls are old.)
  let old: bool = mat != 33;
  var s: Skin_ = worked_(col, n, v_at, m, rim, w, px, select(vec3f(0.94, 0.92, 0.89), vec3f(0.72, 0.66, 0.58), old), select(vec2f(0.44, 0.50), vec2f(0.33, 0.52), old));
  if (carved) {
    let v: vec3f = normalize(shp.u_shipEye - v_world);
    let g: Relief_ = relief_(select(select(0, 1, mat == 33), 2, mat == 36), v_local_ship.xy, v_local_ship.zw, px, w, n, v, lampMost_(v_hull));
    let lean: vec2f = g.slope * smoothstep(0.03, 0.008, px);
    s.n = normalize(s.n - normalize(w.along + 1e-9 * n) * lean.x - normalize(w.up + 1e-9 * n) * lean.y);
    // (A border's fine grooves are painted with it, no old dirt in them.)
    s.col *= mix(select(vec3f(0.72, 0.65, 0.55), vec3f(0.52, 0.45, 0.36), old), vec3f(1.12), g.high);
    s.rough = mix(0.66, s.rough, g.high);
    s.metal *= mix(0.45, 1.0, g.high);
    s.open *= select(mix(1.0, g.open, 0.5), g.open, old);
    s.lit = select(mix(1.0, g.lit, 0.6), g.lit, old);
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
  wearsShip_(px);
  if (mat == 21 || mat == 34) {
    var s: Skin_ = hullStone_(col, n, v_at, m, px);
    if (mat == 34) {
      s = skinRidge_(s, 2.0 * l.y / v_local_ship.w, w.up, px / (0.66 * v_local_ship.w));
    } else if (v_how_ship.y < -0.5) {
      // (A wall of what is let in: darker to its foot, little open.)
      s.col *= mix(0.5, 0.95, clamp(l.y / max(v_local_ship.w, 1e-4), 0.0, 1.0));
      s.open *= 0.5;
    }
    return hullLit_(skinWorn_(s, px));
  }
  // (What is laid on its hull is told in the pictures' unit.)
  let fine: f32 = px / UNIT_;
  let dull: vec3f = vec3f(0.70, 0.70, 0.66);
  if (mat == 35) {
    return hullLit_(skinWorn_(worked_(col, n, v_at, m, rim_(l, v_local_ship.zw, v_at, px), w, px, dull, vec2f(0.34, 0.54)), px));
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
    return mix(hullLit_(under), hullLit_(skinWorn_(s, px)), there);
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
  // (Smooth: hardly a dent of the metal's own.)
  s.n = normalize(mix(n, s.n, 0.25) + w.along * g.lean.x + w.up * g.lean.y);
  return hullLit_(skinWorn_(agedGold_(col, g, s), px));
}
