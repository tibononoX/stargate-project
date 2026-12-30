//! uses: bound, cave, falls, falls/lamps, falls/leaves, falls/shade, falls/suns, made/blocks, made/globe, made/strewn, stones/faced, stones/looked

// A picture laid on it from three sides, each where it faces (`n`, sharpened), the one that stands higher showing where two meet: its tone about its own mean, how it climbs.
fn caveLaid_(at: vec3f, dx: vec3f, dy: vec3f, n: vec3f, layer: i32, wide: f32) -> vec4f {
  var w: vec3f = pow(abs(n), vec3f(5.0));
  w /= w.x + w.y + w.z;
  let a: Side_ = sideOf_(at, dx, dy, vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), vec2f(0.13, 0.71), layer, wide);
  var high: vec3f = vec3f(facedHigh_);
  let b: Side_ = sideOf_(at, dx, dy, vec3f(0.8, 0.0, 0.6), vec3f(-0.6, 0.0, 0.8), vec2f(0.47, 0.29), layer, wide);
  high.y = facedHigh_;
  let c: Side_ = sideOf_(at, dx, dy, vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), vec2f(0.83, 0.05), layer, wide);
  high.z = facedHigh_;
  w = max(w - 0.1, vec3f(0.0)) * exp(6.0 * (high - 0.5));
  w /= w.x + w.y + w.z;
  let mean: f32 = look_u_looks(vec3f(0.5, 0.5, f32(layer)), 9.0).x;
  return vec4f(w.x * a.climb + w.y * b.climb + w.z * c.climb, w.x * a.tone + w.y * b.tone + w.z * c.tone - mean);
}

// Whether the sun's light comes in to a place of the cave through its mouth or a hole in its roof (`to`: its way, in the cave): where the line to it goes through the oval, its edge as soft as the
// sun is wide from there, and ragged a little.
fn caveSun_(c: Open, at: vec3f, to: vec3f, ragged: f32) -> f32 {
  let n: vec3f = cross(c.wide.xyz, c.tall.xyz);
  let long: f32 = length(n);
  if (long < 1e-9) {
    return 0.0;
  }
  let far: f32 = dot(c.mouth.xyz - at, n) / long;
  let falls: f32 = dot(to, n) / long;
  // (A place already past it stands in the open, one the sun looks away from has none.)
  if (far * falls <= 0.0) {
    return select(0.0, 1.0, abs(far) < 0.3 || far * n.y < 0.0);
  }
  let t: f32 = far / falls;
  let q: vec3f = at + to * t - c.mouth.xyz;
  let off: f32 = length(vec2f(dot(q, c.wide.xyz), dot(q, c.tall.xyz))) + 0.12 * (ragged - 0.5);
  let soft: f32 = 0.03 + 0.012 * t * max(length(c.wide.xyz), length(c.tall.xyz));
  return 1.0 - smoothstep(1.0 - soft, 1.0 + soft, off);
}

