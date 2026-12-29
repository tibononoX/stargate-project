//! uses: pressing

// What grows gives way to a ship that lies or hovers on it, by the shape of that one's underside, and stays down a while where it lay (docs/rust-plan/16-flying-better/10-what-a-ship-presses-down.md).
// The ships' soles (sim/src/craft/sole.rs), two layers each, its way in shut and open: how high its underside is over the ground, how far off its outline (under 0: under it), which way is out.
@group(3) @binding(151) var u_soles: texture_2d_array<f32>;

// How high it may stand there, m; how far under what presses it the most, m (under 0), and which way is out of that; how far off the nearest ship's side it is, m (9: none by it), and which way is away.
struct Pressed_ {
  high: f32,
  under: f32,
  out: vec2f,
  off: f32,
  away: vec2f,
}
struct Sole_ {
  high: f32,
  off: f32,
  out: vec2f,
}
fn soleAt_(on: vec2i, layer: i32) -> Sole_ {
  let s: vec4f = textureLoad(u_soles, on, layer, 0) * 255.0;
  // (Nothing over it: as high as nothing here grows.)
  return Sole_(select(0.01 * s.x - 0.2, 6.0, s.x > 254.5), 0.012 * (s.y - 128.0), (s.zw - 128.0) / 127.0);
}
// What grows at `at` on its ground, `tall` m. `lasts`: whether a print keeps it down too.
fn pressedHere_(at: vec3f, tall: f32, lasts: bool) -> Pressed_ {
  var all_: Pressed_ = Pressed_(tall, 9.0, vec2f(0.0), 9.0, vec2f(0.0));
  if (presses_.many.x < 0.5 || distance(at.xz, presses_.round.xy) > presses_.round.z) { return all_; }
  for (var k: i32 = 0; k < i32(presses_.many.x); k++) {
    let p: Press = presses_.each[k];
    let there: bool = p.up.w > 1.5;
    let off: vec3f = vec3f(at.x - p.at.x, select(0.0, at.y - p.at.y, there), at.z - p.at.z);
    if (dot(off.xz, off.xz) > p.nose.w * p.nose.w || !(there || lasts)) { continue; }
    let on: vec2f = onSole_(p, off);
    if (any(on < vec2f(0.0)) || any(on >= SOLE_)) { continue; }
    var s: Sole_ = soleAt_(vec2i(on), i32(p.at.w));
    if (p.port.w > 0.0) {
      let o: Sole_ = soleAt_(vec2i(on), i32(p.at.w) + 1);
      s = Sole_(mix(s.high, o.high, p.port.w), mix(s.off, o.off, p.port.w), mix(s.out, o.out, p.port.w));
    }
    let out: vec2f = p.port.xz * s.out.x + p.nose.xz * s.out.y;
    let up: f32 = dot(p.up.xyz, off);
    // (A finger under it. Where one lay, no flatter than grass lies.)
    let under: f32 = (s.high - up) / max(p.up.y, 0.3) - 0.02;
    let high: f32 = select(mix(tall, min(tall, max(s.high, 0.04)), p.up.w), min(tall, max(under, 0.0)), there);
    if (high < all_.high) {
      all_.high = high;
      all_.under = s.off;
      all_.out = out;
    }
    if (there && s.off > 0.0 && s.off < all_.off && up > -0.5) {
      all_.off = s.off;
      all_.away = out;
    }
  }
  return all_;
}
// How far a point of a plant, at `at`, is moved so that nothing of it is in a ship: down, and out; then how much of it still sways. `foot`: where it stands; `tall`: how tall it is.
fn laidLow_(at: vec3f, foot: vec3f, tall: f32, lasts: bool) -> vec4f {
  let up: f32 = at.y - foot.y;
  if (up <= 0.0) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  let p: Pressed_ = pressedHere_(vec3f(at.x, foot.y, at.z), up, lasts);
  if (p.high >= up) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  // (Its top over its foot still, or all of it were one sheet.)
  let high: f32 = p.high * mix(0.5, 1.0, clamp(up / max(tall, up), 0.0, 1.0));
  let aside: vec2f = p.out * min(0.4 * (up - high), 0.6);
  return vec4f(aside.x, high - up, aside.y, high / up);
}
