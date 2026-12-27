// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls/ship, made/flora, made/globe, metal, ship, teltak

var<private> v_at: vec3f;

// The Tel'tak's inside: its lamps' light, the day's through its windshield and its open hatch, the sun's where it falls in.
fn teltakIn_(mat: i32, col_in: vec3f, n_in: vec3f, slope: vec3f, px: f32) -> vec3f {
  var col: vec3f = col_in;
  if (mat == 28) {
    // (Lit by itself: out, as what is by it.)
    let power: f32 = select(shp.u_power.y, shp.u_power.x, v_hull.z > 4.95);
    return seen__ship(reflects(col) * (0.15 * open__ship(n_in) + vec3f(3000.0 * min(power, 2.0) * shp.u_cd)), 1.0);
  }
  var gloss: f32 = 0.05;
  var rough: f32 = 0.5;
  if (mat == 25) {
    gloss = 0.5;
    rough = 0.1;
  }
  if (mat == 26) {
    gloss = 0.55;
  }
  var n: vec3f = metalOut_(n_in, slope * rough);
  if (mat == 27) {
    let high: f32 = script_(v_local_ship.xy, px);
    // (Its strokes stand out: the light catches on their sides.)
    let e: f32 = max(0.004, 0.7 * px);
    let lean: vec2f = vec2f(script_(v_local_ship.xy + vec2f(e, 0.0), px), script_(v_local_ship.xy + vec2f(0.0, e), px)) - high;
    n = normalize(n - 0.55 * smoothstep(0.03, 0.008, px) * leans_(v_local_ship.xy, lean));
    gloss = 0.25 + 0.35 * high;
    col *= mix(0.50, 1.05, high);
  }
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let day: f32 = min(dayIn_(v_hull, n, vec3f(0.0, 4.88, 9.79), 2.2) + shp.u_door * select(dayIn_(v_hull, n, vec3f(-2.86, 3.03, 2.94), 2.9), 0.0, v_hull.z < 0.198), 1.0);
  let nl: f32 = dot(n, fallsShip_().to);
  var sun: f32 = 0.0;
  if (nl > 0.0) {
    sun = nl * sunny_ship(v_hull, n) * sunShip_;
  }
  let own: RoomLit_ = roomLit_(v_hull, n, v, shp.u_power.yx);
  let lamp: f32 = 318.3098861837907 * shp.u_cd;
  var back: vec3f = vec3f(0.0);
  if (mat == 25) {
    // (The floor, polished: the open hatch lies in it, the more the flatter one looks.)
    let flat_: f32 = 1.0 - max(dot(n, v), 0.0);
    let to: vec3f = reflect(-v, n);
    back = open__ship(to) * shp.u_door * hatchBack_(v_hull, to) * (0.01 + 0.14 * flat_ * flat_ * flat_);
  }
  let lit: vec3f = back + reflects(col) * (open__ship(n) * day + fallsShip_().direct * sun + own.falls * lamp + lamps_(n));
  return seen__ship(lit + gloss * own.shines * lamp * mix(vec3f(0.3), reflects(col) * 2.0, select(1.0, 0.0, mat == 25)), 1.0);
}
// A lean told along a face's own two ways, as one of the ship's.
fn leans_(l: vec2f, lean: vec2f) -> vec3f {
  let lx: vec2f = dpdx(l);
  let ly: vec2f = dpdy(l);
  let turned: f32 = lx.x * ly.y - lx.y * ly.x;
  let one: f32 = select(1.0 / turned, 0.0, abs(turned) < 1e-14);
  return ((dpdx(v_at) * ly.y - dpdy(v_at) * lx.y) * lean.x + (dpdy(v_at) * lx.x - dpdx(v_at) * ly.x) * lean.y) * one;
}
// Its hull, its gold and its signs as the light falls on them, or its inside.
fn teltak_(mat: i32, col_in: vec3f, n_in: vec3f) -> vec3f {
  let px: f32 = pixel();
  let stone: HullStone_ = hullStone_(v_at, px);
  if (mat >= 24 && mat != 29) {
    return teltakIn_(mat, col_in * mix(vec3f(1.0), stone.tone, 0.5), n_in, stone.slope, px);
  }
  let n: vec3f = metalOut_(n_in, stone.slope);
  var col: vec3f = col_in;
  if (mat == 21) {
    // (A wall, darker to its foot.)
    if (v_how_ship.y < -0.5) {
      col *= mix(0.5, 0.95, clamp(v_local_ship.y / max(v_local_ship.w, 1e-4), 0.0, 1.0));
    }
    return paint_ship(col * stone.tone, n, 1.0);
  }
  // (What is laid on its hull is told in the pictures' unit.)
  let l: vec2f = v_local_ship.xy;
  let fine: f32 = px / 1.32;
  if (mat == 23) {
    return paint_ship(mix(vec3f(0.05, 0.055, 0.07), col, signs_(l, fine)), n, 1.0);
  }
  var g: Inlay_;
  if (mat == 29) {
    g = leaded_(l, fine);
  } else {
    g = inlay_(l, fine);
  }
  let leans: vec3f = normalize(n + leans_(l, g.lean));
  col = mix(col * g.tone * mix(vec3f(1.0), stone.tone, 0.6), vec3f(0.10, 0.085, 0.06), 0.88 * g.groove);
  // (Metal: the light of the strongest and of the sky in it, coloured as it is.)
  return paint_ship(col, leans, 1.8 * (1.0 - g.groove));
}

