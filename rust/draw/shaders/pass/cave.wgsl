//! uses: bound, cave, cave_mouth, cave_skin, falls, falls/lamps, falls/leaves, falls/shade, falls/suns, made/blocks, made/globe, made/strewn, stones/faced, stones/looked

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

// Which of its beds a place is in, so high in them, and how far it is from the joint under it and over it, m.
fn caveBed_(which: u32, b: f32) -> vec3f {
  let c = &cavesOf[which];
  var lo: i32 = 0;
  var hi: i32 = 126;
  while (lo < hi) {
    let k: i32 = (lo + hi + 1) >> 1u;
    if ((*c).ends[k >> 2u][k & 3] <= b) { lo = k; } else { hi = k - 1; }
  }
  return vec3f(f32(lo), b - (*c).ends[lo >> 2u][lo & 3], (*c).ends[(lo + 1) >> 2u][(lo + 1) & 3] - b);
}
// A wall as it is lit: its colour as it is seen; its way out, in the cave; how much of what falls on it from all round gets into its hollows, how much of a lamp's gets
// past what stands before it; how rough it is, for the glint a lamp leaves on it (none: 0).
struct Wall_ {
  col: vec3f,
  n: vec3f,
  shade: f32,
  lit: f32,
  rough: f32,
  high: f32,
}
// One of its own rock, seen in depth (cave_skin.wgsl): `lies` the way out of its triangle as it lies on the chart, `lamp` the way to the lamp from there, in the cave.
fn caveWorn_(in: CaveSeen, n0: vec3f, dx: vec3f, dy: vec3f, lies: vec3f, lamp: vec3f) -> Wall_ {
  let c = &cavesOf[in.which];
  let to: mat3x3f = mat3x3f((*c).right.xyz, (*c).up.xyz, (*c).back.xyz);
  let grown: f32 = step(75.0, in.told.y);
  // (Its face turned as it wandered: by how the triangle it is of lies now, and lay.)
  let was: vec3f = normalize(cross(dx, dy));
  let now: vec3f = normalize(lies * to);
  let turned: vec3f = 0.7 * (now * sign(dot(now, was)) - was) * sign(dot(was, n0));
  // (Its edges worn, here and there.)
  let worn: f32 = (1.0 - grown) * clamp(0.3 + 2.2 * (rockRelief(in.spot, 1.7).x - 0.5) + 2.6 * (rockRelief(in.spot + 5.0, 7.0).x - 0.5), 0.0, 1.0);
  let rel: vec3f = in.on - fr.u_eyeAt;
  let n: vec3f = skinFaced_(normalize(mix(n0, normalize(in.soft), worn)), was, normalize(rel) * to);
  let bed: vec3f = caveBed_(in.which, in.spot.y + dot(in.spot.xz, (*c).beds.xy));
  let r: Rocky_ = Rocky_((*c).beds.z, (*c).how.z, (*c).beds.w, (*c).back.w, bed.x, bed.y, bed.z, grown, 1.0 - (*c).right.w, clamp((in.told.y - 100.0) / 50.0, 0.0, 1.0), turned, reflects((*c).rock.xyz));
  let s: Skin_ = skin_(in.spot, n, dx, dy, normalize(rel) * to, length(rel), lamp, r);
  return Wall_(pow(clamp(s.colour, vec3f(0.0), vec3f(1.0)), vec3f(1.0 / 2.2)), s.n, s.shade, s.lit, s.rough, s.high);
}
// Which way the day comes in to a place from: its mouth and a hole in its roof, the larger and the nearer the more.
fn caveFrom_(a: Open, b: Open, at: vec3f) -> vec3f {
  let one: vec3f = a.mouth.xyz - at;
  let two: vec3f = b.mouth.xyz - at;
  let wide: f32 = length(cross(a.wide.xyz, a.tall.xyz));
  let other: f32 = length(cross(b.wide.xyz, b.tall.xyz));
  let by: vec2f = vec2f(select(0.0, 1.0 / (wide * dot(one, one)), wide > 1e-9), select(0.0, 1.0 / (other * dot(two, two)), other > 1e-9));
  let to: vec3f = by.x * normalize(one) + by.y * normalize(two);
  return to / max(length(to), 1e-9);
}
// What of a lamp's light a wall sends back as a glint: `l` the way to it, `way` from the eye, `face` its way out, `a` how rough it is.
fn caveGlint_(l: vec3f, way: vec3f, face: vec3f, rough: f32) -> f32 {
  let h: vec3f = normalize(l - way);
  let nl: f32 = max(dot(face, l), 0.0);
  let nv: f32 = max(dot(face, -way), 0.05);
  let nh: f32 = max(dot(face, h), 0.0);
  let a: f32 = rough * rough;
  let q: f32 = nh * nh * (a * a - 1.0) + 1.0;
  let spread: f32 = a * a / (q * q);
  return nl * min(spread * (0.04 + 0.96 * pow(1.0 - max(dot(h, -way), 0.0), 5.0)) / (4.0 * mix(nl, 1.0, 0.5 * a) * mix(nv, 1.0, 0.5 * a) + 1e-3), 6.0);
}

