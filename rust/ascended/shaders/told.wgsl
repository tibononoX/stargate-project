//! uses: bound, fromHigh, ground/ice_tones, ground/looks, ground/tones, ice, littered, made/blocks, made/cover, made/globe, made/ground, made/groundPaint, made/inputs, made/look, made/nearWaterPaint, made/pieces, made/turf, sea, soils, sums, ground/clear, textures/fallen, textures/laid_on, textures/scale, world

// The Texture Viewer's piece of ground (docs/ascended-editor-plan/09-the-texture-viewer.md): what the game's own near pass (made/near_kept) is told there in the
// place of a world's land. It is that pass cut at a few places (ascended/src/textures/cut.rs), each going on to a rule of this file.
struct Told_ {
  // Where the eye is, m from the piece's middle, along the chart's axes; the metre's mark, laid there or not.
  eye: vec4f,
  // The way through a place of its part, -1 to 1 each way, y up: x times the first, y times the second, and the third.
  ways: array<vec4f, 3>,
  // Its part of the picture: where it begins, its size, points.
  part: vec4f,
  // The kind laid, the one it meets (the same: alone; under none: the ground as its covers lay it), the ground's shape, what is shown.
  kinds: vec4i,
  // The covers their colours are of; the one of the three sizes laid alone (under none: all); whether the hexagons' edges are drawn.
  covers: vec4i,
  // How wide the border of two kinds is, m; how much of the sky is clouds; how much of the sun nothing hides; how light level ground is for the eye (none: as the
  // world's own eye has it).
  light: vec4f,
  // How far the piece reaches from its middle, m; how warm its summer and how wide its year swings, degrees C; its rain, m a year.
  place: vec4f,
  backdrop: vec4f,
  // What is laid on it: how many of the small, of the large, 0 to 1; whether its colours are read by a scale of its tone (a proposition's that asks for it); how
  // much deeper it lies over them, m.
  on: vec4f,
  // What fell on it: how much of it they were shed over, 0 to 1 (none: nothing fell); how many of them are fresh; needles, not leaves. Last: what is laid as
  // snow is ice, its colours by which scale (ascended/src/textures/proposed.rs SCALES).
  fell: vec4f,
}
@group(3) @binding(120) var<uniform> pieceTold_: Told_;
// What is laid on it, painted: the large ones' sheet, the small ones'.
@group(3) @binding(121) var u_things_: texture_2d_array<f32>;
fn onRead(uv: vec2f, layer: i32, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(u_things_, paint, uv, layer, dx, dy); }
fn onAt(uv: vec2f, layer: i32, lod: f32) -> vec4f { return textureSampleLevel(u_things_, paint, uv, layer, lod); }
// What fell on it, painted: the fresh ones' sheet, the old ones'.
@group(3) @binding(122) var u_fallen_: texture_2d_array<f32>;
fn fallenRead(uv: vec2f, layer: i32, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(u_fallen_, paint, uv, layer, dx, dy); }

// How high the piece stands there, m, and the way up there.
fn highTold_(p: vec2f) -> f32 {
  if (pieceTold_.kinds.z == 1) { return -0.57735027 * p.y; }
  if (pieceTold_.kinds.z == 2) {
    let a = p - vec2f(3.0, 0.0);
    let b = p + vec2f(3.0, 0.0);
    return 0.9 * (exp(-dot(a, a) / 5.0) - exp(-dot(b, b) / 5.0));
  }
  return 0.0;
}
fn upTold_(p: vec2f) -> vec3f {
  let e = 0.01;
  return normalize(vec3f(highTold_(p - vec2f(e, 0.0)) - highTold_(p + vec2f(e, 0.0)), 2.0 * e, highTold_(p - vec2f(0.0, e)) - highTold_(p + vec2f(0.0, e))));
}
// How far along the way the piece is met, m; under none: it is not.
fn metTold_(from_: vec3f, way: vec3f) -> f32 {
  if (pieceTold_.kinds.z == 2) {
    if (way.y > -1e-3) { return -1.0; }
    var t = max(0.0, (0.9 - from_.y) / way.y);
    let each = ((-0.9 - from_.y) / way.y - t) / 96.0;
    for (var i = 0; i < 96; i++) {
      let p = from_ + way * (t + each);
      if (p.y <= highTold_(p.xz)) { break; }
      t += each;
    }
    var half_ = 0.5 * each;
    for (var i = 0; i < 12; i++) {
      let p = from_ + way * (t + half_);
      if (p.y > highTold_(p.xz)) { t += half_; }
      half_ *= 0.5;
    }
    return t;
  }
  let k = select(0.0, -0.57735027, pieceTold_.kinds.z == 1);
  let falls = way.y - k * way.z;
  if (falls > -1e-4) { return -1.0; }
  return (k * from_.z - from_.y) / falls;
}

