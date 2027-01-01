// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls/ship, glass_edge, jumper_lit, jumper_nooks, made/flora, made/globe, metal, ship, ship_worn, teltak_lit

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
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
  // (What gives its own light, or none of the two below.)
  if (mat == 18) {
    o = vec4f(seen__ship(reflects(col) * ((open__ship(n) + lamps_(n)) * 0.5 + (vec3f(20000.0) * shp.u_cd) * shp.u_head), 1.0), 1.0);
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
  // What the rest is, its light asked for at the end, at one place for each of the two it may have, the world's and its rooms': asked for by each material, the compiler copied it in
  // some ten times over (2027-01-01).
  let coated: bool = mat == 0 || mat == 2 || mat == 14 || mat == 15 || mat == 16;
  // Its paint: as it was before its seams were darkened (`paintWorn_`), as it is; how it shines; how much it bears of what lies on it; what is laid over it, and how much of that.
  var was_: vec3f = col;
  var sheen: f32 = 0.0;
  var takes: f32 = 0.0;
  var top: f32 = 0.0;
  // (How much of it its rooms light, in place of the world: all or none, but for the ramp's edge as it opens.)
  var within: f32 = 0.0;
  var near: vec2f = vec2f(0.0);
  var hold: bool = false;
  // (That edge's two, the hull's and the ramp's.)
  var ramps: vec3f = col;
  let out: vec3f = n;
  if (mat == 20) {
    col *= 0.8 + 0.3 * fbm_ship(v_at.xz * 1.4);
    col = mix(col, vec3f(0.5, 0.42, 0.28), smoothstep(0.62, 0.75, fbm_ship(v_at.xz * 0.6 + 4.0)) * 0.5);
  } else if (mat == 4 || mat == 6 || mat == 10) {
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
    within = 1.0;
    ramps = col;
    near = select(vec2f(0.0), v_local_ship.xy, v_local_ship.x < 400.0);
  } else if (mat == 11) {
    within = 1.0;
    hold = true;
    sheen = 1.0;
    ramps = worn_ship(col);
  } else if (mat == 12) {
    within = 1.0;
    hold = v_hull.z < -2.622826178072111;
    sheen = 2.0;
    ramps = holed(col, v_local_ship.xy);
  } else if (mat == 13) {
    // (Shut, an edge of the hull like the others; as it opens, the ramp's own light.)
    within = smoothstep(0.02, 0.3, shp.u_turn.w);
    hold = true;
    sheen = 1.0;
    takes = 1.0;
    ramps = worn_ship(col);
    was_ = ramps;
    col = worn_ship(edged(col));
  } else if (mat == 2 && v_local_ship.x < 400.0 && abs(v_how_ship.y) < 0.5) {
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
    top = smoothstep(0.35, 0.65, look_u_glyphs(((v_local_ship.xy + shift) - corner) / size, lod).x);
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
    sheen = 1.0;
    if (side_ship > 0.5) {
      let wall: vec3f = normalize(-(g.x * vec3f(1.0, 0.0, 0.0) + g.y * up) * 4.0 + face * 0.3);
      col = mix(GLYPHS_GOLD_, worn_ship(GLYPHS_GOLD_), 0.5) * 0.5;
      n = select(n, wall, length(g) > 1e-3);
    } else {
      takes = smoothstep(0.5, 0.8, dot(n, face));
      col = worn_ship(col);
    }
    was_ = col;
  } else {
    var shut_: f32 = 1.0;
    if (mat != 1) {
      col = edged(col);
      shut_ = min(dot(col, vec3f(1.0)) / max(dot(was_, vec3f(1.0)), 0.01), 1.0);
    }
    if (coated) {
      col = select(worn_ship(col), mix(col, worn_ship(col), 0.5), mat == 16);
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
    was_ = col / max(shut_, 0.05);
    sheen = select(select(0.3, 0.0, slot_), 1.0, coated);
    takes = select(1.0, smoothstep(0.5, 0.8, dot(n, vec3f(0.0, 0.79467, 0.60704))), mat == 2);
  }
  var lit: vec3f = vec3f(0.0);
  if (within < 1.0) {
    lit = paintWorn_(was_, col, n, sheen, takes);
  }
  if (within > 0.0) {
    lit = mix(lit, within_ship(ramps, n, hold, sheen, near), within);
  }
  if (top > 0.0) {
    lit = mix(lit, paint_ship(mix(GLYPHS_GOLD_, worn_ship(GLYPHS_GOLD_), 0.5), out, 1.0), top);
  }
  if (mat == 20) {
    lit += col * vec3f(1.0, 0.95, 0.82) * pool_ship(v_at);
  }
  o = vec4f(lit, 1.0);
}
// The gold of the signs on the windshield's frame.
const GLYPHS_GOLD_: vec3f = vec3f(0.47, 0.41, 0.3);

var<private> o: vec4f;
