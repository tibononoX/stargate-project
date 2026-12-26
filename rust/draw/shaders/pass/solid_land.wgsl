//! uses: solids

// How much of a pixel a line at each whole number covers, so many pixels each side of its middle.
fn solidLine_(v: f32, wide: f32) -> f32 {
  let d = abs(fract(v - 0.5) - 0.5) / max(fwidth(v), 1e-5);
  return 1.0 - smoothstep(wide - 0.5, wide + 0.5, d);
}

// A pixel of a piece of land: its relief shaded, a grid on it that lies on the ground and goes by with it, its water flat and dark, green where one may set down, red where the jumper's way comes
// near; its cut sides darker to their foot; none of it past its far end.
@fragment
fn pixels(in: SolidLand) -> @location(0) vec4f {
  let s = &solidOf[in.which];
  let cells = (*s).own[4];
  let foot = (*s).own[2].z;
  let low = (*s).low.rgb;
  let t = in.told;
  let grid = max(solidLine_(in.ground.x, 0.55), solidLine_(in.ground.y, 0.55));
  let to_eye = normalize(in.way);
  let strong = (*s).how.x;
  var c: vec4f;
  if (t.x < -0.5) {
    let k = clamp((in.place.y + foot) / max(foot + t.y, 1e-4), 0.0, 1.0);
    c = vec4f(low * (0.10 + 0.6 * k * k * k), 0.30 + 0.25 * k);
  } else {
    var m = normalize(in.out);
    if (dot(m, to_eye) < 0.0) {
      m = -m;
    }
    let lamp = clamp(dot(m, normalize(vec3f(-0.62, 0.55, 0.32))), 0.0, 1.0);
    let base = mix(low, (*s).high.rgb, smoothstep(0.05, 1.15, t.x));
    var o = base * (0.07 + 0.95 * lamp * lamp) * mix(0.42, 1.0, m.y * m.y) + base * 0.26 * pow(1.0 - clamp(dot(m, to_eye), 0.0, 1.0), 2.0);
    o += vec3f(0.09, 0.66, 0.84) * grid * (0.42 + 0.30 * lamp);
    o = mix(o, vec3f(0.02, 0.20, 0.42) + vec3f(0.1, 0.45, 0.65) * pow(clamp(1.0 - to_eye.y, 0.0, 1.0), 3.0), t.w);
    o = mix(o, o * 0.55 + vec3f(0.12, 0.92, 0.46) * (0.18 + 0.26 * lamp + 0.55 * grid), t.y);
    o = mix(o, vec3f(1.0, 0.30, 0.16) * (0.16 + 1.15 * lamp * lamp + 0.4 * grid), clamp(t.z, 0.0, 1.0) * 0.92);
    c = vec4f(o, (*s).how.z);
  }
  let faint = smoothstep(cells.w, cells.z, in.place.z);
  return solidForming_(c * strong * faint, in.along, (*s).eye.w);
}