var<private> metAt_: vec2f;
var<private> metOff_: f32;

// In the place of what `pack` laid of the land (fromG): a place of the piece, its eye's, its slope.
fn fromTold(at: vec2f) {
  let c = (at - pieceTold_.part.xy) / pieceTold_.part.zw * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0);
  let way = normalize(pieceTold_.ways[0].xyz * c.x + pieceTold_.ways[1].xyz * c.y + pieceTold_.ways[2].xyz);
  metOff_ = metTold_(pieceTold_.eye.xyz, way);
  let rel = way * select(metOff_, 4000.0, metOff_ < 0.0 || metOff_ > 4000.0);
  let p = pieceTold_.eye.xyz + rel;
  metAt_ = p.xz;
  v_rel = rel;
  v_at = vec3f(p.x, fr.u_land.x + 40.0 + p.y, p.z);
  v_way = fr.u_chart[1];
  v_q = fr.u_chart * vec3f(p.x, 0.0, p.z);
  v_out = upTold_(p.xz);
  g_n = v_out;
  g_L = length(fwidth(v_at.xz));
  g_lie = vec3f(0.0);
  v_k = vec3f(pieceTold_.place.z, 0.2, 0.0);
  v_climate = vec2f(pieceTold_.place.y + fr.u_land.z * (v_at.y - fr.u_land.x) - v_k.x, pieceTold_.place.w);
  v_shape = vec3f(0.0);
  v_north = vec3f(0.0, 0.0, 1.0);
  v_depth = 14.0;
  v_color = vec3f(0.0);
  pieceWater_ = vec4f(-60.0, 0.0, 0.0, 0.0);
  finerOn_ = false;
}

// How much of a kind is there: all of the one laid, or as much as the border of the two leaves it, ragged.
fn shareTold_(kind: i32) -> f32 {
  var b = 0.0;
  if (pieceTold_.kinds.y != pieceTold_.kinds.x) {
    let wide = max(pieceTold_.light.x, 1e-3);
    b = smoothstep(-0.5 * wide, 0.5 * wide, v_at.x + 0.7 * wide * (same(v_at.xz / max(0.6 * wide, 0.05), 71) - 0.5));
  }
  return select(0.0, 1.0 - b, kind == pieceTold_.kinds.x) + select(0.0, b, kind == pieceTold_.kinds.y);
}
fn laidTold_() -> bool { return pieceTold_.kinds.x >= 0; }
fn coverTold_(k: i32, b: f32) -> f32 { return select(0.0, 1.0 - b, k == pieceTold_.covers.x) + select(0.0, b, k == pieceTold_.covers.y); }

// After the covers its climate gives: those of the kinds laid, and their tones; no trees, no snow of its season, none of it stony by its slope.
fn coversTold() {
  if (!laidTold_()) { return; }
  let b = select(shareTold_(pieceTold_.kinds.y), 0.0, pieceTold_.kinds.y == pieceTold_.kinds.x);
  cw0_ = coverTold_(0, b); cw1_ = coverTold_(1, b); cw2_ = coverTold_(2, b); cw3_ = coverTold_(3, b);
  cw4_ = coverTold_(4, b); cw5_ = coverTold_(5, b); cw6_ = coverTold_(6, b); cw7_ = coverTold_(7, b);
  cw8_ = coverTold_(8, b); cw9_ = coverTold_(9, b); cw10_ = coverTold_(10, b); cw11_ = coverTold_(11, b);
  cw12_ = coverTold_(12, b); cw13_ = coverTold_(13, b); cw14_ = coverTold_(14, b); cw15_ = coverTold_(15, b);
  cw16_ = coverTold_(16, b); cw17_ = coverTold_(17, b); cw18_ = coverTold_(18, b); cw19_ = coverTold_(19, b);
  cw20_ = coverTold_(20, b); cw21_ = coverTold_(21, b); cw22_ = coverTold_(22, b); cw23_ = coverTold_(23, b);
  cw24_ = coverTold_(24, b); cw25_ = coverTold_(25, b); cw26_ = coverTold_(26, b); cw27_ = coverTold_(27, b);
  cw28_ = coverTold_(28, b); cw29_ = coverTold_(29, b); cw30_ = coverTold_(30, b); cw31_ = coverTold_(31, b);
  north_ = 1.0;
  grassC_ = tonesOf(0, 0);
  leafC_ = tonesOf(0, 1);
  soilC_ = tonesOf(0, 2);
  lines_ = vec2f(0.0);
  snowNow_ = 0.0;
  woodedC_ = 0.0;
  crownsC_ = 0.0;
  stony_ = 0.0;
  bareAll_ = max(cw0_, cw1_) >= 1.0;
}
// Its grass whole where the grass is laid, a wood's floor where the litter is.
fn turfTold(turf: vec4f) -> vec4f {
  if (!laidTold_()) { return turf; }
  return vec4f(shareTold_(0), shareTold_(2), turf.zw);
}
fn bareTold_() -> f32 { return max(shareTold_(1) + shareTold_(7) + shareTold_(8) + shareTold_(9) + shareTold_(10), 1e-4); }
fn steepTold(steep: f32) -> f32 {
  let stone = shareTold_(3) + shareTold_(4);
  return select(steep, shareTold_(3) / max(stone, 1e-4), laidTold_() && stone > 0.0);
}
// Its bare ground's kinds, each whole where it is laid: never in the patches a climate lays them in.
fn soilsTold(humus: ptr<function, f32>, gravel: ptr<function, f32>, crust: ptr<function, f32>) {
  if (!laidTold_()) { return; }
  let all_ = bareTold_();
  *humus = shareTold_(7) / all_;
  *gravel = shareTold_(8) / all_;
  *crust = shareTold_(9) / all_;
}
fn mudTold(mud: f32) -> f32 { return select(mud, shareTold_(10) / bareTold_(), laidTold_()); }

