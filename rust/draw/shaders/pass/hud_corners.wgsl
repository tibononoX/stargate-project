//! uses: hud

// A mark's four corners on the window (a triangle's third twice; the hologram's picture's three, the fourth across from its first), then put back
// where their way from the eye meets the pane's plane: their depth that of the glass there, their place on the glass's reckoning (the even-odd test of
// `hud.wgsl`, each pixel). A way that never meets it is drawn nowhere.
@vertex
fn corners(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> HudSeen {
  let m0 = hudMarks[4u * i];
  let m1 = hudMarks[4u * i + 1u];
  let m3 = hudMarks[4u * i + 3u];
  let s = vec2f(f32(v & 1u), f32(v >> 1u));
  var px: vec2f;
  var local: vec2f;
  if (m3.x < 0.5) {
    // (A line's corners where it meets the next on their mitre, so that the two meet edge to edge; its soft ends a little past it.)
    let d = m0.zw - m0.xy;
    let t = d / max(length(d), 1e-3);
    let n = vec2f(-t.y, t.x);
    let reach = m1.x + m1.y + m1.z + 1.0;
    let past = select(0.0, m1.y + 1.0, m1.w > 0.5);
    let end = s.x > 0.5;
    let turned = select(m3.z, m3.w, end);
    let way = vec2f(cos(turned), sin(turned));
    let base = select(m0.xy - t * past, m0.zw + t * past, end);
    px = base + way / max(dot(way, n), 0.5) * mix(-reach, reach, s.y);
    local = vec2f(dot(px - m0.xy, n), dot(px - m0.xy, t));
  } else if (m3.x < 1.5) {
    px = m0.xy + s * m0.zw;
    local = m1.xy + s * m0.zw;
  } else if (m3.x < 2.5) {
    px = select(select(m0.xy, m0.zw, v == 1u), m1.xy, v >= 2u);
    local = vec2f(0.0);
  } else {
    // (Its top left, its top right, its bottom left; how far into the picture its far corner is: a pane's, how wide and high it is, px.)
    px = m0.xy + s.x * (m0.zw - m0.xy) + s.y * (m1.xy - m0.xy);
    local = s * m1.zw;
  }
  let way = vec3f((px.x - 0.5 * hud.window.x) * hud.per_px, (0.5 * hud.window.y - px.y) * hud.per_px, 1.0);
  let n = cross(hud.across.xyz, hud.up.xyz);
  let meets = dot(n, way);
  let far = dot(n, hud.origin.xyz) / meets;
  if (abs(meets) < 1e-6 || far <= 0.0) {
    return HudSeen(vec4f(0.0, 0.0, -1.0, 1.0), local, vec2f(0.0), i);
  }
  let off = way * far - hud.origin.xyz;
  let plate = vec2f(dot(off, hud.across.xyz), dot(off, hud.up.xyz));
  // (The pictures' first row is their lowest: `placed` in piece.wgsl.)
  let ndc = vec2f(px.x / hud.window.x * 2.0 - 1.0, px.y / hud.window.y * 2.0 - 1.0);
  return HudSeen(vec4f(ndc * far, 0.05, far), local, plate, i);
}