// A cave's inside. Limestone's: pale walls, stone that ran down them in straight streaks where it drips, brown clay on its floor; its stones that dripped (told so much land
// over them, desk/src/caved.rs `DRIPPED`), white to rusty, wet. A lava tube's: dark lava, smooth and a little glazed on its walls, in long low lines where the flow stood; rough on its roof; its floor under dust. Lit by as much
// of the sky as its corner sees, and by whatever lamp is there.
@fragment
fn pixels(in: CaveSeen) -> @location(0) vec4f {
  grainAt_ = in.at.xy;
  let c = &cavesOf[in.which];
  let n0: vec3f = normalize(in.out);
  let dx: vec3f = dpdx(in.spot);
  let dy: vec3f = dpdy(in.spot);
  let px: f32 = max(length(dx), length(dy));
  rockPx_ = px;
  let own: f32 = (*c).how.z;
  let q: vec3f = in.spot + 19.0 * vec3f(own, fract(own * 7.31), fract(own * 23.17));
  let broad: vec4f = rockRelief(q, 0.35);
  let mid: vec4f = rockRelief(q, 1.9);
  // (What of it would stand out of the land, by its mouth, is not there. The earth spilt from its floor over the grass, told as -100 to -101, ends ragged:
  // world/src/caves/walled.rs `SPILLS`.)
  let ends_: f32 = -100.2 - 0.75 * smoothstep(0.3, 0.7, 0.5 * (broad.x + mid.x));
  if (in.told.y < select(-0.082, ends_, in.told.y < -99.0)) {
    discard;
  }
  // (Its lines run along it, a hand's width apart or so, on its walls alone.)
  let side: f32 = 1.0 - smoothstep(0.35, 0.8, abs(n0.y));
  // (Limestone's run down.)
  let lime: bool = (*c).right.w > 0.5;
  let runs: vec3f = select(vec3f(0.12, 1.0, 0.12), vec3f(1.0, 0.1, 1.0), lime);
  let lines: vec4f = rockRelief(q * runs, 3.2);
  let drips: f32 = step(75.0, in.told.y);
  // (Where water ran and left its stone: straight down, a hand to a metre wide. A broad noise cut at a level drew wavy bands.)
  let fell: vec4f = rockRelief(q * vec3f(1.0, 0.05, 1.0), 0.8);
  let ran: f32 = max(drips, select(0.0, side * (*c).up.w * smoothstep(0.46, 0.64, fell.x + 0.12 * (broad.x - 0.5) + 0.3 * (lines.x - 0.5)), lime));
  let roof: f32 = smoothstep(0.25, 0.7, -n0.y + 0.5 * (broad.x - 0.5));
  let floor_: f32 = smoothstep(0.45, 0.85, n0.y);

  var tone: f32 = 0.0;
  var climb: vec3f = 0.5 * (mid.yzw - 0.5);
  let layer: i32 = i32(round(select((*c).rock.w, (*c).how.x, roof > 0.5)));
  if (layer >= 0) {
    let laid: vec4f = caveLaid_(q, dx, dy, n0, layer, 1.7);
    tone = laid.w;
    climb += laid.xyz * mix(0.7, 1.2, roof);
  }
  climb += side * select(0.8, 0.7 * ran, lime) * (lines.yzw - 0.5) * runs;
  var n: vec3f = normalize(n0 - climb + n0 * dot(n0, climb));
  var col: vec3f = (*c).rock.xyz * (1.0 + 1.2 * tone + 0.3 * (broad.x - 0.5) + side * select(0.22, 0.05, lime) * (lines.x - 0.5));
  let dripped: vec3f = mix(vec3f(0.82, 0.77, 0.67), vec3f(0.55, 0.36, 0.23), clamp(0.75 * (*c).back.w + 0.7 * (broad.x - 0.5), 0.0, 1.0));
  col = mix(col, dripped * (1.0 + 0.35 * (lines.x - 0.5) + 0.4 * tone), ran);
  // Dust on its floor, on its ledges and in its hollows, thinner by the wall.
  let settles: f32 = smoothstep(0.35, 0.75, n.y + 0.45 * (mid.x - 0.5) + 0.35 * (broad.x - 0.5) - 0.5 * tone) * (*c).dust.w * (1.0 - 0.85 * drips);
  col = mix(col, (*c).dust.xyz * (1.0 + 0.35 * tone + 0.2 * (mid.x - 0.5)), settles);
  n = normalize(mix(n, n0, 0.6 * settles * floor_));
  // The season's snow, where it falls in: on what lies flat under the open sky, thinner towards the dark, its edge ragged.
  // (In patches as it goes.)
  let lies_: f32 = smoothstep(0.0, 0.2, 1.2 * (*c).at.w - 0.6 * (1.0 - broad.x) - 0.3 * (1.0 - mid.x));
  let snow_: f32 = lies_ * smoothstep(0.3, 0.6, in.told.x + 0.25 * (broad.x - 0.5) + 0.12 * (mid.x - 0.5)) * smoothstep(0.35, 0.7, n.y + 0.3 * (mid.x - 0.5));
  col = mix(col, fr.u_snow, snow_);
  if (fr.u_albedo > 0.5) {
    return vec4f(min(col, vec3f(1.0)), 1.0);
  }

  let to: mat3x3f = mat3x3f((*c).right.xyz, (*c).up.xyz, (*c).back.xyz);
  let face: vec3f = to * n;
  let rel: vec3f = in.on - fr.u_eyeAt;
  let way: vec3f = normalize(rel);
  let has: vec3f = reflects(min(col, vec3f(1.0)));
  let l: Falls_ = fallsHere_();
  let open_: f32 = max(caveSun_((*c).open[0], in.spot, l.to * to, broad.x), caveSun_((*c).open[1], in.spot, l.to * to, broad.x)) * openAt(in.on, face) * in.shine.w;
  // (What sees the mouth sees its floor in the sun as well, and is lit by that.)
  let sees: f32 = pow(in.told.x, 0.85);
  let given: vec3f = reflects((*c).dust.xyz) * l.direct * max(dot((*c).up.xyz, l.to), 0.0) * in.shine.w;
  var lit: vec3f = has * (plainLit_(l, sees, max(dot(face, l.to), 0.0), open_, l.ground * sees, face.y) + given * sees);
  // Its glaze: the lamp's own light come back at a low look, on its bare walls.
  let fallen_: vec3f = lampsFall_(rel, face, 0.0, vec3f(0.0));
  let low: f32 = 1.0 - max(dot(-way, face), 0.0);
  lit += fallen_ * (has + (*c).how.y * (1.0 + 1.5 * ran) * (1.0 - settles) * (0.02 + 0.2 * low * low * low * low * low));
  // (The air before it is lit by as much of the day as comes in to it, or to the eye.)
  return vec4f(dithered(asSeen(lit * in.shine.xyz + in.air.xyz * max((*c).how.w, min(in.told.x, 1.0)))), 1.0);
}