// A cave's old paint, its rock's colour and a picture laid on it: a lava tube's, and limestone's till its own rock's pictures are painted.
struct Painted_ {
  col: vec3f,
  n: vec3f,
  ran: f32,
  settles: f32,
}
fn cavePainted_(in: CaveSeen, q: vec3f, n0: vec3f, dx: vec3f, dy: vec3f, broad: vec4f, mid: vec4f) -> Painted_ {
  let c = &cavesOf[in.which];
  // (Its lines run along it, a hand's width apart or so, on its walls alone.)
  let lime: bool = (*c).right.w > 0.5;
  // (A tube's are its lining's: none where its face stands in the open, broken.)
  let side: f32 = (1.0 - smoothstep(0.35, 0.8, abs(n0.y))) * select(1.0 - smoothstep(0.12, 0.4, in.told.x), 1.0, lime);
  // (Limestone's run down.)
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
  return Painted_(col, n, ran, settles);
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
  let lies: vec3f = cross(dpdx(in.on), dpdy(in.on));
  let px: f32 = max(length(dx), length(dy));
  rockPx_ = px;
  let own: f32 = (*c).how.z;
  let q: vec3f = in.spot + 19.0 * vec3f(own, fract(own * 7.31), fract(own * 23.17));
  let broad: vec4f = rockRelief(q, 0.35);
  let mid: vec4f = rockRelief(q, 1.9);
  // (What of it would stand out of the land, by its mouth, is not there. The earth spilt from its floor over the grass, told as -100 to -101, ends ragged:
  // world/src/caves/lids.rs `SPILLS`.)
  let ends_: f32 = -100.2 - 0.75 * smoothstep(0.3, 0.7, 0.5 * (broad.x + mid.x));
  if (in.told.y < select(-0.082, ends_, in.told.y < -99.0)) {
    discard;
  }
  let to: mat3x3f = mat3x3f((*c).right.xyz, (*c).up.xyz, (*c).back.xyz);
  let rel: vec3f = in.on - fr.u_eyeAt;
  let own_: bool = (*c).beds.z >= 0.0 && in.told.y > -99.0;
  let lamp: vec3f = normalize(torch_.torchAt_.xyz - rel);
  var n: vec3f = n0;
  var col: vec3f = vec3f(0.0);
  var ran: f32 = 0.0;
  var settles: f32 = 0.0;
  var wall: Wall_ = Wall_(col, n, 1.0, 1.0, 0.0, 0.5);
  if (own_) {
    wall = caveWorn_(in, n0, dx, dy, lies, lamp * to);
    n = wall.n;
    col = wall.col;
  } else {
    let p: Painted_ = cavePainted_(in, q, n0, dx, dy, broad, mid);
    n = p.n;
    col = p.col;
    ran = p.ran;
    settles = p.settles;
  }
  let earth_: bool = in.told.y < -99.0;
  var outside: Out_ = Out_(col, n, 0.0);
  if (in.told.y < 75.0) {
    outside = caveOut_(in.which, col, n, n0, in.spot, dx, dy, in.told, in.on.xz, wall.high, earth_);
    col = outside.col;
    n = outside.n;
    wall.shade = mix(wall.shade, 1.0, outside.ground);
    wall.lit = mix(wall.lit, 1.0, outside.ground);
    wall.rough = mix(wall.rough, 1.0, outside.ground);
  }
  // The season's snow, where it falls in: on what lies flat under the open sky, thinner towards the dark, its edge ragged.
  // (In patches as it goes.)
  let lies_: f32 = smoothstep(0.0, 0.2, 1.2 * (*c).at.w - 0.6 * (1.0 - broad.x) - 0.3 * (1.0 - mid.x));
  let snow_: f32 = lies_ * smoothstep(0.3, 0.6, in.told.x + 0.25 * (broad.x - 0.5) + 0.12 * (mid.x - 0.5)) * smoothstep(0.35, 0.7, n.y + 0.3 * (mid.x - 0.5));
  col = mix(col, fr.u_snow, snow_);
  if (fr.u_albedo > 0.5) {
    return vec4f(min(col, vec3f(1.0)), 1.0);
  }

  let face: vec3f = to * n;
  let way: vec3f = normalize(rel);
  let has: vec3f = reflects(min(col, vec3f(1.0)));
  let l: Falls_ = fallsHere_();
  // (Near the land's own height by its mouth it has the sun as the land has: its oval is narrower than the bowl it lies in, and a dark lip was left all round.)
  let lip_: f32 = smoothstep(0.35, 0.6, in.told.x) * (1.0 - smoothstep(1.2, 3.0, in.told.y));
  let open_: f32 = max(lip_, max(caveSun_((*c).open[0], in.spot, l.to * to, broad.x), caveSun_((*c).open[1], in.spot, l.to * to, broad.x))) * openAt(in.on, face) * in.shine.w;
  // (What sees the mouth sees its floor in the sun as well, and is lit by that.)
  var sees: f32 = pow(in.told.x, 0.85);
  // (By its worn face, where its corners tell it by its own alone: with the lamp off its relief was gone.)
  if (own_) {
    let from_: vec3f = caveFrom_((*c).open[0], (*c).open[1], in.spot);
    sees *= clamp((1.0 + 0.95 * dot(n, from_)) / (1.0 + 0.95 * dot(n0, from_)), 0.25, 1.35);
  }
  let given: vec3f = reflects((*c).dust.xyz) * l.direct * max(dot((*c).up.xyz, l.to), 0.0) * in.shine.w;
  var lit: vec3f = has * wall.shade * (plainLit_(l, sees, max(dot(face, l.to), 0.0), open_, l.ground * sees, face.y) + given * sees);
  // (The land's ground there lit as the land is, so that none sees where the one ends.)
  lit = mix(lit, bankLit_(col, face, open_), outside.ground * smoothstep(0.6, 0.95, in.told.x));
  // Its glaze: the lamp's own light come back at a low look, on its bare walls.
  let fallen_: vec3f = wall.lit * lampsFall_(rel, face, 0.0, vec3f(0.0));
  let low: f32 = 1.0 - max(dot(-way, face), 0.0);
  if (own_) {
    lit += fallen_ * has + wall.lit * (1.0 - snow_) * caveGlint_(lamp, way, face, wall.rough) * torchOn(rel, lamp, 0.0);
  } else {
    lit += fallen_ * (has + (*c).how.y * (1.0 + 1.5 * ran) * (1.0 - settles) * (0.02 + 0.2 * low * low * low * low * low));
  }
  // (The air before it is lit by as much of the day as comes in to it, or to the eye.)
  return vec4f(dithered(asSeen(lit * in.shine.xyz + in.air.xyz * max((*c).how.w, min(in.told.x, 1.0)))), 1.0);
}