// What is laid on it (textures/laid_on): in the place of the small stones the game lays there, whose rules its relief and its colours go through.
fn onTold_() -> bool { return pieceTold_.on.x + pieceTold_.on.y > 0.0; }
// (A proposition is seen by itself: neither those nor the flat flecks the game strews over its bare ground, in its world's stone's colour.)
fn aloneTold_() -> bool { return pieceTold_.on.z > 0.5; }
fn looksTold() {
  if (!aloneTold_()) { return; }
  iceGrounds_ = vec3f(0.0);
  earthLooks_ = vec3f(1.0, 0.0, 0.0);
  sandLooks_ = vec3f(1.0, 0.0, 0.0);
  rockLooks_ = vec3f(1.0, 0.0, 0.0);
  seconds_ = vec4f(0.0);
  snowOld2_ = 0.0;
}
fn topTold() {
  if (!onTold_() && !aloneTold_()) { return; }
  litter_ = 0.0;
  litterTop_ = select(0.0, ON_TOP_, onTold_());
}
fn strewnTold() -> f32 { return select(1.0, 0.0, laidTold_() && (onTold_() || aloneTold_())); }
// Its relief there, 0 to 1 of `sole` m and of as much more as what lies on it stands: `h` the ground's own, of a kind.
fn overTold(h: f32, sole: f32, p: vec2f, kind: i32, px: f32) -> f32 {
  if (!onTold_()) { return litterOver(h, sole, p); }
  return clamp((onGround(p, kind, h, sole, pieceTold_.on.xy, pieceTold_.on.w, px) + 0.5 * sole) / (sole + litterTop_), 0.0, 1.0);
}
// How a proposition is laid, in the place of the game's own way: its first face 1.7 m wide, its second 7.3 and 31 m; seen in depth by its first.
fn layerTold(own: i32, m: i32, s: i32) -> i32 { return select(own, 2 * m + min(s, 1), aloneTold_()); }
fn deepAtTold(own: i32) -> i32 { return select(own, 0, aloneTold_()); }
fn depthTold(own: f32, m: i32) -> f32 { return select(own, closeDepth_(m), aloneTold_()); }
// The ground's colour by its tone, as the game has it or by the scale, its patches with it; its two kinds, so much of the first.
fn scaledTold(c: vec3f, t: f32, a: i32, b: i32, by: f32, at: vec3f, planes: vec3f, px: f32) -> vec3f {
  if (!aloneTold_()) { return groundToned_(c, stone_, t, a, b, by, 1.0, at, planes, px); }
  let p = at.xz;
  return mix(scaledOne_(c, t, b, p, px), scaledOne_(c, t, a, p, px), by);
}
// The straw of a cover's grass: its kinds' own (`grassKinds_`, row 3: what their dead blades are standing), by their shares at this summer, as their tufts are
// picked (draw/shaders/grass/grasses.wgsl `grassKindOf`); past every kind's summers, that of the largest share.
fn strawTold_(cover: i32) -> vec3f {
  var straw = vec3f(0.0);
  var all = 0.0;
  var most = 0.0;
  var best = STRAW_;
  for (var s = 0; s < 4; s++) {
    let slot = world_.grassSlots_[max(cover, 0) * 4 + s];
    if (slot.x < 0.5) { break; }
    let own = world_.grassKinds_[(i32(slot.x + 0.5) - 1) * 8 + 3].xyz;
    if (slot.y > most) { most = slot.y; best = own; }
    let w = slot.y * smoothstep(slot.z - 1.5, slot.z + 1.5, fr.u_here.x) * (1.0 - smoothstep(slot.w - 1.5, slot.w + 1.5, fr.u_here.x));
    straw += w * own;
    all += w;
  }
  return select(best, straw / max(all, 1e-6), all > 1e-3);
}
fn scaledOne_(c: vec3f, t: f32, k: i32, p: vec2f, px: f32) -> vec3f {
  if (k == 0) { return sward_(c, soilC_, strawTold_(select(pieceTold_.covers.y, pieceTold_.covers.x, pieceTold_.kinds.x == 0)), t, p, px); }
  if (k == 5 && pieceTold_.fell.w > 0.5) { return frozen_(c, t, p, px, i32(pieceTold_.fell.w + 0.5)); }
  return scaled_(stained_(c, stone_, p, px, k), stone_, t, k);
}
fn shineTold(look: vec3f, sun: vec3f, ambient: vec3f, direct: vec3f) -> vec3f {
  if (iceShine_ <= 0.0) { return vec3f(0.0); }
  let n = normalize(mix(v_out, g_n, 0.35));
  // (Smoother than wet ground: more of the sky from low over it, and the star itself, small and bright.)
  let low = pow(1.0 - clamp(dot(n, look), 0.0, 1.0), 4.0);
  let glint = pow(max(dot(n, normalize(look + sun)), 0.0), 900.0);
  return wetShine(iceShine_, n, look, sun, ambient, direct) + iceShine_ * (0.55 * low * ambient + 1.6 * glint * direct);
}
// What lies on it, over its colour and its slopes there.
fn laidTold(c: ptr<function, vec3f>, tilt: ptr<function, vec4f>, p: vec2f, dx: vec2f, dy: vec2f, a: i32, b: i32, by: f32, px: f32) {
  if (onTold_()) { lyingTold_(c, tilt, p, dx, dy, a, b, by, px); }
  if (pieceTold_.fell.x > 0.0) {
    // (Their colour that of the woods' leaves now, on the trees.)
    let fell = felled_(*c, vec2f((*tilt).y, (*tilt).w), p, dx, dy, px, pieceTold_.fell, fr.u_tones[4 * 3 + 1], fr.u_floor);
    *c = fell.c;
    *tilt = vec4f((*tilt).x, fell.tilt.x, (*tilt).z, fell.tilt.y);
  }
}
fn lyingTold_(c: ptr<function, vec3f>, tilt: ptr<function, vec4f>, p: vec2f, dx: vec2f, dy: vec2f, a: i32, b: i32, by: f32, px: f32) {
  let kind = kindOfLook_(select(b, a, by >= 0.5));
  let own = mix(groundHeight(b, p, px), groundHeight(a, p, px), by);
  let o = onSeen(p, dx, dy, kind, own, mix(depthTold(G_DEPTH[b], b), depthTold(G_DEPTH[a], a), by), pieceTold_.on.xy, pieceTold_.on.w, px);
  let bare = *c;
  let dust = 1.04 * bare / mix(1.0, max((*tilt).x, 0.3), 0.5);
  let its = onOwn(stone_, bare, kind);
  let thing = scaled_(its, its, o.tone, 3) * o.tint;
  *c = mix(mix(bare * (1.0 - o.foot), stone_, o.through), mix(thing, dust, o.dust), o.cover);
  *tilt = vec4f((*tilt).x, mix((*tilt).yzw, vec3f(o.lean.x, 0.0, o.lean.y) * (1.0 - 0.35 * o.dust), o.cover));
}

