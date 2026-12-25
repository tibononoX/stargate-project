//! uses: bound, horizon, through, beyond/place, made/blocks, made/globe

// The place behind the gate's water (the owner's first clip, 2026-12-25; its colours measured there: docs/wormhole-plan/in-and-out.md): bright and pale,
// lit by itself, with no floor nor far end, long soft streaks drifting ahead in it; the water's back behind one, with its glints. The same by day and by night.
// Laid over the view in the place of the world once the eye is past the water; before that, the water paling as the eye comes to it; and as it goes
// through, the water seen from its edge: a thin white line, a soft glow to either side of it.
var<private> gl_FragCoord: vec4f;


fn chance_(p: vec2f) -> f32 {
  var q = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}
// How strong a line's streaks are at a place along it: each line at its own pace.
fn strewn_(line: f32, x: f32) -> f32 {
  let own = chance_(vec2f(line, 7.0));
  let run = x * (0.7 + 0.6 * own) + 61.0 * own;
  let cell = floor(run);
  let f = run - cell;
  return mix(chance_(vec2f(cell, line)), chance_(vec2f(cell + 1.0, line)), f * f * (3.0 - 2.0 * f));
}
// A line past the last one is the first again. (Not by `%`: a card may give 21 for 21 % 21, and the tube has a seam.)
fn nextLine_(line: f32, lines: f32) -> f32 {
  return select(line, line - lines, line > lines - 0.5) + lines;
}
// Straight streaks on a tube round the way ahead: so many lines round it, one going softly into the next.
fn lined_(turn: f32, lines: f32, x: f32) -> f32 {
  let y = turn * lines;
  let line = floor(y);
  let f = y - line;
  return mix(strewn_(nextLine_(line, lines), x), strewn_(nextLine_(line + 1.0, lines), x), f * f * (3.0 - 2.0 * f));
}
fn placeSeen_(from_: vec2f, z: f32, d: vec3f) -> vec3f {
  let out_ = max(dot(d.xy, d.xy), 1e-6);
  let b = dot(from_, d.xy);
  var deep = 0.0;
  var light = 0.0;
  // (Three tubes, one within the other, m: as the eye moves, the nearer streaks go by the farther ones.)
  for (var k = 0; k < 3; k++) {
    let wide = 4.5 + 4.5 * f32(k) + 1.5 * f32(k * k);
    let t = (sqrt(b * b + out_ * (wide * wide - dot(from_, from_))) - b) / out_;
    let hit = from_ + d.xy * t;
    let turn = atan2(hit.y, hit.x) / 6.2831853 + 0.5;
    let x = (z + d.z * t + thr.eye.z * (1.0 - 0.2 * f32(k))) / (3.4 + 2.2 * f32(k));
    // (Far ahead all of it goes into one light.)
    let far = exp(-t / (2.6 * wide)) * (1.0 - 0.22 * f32(k));
    deep += far * smoothstep(0.42, 0.95, lined_(turn, 21.0 + 9.0 * f32(k), x));
    light += far * smoothstep(0.55, 1.0, lined_(turn, 34.0 + 13.0 * f32(k), x + 9.0));
  }
  var c = mix(thr.pale.rgb, thr.streak.rgb, min(thr.pale.w * deep, 0.8));
  c = mix(c, thr.bright.rgb, min(thr.streak.w * light, 0.7));
  return mix(c, thr.bright.rgb, 0.55 * smoothstep(0.80, 1.0, abs(d.z)));
}

