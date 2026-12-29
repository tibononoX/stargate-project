//! uses: cutaway

// A spot of its rooms as it was left (`pass/cut_room.wgsl`): 0, nothing is there.
struct CutSpot {
  way: vec3f,
  high: f32,
  what: f32,
  bright: f32,
}
fn spot_(p: vec2i) -> CutSpot {
  let t = textureLoad(u_cutRooms, clamp(p, vec2i(0), vec2i(textureDimensions(u_cutRooms)) - 1), 0);
  let what = floor(0.5 * t.w);
  if (what < 0.5) {
    return CutSpot(vec3f(0.0), 0.0, 0.0, 0.0);
  }
  return CutSpot(cutWay_(t.xy), t.z, what, t.w - 2.0 * what);
}
fn hull_(p: vec2i) -> f32 {
  return textureLoad(u_cutHull, clamp(p, vec2i(0), vec2i(textureDimensions(u_cutHull)) - 1), 0).r;
}
// What its lamps give a place of it so turned: how much, and of what colour. Each room's own, and what goes through the door between them as far as that is open.
fn lamps_(at: vec3f, n: vec3f) -> vec4f {
  var sum = vec4f(0.0);
  let door = cut.wall.y * cut.wall.z;
  for (var i = 0u; i < 16u; i++) {
    let l = cut.lamps[i];
    var k = l.w;
    if (k <= 0.0) { continue; }
    if ((l.z - cut.wall.x) * (at.z - cut.wall.x) < 0.0) {
      let x = mix(l.x, at.x, (cut.wall.x - l.z) / (at.z - l.z));
      k *= (1.0 - smoothstep(door - 0.06, door + 0.02, abs(x))) * step(0.02, cut.wall.z);
    }
    let d = l.xyz - at;
    let far = dot(d, d);
    let g = k * (0.3 + 0.7 * max(0.0, dot(d / sqrt(max(far, 1e-6)), n))) / (cut.tints[i].w + far);
    sum += vec4f(cut.tints[i].rgb, 1.0) * g;
  }
  return sum;
}
// What its headlight throws before its nose, by the game's own beam: its core 8 degrees either way, its spill 30, a quarter as bright (desk's HEADLAMP).
fn beam_(here: vec2f) -> f32 {
  let out = here.x - cut.head.x;
  if (cut.beam.w <= 0.0 || out <= 0.0) { return 0.0; }
  let turn = degrees(atan2(max(0.0, abs(here.y) - cut.head.y), out + 0.05));
  let sides = smoothstep(0.0, 0.10, cut.head.y - abs(here.y) + 0.10 + 0.6 * out);
  let room = cut.see.x + 1.0 / cut.see.z - cut.head.x;
  return (0.62 * exp(-pow(turn / 8.0, 2.0)) + 0.34 * exp(-pow(turn / 22.0, 2.0))) * sides * exp(-0.55 * out) * (1.0 - smoothstep(0.55, 1.0, out / room)) * cut.beam.w;
}
// A place of its pictures, as light: premultiplied.
fn lit_(p: vec2i, uv: vec2f) -> vec4f {
  let a = spot_(p);
  let line = cut.line.rgb;
  // (Its hull's outline, from its shade.)
  let hin = hull_(p);
  var h = 0.0;
  for (var i = 0u; i < 8u; i++) {
    let t = 0.7854 * f32(i);
    h += 0.125 * hull_(p + vec2i(floor(0.5 + 2.0 * vec2f(cos(t), sin(t)))));
  }
  let rim = smoothstep(0.02, 0.3, h) * (1.0 - smoothstep(0.7, 0.98, h));
  // (Its edges: where what is beside it is higher or lower, or turned another way.)
  var edge = 0.0;
  var bend = 0.0;
  for (var i = 0u; i < 4u; i++) {
    let to = vec2i(select(1, 0, i == 1u), select(select(1, -1, i == 3u), 0, i == 0u));
    let q = spot_(p + to);
    let r = spot_(p - to);
    var gap = abs(q.high + r.high - 2.0 * a.high);
    var turn = 1.0 - dot(q.way, r.way);
    if ((q.what > 0.5) != (r.what > 0.5)) { gap = 1.0; }
    if (q.what < 0.5 && r.what < 0.5) { turn = 0.0; }
    edge = max(edge, smoothstep(0.05, 0.22, gap));
    bend = max(bend, smoothstep(0.12, 0.7, turn));
  }
  // (Wider than the map in places, it goes out before the map's sides: no side of a box is seen.)
  let to_side = min(uv, 1.0 - uv) * vec2f(textureDimensions(u_cutRooms));
  let whole = smoothstep(0.0, 0.12 * f32(textureDimensions(u_cutRooms).y), min(to_side.x, to_side.y));
  var col = whole * (mix(line, cut.pick.rgb, cut.line.w) * rim * mix(0.22, 0.75, cut.line.w) + line * 0.04 * hin);
  var cover = whole * (0.35 * hin + 0.2 * rim);
  let flat_ = cut.see.xy + vec2f(2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y) / cut.see.zw;
  if (a.what > 0.5) {
    // (Where it is, from its height: the eye over the middle.)
    let on = cut.see.xy + (flat_ - cut.see.xy) * (CUT_HIGH_ - a.high) / CUT_HIGH_;
    let n = a.way;
    let e = lamps_(vec3f(on.y, a.high, on.x), n);
    let lit = 1.0 - exp(-2.2 * e.w);
    let tone = e.rgb / max(e.w, 1e-4);
    let face = 0.35 + 0.65 * max(0.0, dot(n, normalize(vec3f(0.45, 0.8, -0.35))));
    let fill = (0.055 + 0.075 * clamp(a.high / 1.4, 0.0, 1.0)) * face + 0.06 * a.bright * face;
    var body = line * fill + mix(line, tone, 0.82) * lit * (0.30 + 0.70 * a.bright) * (0.45 + 0.55 * face);
    let drawn = max(0.95 * edge, 0.42 * bend);
    var stroke = mix(line, mix(line, tone, 0.45), lit) * drawn * (0.55 + 0.55 * lit) * cut.pick.w;
    // (A room without air: its light gone from it, striped on the slant.)
    let airless = select(cut.airs.y, cut.airs.x, on.x > cut.wall.x) * step(a.what, 1.5);
    if (airless > 0.0) {
      let stripe = smoothstep(0.26, 0.34, abs(fract((flat_.x + flat_.y) * cut.airs.z) - 0.5));
      body = mix(body, 0.4 * body + cut.wrong.rgb * (0.05 + 0.34 * stripe * (1.0 - smoothstep(0.5, 1.3, a.high))), airless);
      stroke = mix(stroke, 0.7 * mix(stroke, cut.wrong.rgb * drawn, 0.5), airless);
    }
    if (a.what > 1.5) {
      let door = cut.doors[u32(a.what) - 2u];
      let c = select(mix(vec3f(0.9), cut.open.rgb, door.y), cut.wrong.rgb, door.x > 0.5);
      body = 0.35 * body + c * (0.07 + 0.10 * door.z + 0.10 * face);
      stroke = c * drawn * (0.8 + 0.4 * door.z);
    }
    col = body + stroke;
    cover = max(cover, 0.82);
  } else if (edge > 0.01) {
    let drawn = max(0.95 * edge, 0.42 * bend);
    col = max(col, line * drawn * 0.55 * cut.pick.w);
    cover = max(cover, 0.6 * drawn);
  }
  let beam = beam_(flat_);
  col += cut.beam.rgb * beam;
  cover = max(cover, 0.5 * beam);
  // (It forms from its tail to its nose, a bright line where it has come to.)
  let come = mix(cut.see.x - 1.0 / cut.see.z - 0.4, cut.see.x + 1.0 / cut.see.z + 0.4, cut.how.w);
  let there = 1.0 - smoothstep(come - 0.35, come + 0.05, flat_.x);
  let front = select(0.0, exp(-9.0 * abs(flat_.x - come)) * cover, cut.how.w < 0.999);
  return min(vec4f(col * there + line * front * 0.8, cover * there), vec4f(1.0));
}
// Its picture: four places of the others to a pixel of it.
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let size = vec2f(textureDimensions(u_cutRooms));
  var o = vec4f(0.0);
  for (var k = 0; k < 4; k++) {
    let p = 2 * vec2i(floor(at.xy)) + vec2i(k & 1, k >> 1u);
    o += 0.25 * lit_(p, (vec2f(p) + 0.5) / size);
  }
  return o;
}