// Its light: as much of the sun's as no cloud hides given the sky; then as strong as the eye is opened for it.
// (`lit`, as the near pass has it of level ground under a sun so high: its bands, not the sine of its height.)
fn litTold_(sine: f32) -> f32 {
  return 0.75 * (0.5 * smoothstep(-0.1, 0.9, sine) + 0.3 * smoothstep(-0.05, 0.05, sine - 0.18) + 0.3 * smoothstep(-0.05, 0.05, sine - 0.5));
}
fn lightTold(sine: f32) {
  let level_ = landDirect_ * max(sine, 0.0);
  landAmbient_ += pieceTold_.light.y * level_ * vec3f(0.97, 1.0, 1.04);
  landDirect_ *= 1.0 - pieceTold_.light.y;
  if (pieceTold_.light.w > 0.0) {
    let k = pieceTold_.light.w / max(dot(landDirect_ * litTold_(sine) * pieceTold_.light.z + landAmbient_, vec3f(0.2126, 0.7152, 0.0722)), 1e-6);
    landDirect_ *= k;
    landAmbient_ *= k;
  }
}

fn sizeTold(s: i32) -> f32 { return select(1.0, 0.0, pieceTold_.covers.z >= 0 && s != pieceTold_.covers.z); }
// How much of a place the hexagon it is most of has: under a half where two or three meet.
var<private> edge_: f32 = 1.0;
fn edgeTold(w: vec3f) { edge_ = min(edge_, max(w.x, max(w.y, w.z))); }