@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  gl_FragCoord = at;
  // (The way is told as the sky has it, its last number to the north: on the land, z goes the other way.)
  let d = normalize(fr.u_way * vec3f(window, 1.0)) * vec3f(1.0, 1.0, -1.0);
  let e = vec3f(fr.u_eyeAt.x, fr.u_eyeAt.y - thr.ring.x, fr.u_eyeAt.z);
  let wide = thr.ring.y;
  let within = thr.eye.x > 0.5;
  // Where the way the eye looks meets the water.
  let t = -e.z / select(d.z, 1e-5, abs(d.z) < 1e-5);
  let hit = e.xy + d.xy * t;
  let out_ = length(hit);
  let doorway = smoothstep(wide + 0.3, wide - 0.4, length(e.xy));
  var c = vec3f(0.0);
  var a = 0.0;
  if (HIM_) {
    // (He, in it: nearly as pale as it is, his own shape and colours just told.)
    c = mix(thr.pale.rgb, thr.bright.rgb, 0.5);
    a = select(0.0, thr.bright.w * smoothstep(0.0, 0.4, -e.z), within) * thr.eye.y;
  } else {
    c = placeSeen_(e.xy, e.z, d);
    a = 1.0;
    // How far the ring is the way one looks, and how far up from the water's plane it is seen (a sine).
    let flat_ = max(length(d.xy), 1e-3);
    let b = dot(e.xy, d.xy) / flat_;
    let ring = max(sqrt(max(b * b + wide * wide - dot(e.xy, e.xy), 1e-3)) - b, 0.05);
    if (within && d.z > 0.0) {
      // The water's back; the world still seen through it by an eye just past it.
      // (It has no rim there: whole in its middle, thinner and thinner outwards, the place's own streaks more and more seen through it. By the angle, not
      // the metres: near it its last metre is seen as a line.)
      let past = smoothstep(0.0, 0.30, -e.z);
      let rim = -e.z / length(vec2f(e.z, ring));
      let edge = smoothstep(rim, mix(rim, 1.0, mix(0.05, 0.75, past)), d.z);
      // Its light, going on into the place past the ring.
      c = mix(c, thr.bright.rgb, 0.60 * past * smoothstep(0.0, mix(rim, 1.0, 0.6), d.z));
      let water = look_u_disc_(0.5 + 0.5 * hit / wide, 0.0);
      // (Its glints finer outwards, then gone.)
      let glint = smoothstep(0.50 + 0.38 * (1.0 - edge), 0.95, dot(water.rgb, vec3f(0.3, 0.45, 0.25)));
      c = mix(c, thr.back.rgb - 0.10 * (1.0 - water.rgb), 0.85 * edge);
      c = mix(c, vec3f(0.985, 1.0, 1.0), 0.85 * glint * sqrt(edge));
      a = 1.0 - smoothstep(0.40, 0.0, -e.z) * edge;
    }
    if (!within) {
      // (The water pales as one comes to it.)
      a = select(0.0, smoothstep(0.50, 0.0, e.z) * doorway * smoothstep(wide, wide - 0.1, out_), d.z < 0.0 && e.z > 0.0);
      a = max(a, thr.eye.y);
    } else {
      a *= thr.eye.y;
    }
    // The water from its edge: where the far side of its ring is seen from here.
    let off = abs(d.z / flat_ + e.z / ring);
    // (The line itself only as the eye is in the plane: from further in it would draw the water's rim.)
    let line = doorway * thr.eye.w * thr.back.w * (smoothstep(0.14, 0.02, abs(e.z)) * exp(-off / 0.010) + 0.60 * smoothstep(0.45, 0.04, abs(e.z)) * exp(-off / 0.17));
    c = mix(c * a, vec3f(0.985, 1.0, 1.0), min(line, 1.0));
    a = a + (1.0 - a) * min(line, 1.0);
    c = c / max(a, 1e-4);
  }
  if (a <= 0.0) { discard; }
  if (HIM_) {
    // (Laid over him by the colours the screen shows, as without it: laid over light, a man in shade is lost in anything so bright.)
    let shade = vec3f(0.22);
    return vec4f(max(paintedOn(mix(shade, c, a)) - paintedOn(shade), vec3f(0.0)), 0.0);
  }
  // (In the scene's light: what shows as that colour, whatever the hour.)
  return vec4f(paintedOn(min(c, vec3f(0.98))) * a, a);
}