fn main_() {
  if (shp.u_pass == 1 || shp.u_pass == 3) {
    o = vec4f(f32(0), f32(0), f32(0), f32(1));
    return;
  }
  if (shp.u_pass == 4 && i32(v_how_ship.x + 0.5) == 18) {
    // (The headlight's: seen_ship the more the further in front of it one is, warm white.)
    let far: f32 = length(v_local_ship.xy);
    let ahead: f32 = dot(normalize(v_normal), normalize(shp.u_shipEye - v_world));
    var glow: vec3f = vec3f(1.0, 0.95, 0.84) * pow(max(1.0 - far, 0.0), 2.0) * smoothstep(-0.1, 0.7, ahead) * shp.u_head * 0.8;
    // (Never by more than an eye open as by day has it: by the night's it was white to its rim, a slab two metres wide.)
    glow = seen__ship(((reflects(glow) * 20000.0) * min(shp.u_cd, 1e-3)), 0.0);
    o = vec4f(glow, 0.0);
    return;
  }
  if (shp.u_pass == 4) {
    // (Seen the more the further behind it one is; from in front not at all.)
    let far: f32 = length(v_local_ship.xy);
    let behind: f32 = dot(normalize(v_normal), normalize(shp.u_shipEye - v_world));
    let light: f32 = pow(max(1.0 - far, 0.0), 2.0) * smoothstep(-0.05, 0.8, behind) * shp.u_glow;
    var glow: vec3f = mix(vec3f(0.2, 0.42, 1.0), vec3f(0.75, 0.87, 1.0), pow(max(1.0 - far, 0.0), 2.5)) * light * 0.85;
    glow = seen__ship(((reflects(glow) * 20000.0) * shp.u_cd), 0.0);
    o = vec4f(glow, 0.0);
    return;
  }
  sunShip_ = shipOpen_(v_hull, v_chart, v_shine_ship.w);
  var mat: i32 = i32(v_how_ship.x + 0.5);
  var n: vec3f = normalize(v_normal);
  var col: vec3f = v_colour;
  // (A dimmer's top: its pointer on it, then lit as the desk's lit faces are.)
  if (mat == 19) {
    col = dialTop(col, v_hull);
    mat = 5;
  }
  if (shp.u_pass == 2) {
    // The glass: the sky_ship in it, the more the flatter one looks along it; a faint tint of its own.
    let v: vec3f = normalize(shp.u_shipEye - v_world);
    let c: f32 = max(dot(n, v), 0.0);
    let mirror: f32 = 0.05 + 0.95 * pow(1.0 - c, 5.0);
    let r: vec3f = reflect(-v, n);
    let tint: f32 = 0.2;
    // (The sky in it as it is that way, with the trees round it, the ground as bright as it lights level ground; the star's glint as a mirror's, a rough one's; its own tint lit by the sky_ship.)
    let seen_ship: vec3f = sky_ship(r, 0.0) + fallsShip_().direct * pow(max(dot(r, fallsShip_().to), 0.0), 400.0) * 64.0 * sunShip_;
    let shows: f32 = mirror + tint * (1.0 - mirror);
    o = vec4f(seen__ship(seen_ship * mirror + reflects(col) * (open__ship(n) + besideShip_(n) + lamps_(n)) * tint * (1.0 - mirror), shows), shows);
    return;
  }
  // (The Tel'tak's: teltak.wgsl.)
  if (mat >= 21) {
    o = vec4f(teltak_(mat, col, n), 1.0);
    return;
  }
  // (Its hull's paint: `worn_ship` below.)
  if (mat == 0 || mat == 2 || mat == 11 || (mat >= 13 && mat <= 16)) {
    wearsHull_();
  }
  if (mat == 20) {
    col *= 0.8 + 0.3 * fbm_ship(v_at.xz * 1.4);
    col = mix(col, vec3f(0.5, 0.42, 0.28), smoothstep(0.62, 0.75, fbm_ship(v_at.xz * 0.6 + 4.0)) * 0.5);
    o = vec4f(paint_ship(col, n, 0.0) + col * vec3f(1.0, 0.95, 0.82) * pool_ship(v_at), 1.0);
    return;
  }
  if (mat == 18) {
    o = vec4f(seen__ship(reflects(col) * ((open__ship(n) + lamps_(n)) * 0.5 + (vec3f(20000.0) * shp.u_cd) * shp.u_head), 1.0), 1.0);
    return;
  }
  if (mat == 10) {
    // (Ribbed along the ship, as the set's.)
    let px: f32 = fwidth(v_at.x) / 0.042;
    col *= 1.0 - 0.22 * (0.5 + 0.5 * cos(v_at.x * 149.5997)) * smoothstep(0.7, 0.25, px);
  }
  // (Its dashboard's paint_ship, a grey rather blue, is plain.)
  if (mat == 4 && col.x > col.z) {
    col = patina_ship(col);
    n = hammered(n, 3.0, 0.15);
  }
  if (mat == 4 || mat == 6 || mat == 10) {
    o = vec4f(within_ship(col, n, false, 0.0, select(vec2f(0.0), v_local_ship.xy, v_local_ship.x < 400.0)), 1.0);
    return;
  }
  if (mat == 11) {
    o = vec4f(within_ship(worn_ship(col), n, true, 1.0, vec2f(0.0)), 1.0);
    return;
  }
  if (mat == 13) {
    // (Shut, an edge of the hull like the others; as it opens, the ramp's own light.)
    let open: f32 = smoothstep(0.02, 0.3, shp.u_turn.w);
    var t1_: vec3f;
    if (open < 1.0) {
      t1_ = paint_ship(worn_ship(edged(col)), n, 1.0);
    } else {
      t1_ = vec3f(0.0);
    }
    let shut: vec3f = t1_;
    var t2_: vec3f;
    if (open > 0.0) {
      t2_ = within_ship(worn_ship(col), n, true, 1.0, vec2f(0.0));
    } else {
      t2_ = vec3f(0.0);
    }
    let down: vec3f = t2_;
    o = vec4f(mix(shut, down, open), 1.0);
    return;
  }
  if (mat == 12) {
    o = vec4f(within_ship(holed(col, v_local_ship.xy), n, v_hull.z < -2.622826178072111, 2.0, vec2f(0.0)), 1.0);
    return;
  }
  if (mat == 17) {
    col = grille(col, v_local_ship.xy, v_local_ship.z);
  }
  // (Out, as what is by them; lit, their own light.)
  if (mat == 5 || mat == 17) {
    let r: vec3f = reflects(col);
    o = vec4f(seen__ship(r * (0.22 * (fallsShip_().ambient + lamps_(n)) + ((4000.0 * glowing(v_hull, n)) * shp.u_cd) * glowTint(v_hull, n)), 1.0), 1.0);
    return;
  }
  if (mat == 9) {
    let r: vec3f = reflects(col);
    o = vec4f(seen__ship(r * (open__ship(n) + lamps_(n) + ((3000.0 * shp.u_drive) * shp.u_cd)), 1.0), 1.0);
    return;
  }
  if (mat == 7) {
    // (A nozzle's light, white in its middle, blue to its edge, as the show's film of it flying off; a dark glass while it is out.)
    let off: vec2f = abs(v_local_ship.xy - 0.5) * 2.0;
    let middle: f32 = (1.0 - smoothstep(0.3, 1.1, off.x)) * (1.0 - smoothstep(0.55, 1.05, off.y));
    o = vec4f(seen__ship(reflects(col * 0.1) * (open__ship(n) + lamps_(n)) + ((reflects(mix(vec3f(0.36, 0.6, 1.0), vec3f(1.0), middle) * (0.85 + 0.3 * middle)) * 20000.0 * shp.u_glow) * shp.u_cd), 1.0), 1.0);
    return;
  }
  if (mat == 2 && v_local_ship.x < 400.0 && abs(v_how_ship.y) < 0.5) {
    // The windshield's frame, its glyphs raised on it from their picture (the owner's word, 2026-12-13: "These can be just a texture, with the depth illusion
    // with parallax or something"): the way one looks at it, through_ship as high as they stand, the top of one, its side_ship where the look goes down past its edge,
    // or the frame between them. (Its place on the face's plane is what it was laid with; its walls are not it.)
    let v: vec3f = normalize(shp.u_shipEye - v_world);
    let up: vec3f = vec3f(0.0, 0.60704, -0.79467);
    let face: vec3f = vec3f(0.0, 0.79467, 0.60704);
    let shift: vec2f = vec2f(v.x, dot(v, up)) / max(dot(v, face), 0.25) * 0.006;
    let size: vec2f = vec2f(2.52, 2.16);
    let corner: vec2f = vec2f(-1.26, 1.6);
    let texel: vec2f = fwidth(v_local_ship.xy) / size * vec2f(2048.0, 1756.0);
    let lod: f32 = log2(max(max(texel.x, texel.y), 1.0));
    let top: f32 = smoothstep(0.35, 0.65, look_u_glyphs(((v_local_ship.xy + shift) - corner) / size, lod).x);
    var side_ship: f32 = 0.0;
    var at: vec2f = v_local_ship.xy;
    for (var k: i32 = 1; k <= 6; k++) {
      let q: vec2f = v_local_ship.xy + shift * (1.0 - f32(k) / 6.0);
      if (look_u_glyphs((q - corner) / size, lod).x > 0.5) {
        side_ship = 1.0;
        at = q;
        break;
      }
    }
    let e: vec2f = vec2f(0.0025, 0.0);
    let g: vec2f = vec2f(look_u_glyphs(((at + e.xy) - corner) / size, lod).x - look_u_glyphs(((at - e.xy) - corner) / size, lod).x, look_u_glyphs(((at + e.yx) - corner) / size, lod).x - look_u_glyphs(((at - e.yx) - corner) / size, lod).x);
    let gold: vec3f = vec3f(0.47, 0.41, 0.3);
    let wall: vec3f = normalize(-(g.x * vec3f(1.0, 0.0, 0.0) + g.y * up) * 4.0 + face * 0.3);
    var t3_: vec3f;
    if (side_ship > 0.5) {
      t3_ = paint_ship(mix(gold, worn_ship(gold), 0.5) * 0.5, select(n, wall, length(g) > 1e-3), 1.0);
    } else {
      t3_ = paint_ship(worn_ship(col), n, 1.0);
    }
    let under: vec3f = t3_;
    o = vec4f(mix(under, paint_ship(mix(gold, worn_ship(gold), 0.5), n, 1.0), top), 1.0);
    return;
  }
  if (mat != 1) {
    col = edged(col);
  }
  let coated: bool = mat == 0 || mat == 2 || mat == 14 || mat == 15 || mat == 16;
  if (coated) {
    var t4_: vec3f;
    if (mat == 16) {
      t4_ = mix(col, worn_ship(col), 0.5);
    } else {
      t4_ = worn_ship(col);
    }
    col = t4_;
  }
  if (mat == 14) {
    col = rubbed(col, v_local_ship.x);
  }
  if (mat == 0 && v_how_ship.y < -0.5) {
    col = rubbed(col, max(v_local_ship.w - v_local_ship.y, 0.0));
  }
  if (mat == 15) {
    n = hammered(n, 1.0, 0.4);
  } else if (coated) {
    n = hammered(n, 3.0, 0.3);
  }
  o = vec4f(paint_ship(col, n, select(0.3, 1.0, coated)), 1.0);
}

var<private> o: vec4f;
