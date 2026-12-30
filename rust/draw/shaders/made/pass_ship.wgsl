// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls/ship, glass_edge, jumper_lit, jumper_nooks, made/flora, made/globe, metal, ship, ship_glass, ship_worn, teltak_lit

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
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
    // (Seen the more the further behind it one is; from in front not at all. Blue to cyan and round, as the show's film of it: SGA 1x01, 1:21:50. "A little
    // bit of cyan, very faintly": the owner, 2026-12-30; never by more than twice an eye open as by day.)
    // (By how far from the strip's own line one is, 0.4 m of it, leaning as it leans; gone about a strip's width off it: twice as far, it was "too wide", the owner, 2026-12-30.)
    let p: vec2f = v_local_ship.xy * v_local_ship.zw;
    let along: vec3f = normalize(shp.u_place[1].xyz);
    let leans: vec2f = vec2f(dot(along, shp.u_right), dot(along, shp.u_up));
    let way: vec2f = leans / max(length(leans), 1e-3);
    let from_: f32 = length(vec2f(p.x * way.y - p.y * way.x, max(abs(dot(p, way)) - 0.2 * length(leans), 0.0)));
    let far: f32 = min(from_ / 0.2, 1.0);
    let behind: f32 = dot(normalize(v_normal), normalize(shp.u_shipEye - v_world));
    let light: f32 = pow(1.0 - far, 3.0) * smoothstep(-0.05, 0.8, behind) * shp.u_glow;
    // (Laid on the picture as its edges are smoothed, by its root (`evened`): what is faint shows more than its light, so it falls off the faster.)
    // (Orange right beside the strip, 5 cm from its line, as on the show's: on the strip's own edge alone, it was seen from close by only; the owner, the same day.)
    let tint = mix(vec3f(0.8, 0.5, 0.3), vec3f(0.17, 0.55, 1.15), smoothstep(0.05, 0.085, from_));
    let glow = seen__ship(tint * light * 4200.0 * min(shp.u_cd, 1e-4), 0.0);
    o = vec4f(glow, 0.0);
    return;
  }
  sunShip_ = shipOpen_(v_hull, v_chart, v_shine_ship.w);
  // (Of what is folded away, its material is so many on: ship_worn.wgsl.)
  let folded_: i32 = i32(v_how_ship.x + 0.5) / 64;
  var mat: i32 = i32(v_how_ship.x + 0.5) % 64;
  // (What is dark and sunk in its rooms: as the hull's seams, but nothing of the weather gets to it, and it mirrors no sky: one seen from its back did, all of it; the owner, 2026-12-30.)
  let slot_: bool = mat == 44;
  if (slot_) {
    mat = 1;
  }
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
    // (What lies on it: from within, that alone.)
    let within: bool = dot(n, v) < 0.0;
    let lies: vec4f = glassMarks_(n, within, pixel());
    if (within) {
      o = vec4f(seen__ship(lies.xyz, lies.w), lies.w);
      return;
    }
    let c: f32 = max(dot(n, v), 0.0);
    let mirror: f32 = 0.05 + 0.95 * pow(1.0 - c, 5.0);
    let r: vec3f = reflect(-v, n);
    let tint: f32 = 0.2;
    // (The sky in it as it is that way, with the trees round it, the ground as bright as it lights level ground; the star's glint as a mirror's, a rough one's; its own tint lit by the sky_ship.)
    let seen_ship: vec3f = sky_ship(r, 0.0) + fallsShip_().direct * pow(max(dot(r, fallsShip_().to), 0.0), 400.0) * 64.0 * sunShip_;
    let shows: f32 = mirror + tint * (1.0 - mirror);
    let glass: vec3f = seen_ship * mirror + reflects(col) * (open__ship(n) + besideShip_(n) + lamps_(n)) * tint * (1.0 - mirror);
    let all: f32 = lies.w + shows * (1.0 - lies.w);
    o = vec4f(seen__ship(lies.xyz + glass * (1.0 - lies.w), all), all);
    return;
  }
  // (Its windshield's edge, either ship's: glass_edge.wgsl.)
  if (mat == 43) {
    o = vec4f(glassEdge_(col, n), 1.0);
    return;
  }
  // (The Tel'tak's: teltak_lit.wgsl.)
  if (mat >= 21) {
    o = vec4f(teltak_(mat, col, n), 1.0);
    return;
  }
  // (How much of the light all round gets there: jumper_nooks.wgsl.)
  jumperNooks_(mat, n);
  // (Its hull's paint: `worn_ship` below.)
  if (mat == 0 || mat == 2 || mat == 11 || (mat >= 13 && mat <= 16)) {
    wearsHull_();
  }
  // (What it bears of the places it stood in, on its outside: ship_worn.wgsl.)
  if (!slot_ && (mat <= 2 || mat == 8 || (mat >= 13 && mat <= 16))) {
    wearsShip_(pixel(), folded_);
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
      t1_ = paintWorn_(worn_ship(col), worn_ship(edged(col)), n, 1.0, 1.0);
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
    o = vec4f(seen__ship(r * 0.22 * (fallsShip_().ambient + lamps_(n)) + glowsLow_(r * glowTint(v_hull, n)) * ((4000.0 * glowing(v_hull, n)) * shp.u_cd), 1.0), 1.0);
    return;
  }
  if (mat == 9) {
    let r: vec3f = reflects(col);
    o = vec4f(seen__ship(r * (open__ship(n) + lamps_(n) + ((3000.0 * shp.u_drive) * shp.u_cd)), 1.0), 1.0);
    return;
  }
  if (mat == 7) {
    // (A nozzle's light, white in its middle, faintly orange to its edge, as in the show's stills of it: the owner, 2026-12-30; its blue is its glow's, round it. A dark glass while
    // it is out.)
    let off: vec2f = abs(v_local_ship.xy - 0.5) * 2.0;
    // (Never by more than some whites, or an eye open to the night had its edges as white as its middle.)
    let middle: f32 = (1.0 - smoothstep(0.3, 1.1, off.x)) * (1.0 - smoothstep(0.7, 1.05, off.y));
    o = vec4f(seen__ship(reflects(col * 0.1) * (open__ship(n) + lamps_(n)) + (mix(vec3f(0.5, 0.34, 0.21), vec3f(1.3, 1.32, 1.36), middle) * 20000.0 * shp.u_glow * min(shp.u_cd, 3e-4)), 1.0), 1.0);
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
      t3_ = paintWorn_(worn_ship(col), worn_ship(col), n, 1.0, smoothstep(0.5, 0.8, dot(n, face)));
    }
    let under: vec3f = t3_;
    o = vec4f(mix(under, paint_ship(mix(gold, worn_ship(gold), 0.5), n, 1.0), top), 1.0);
    return;
  }
  let was_: vec3f = col;
  var shut_: f32 = 1.0;
  if (mat != 1) {
    col = edged(col);
    shut_ = min(dot(col, vec3f(1.0)) / max(dot(was_, vec3f(1.0)), 0.01), 1.0);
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
  o = vec4f(paintWorn_(col / max(shut_, 0.05), col, n, select(select(0.3, 0.0, slot_), 1.0, coated), select(1.0, smoothstep(0.5, 0.8, dot(n, vec3f(0.0, 0.79467, 0.60704))), mat == 2)), 1.0);
}

var<private> o: vec4f;
