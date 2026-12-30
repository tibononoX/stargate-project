//! uses: bound, hud

// A display's pane over land is `hud.over_land` times as dark as over sky: sunlit leaves are bright and busy, the sky even.
// How much of what is behind a box of the window (left, top, right, bottom; px) is land, 0 to 1: asked at 96 places of it, those the cabin hides (nearer
// than 3 m) left out. One answer for the whole pane, so that no leaf's edge is drawn on it.
fn landBehind_(b: vec4f) -> f32 {
  let size = vec2f(textureDimensions(u_onceDepth));
  var land = 0.0;
  var all = 0.0;
  for (var k = 0u; k < 96u; k++) {
    let p = onWindow_(mix(b.xy, b.zw, (vec2f(f32(k % 12u), f32(k / 12u)) + 0.5) / vec2f(12.0, 8.0)));
    if (any(p < vec2f(0.0)) || any(p >= vec2f(1.0))) {
      continue;
    }
    // (The pictures' first row is their lowest; their depth: 0.05 m over how far, 0 in the sky: `placed` in piece.wgsl.)
    let near = textureLoad(u_onceDepth, vec2i(vec2f(p.x, 1.0 - p.y) * (size - 1.0)), 0);
    if (near < 0.05 / 3.0) {
      all += 1.0;
      land += select(0.0, 1.0, near > 0.0);
    }
  }
  return land / max(all, 1.0);
}

// How many times as dark a pane so placed is as over sky alone: by the land behind it, and by a star that fills the view there.
const OVER_STAR_: f32 = 4.2;
fn behind_(b: vec4f) -> f32 {
  let land = mix(1.0, hud.over_land, landBehind_(b));
  if (hud.star.w > 1.0) { return land; }
  var star = 0.0;
  for (var k = 0u; k < 9u; k++) {
    let px = mix(b.xy, b.zw, (vec2f(f32(k % 3u), f32(k / 3u)) + 0.5) / 3.0);
    let way = normalize(wayTo_(px));
    star += select(0.0, 1.0 / 9.0, dot(way, hud.star.xyz) > hud.star.w);
  }
  return max(land, mix(1.0, OVER_STAR_, star));
}

// How bright the view is behind a letter laid on the land (px: its middle, so far each way along it and down it), its light before the eye's curve as `evened` keeps it: 0 the
// dark, a meadow by day 0.2, pale sand 0.4, snow 0.6. Asked at 16 places, one answer a letter, a comma's as its neighbours'.
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;
fn brightBehind_(mid: vec2f, a: vec2f, b: vec2f) -> f32 {
  let size = vec2f(textureDimensions(u_smoothed));
  var sum = 0.0;
  for (var k = 0u; k < 16u; k++) {
    let s = (vec2f(f32(k % 4u), f32(k / 4u)) - 1.5) / 1.5;
    let p = clamp(onWindow_(mid + s.x * a + s.y * b), vec2f(0.0), vec2f(1.0));
    let v = textureLoad(u_smoothed, vec2i(vec2f(p.x, 1.0 - p.y) * (size - 1.0)), 0).rgb;
    sum += dot(v * v, vec3f(0.2126, 0.7152, 0.0722)) / 16.0;
  }
  return sum;
}

// A corner so placed on the window as it is drawn: put back where its way from the eye meets the plane of the pane, or of the sheet that stands in the cabin; `thrown`, a light over it all.
fn seen_(px: vec2f, local: vec2f, i: u32, darker: f32, thrown: bool) -> HudSeen {
  let way = wayTo_(px);
  let stands = i >= hud.split;
  let origin = select(hud.origin.xyz, hud.stands[0].xyz, stands);
  let across = select(hud.across.xyz, hud.stands[1].xyz, stands);
  let up = select(hud.up.xyz, hud.stands[2].xyz, stands);
  let n = cross(across, up);
  // (One over how many of this way the plane is off: this way, and all told by it, go evenly over the window the mark is laid on, so that each is parted right between its corners; what
  // of it is behind the eye or never meets the plane is cut off by the card.)
  let near_ = dot(n, way) / dot(n, origin);
  let off = way - origin * near_;
  let plate = vec3f(dot(off, across), dot(off, up), near_);
  // (The pictures' first row is their lowest: `placed` in piece.wgsl.)
  let at = vec2f(way.x, -way.y) * 2.0 / (hud.per_px * hud.window);
  // (The light thrown on the cabin is over it: nothing is nearer than 6 cm. Its place on the glass's reckoning spreads as the glass's own does all the same.)
  let near = select(0.05 * near_, way.z * 0.05 / 0.06, thrown);
  return HudSeen(vec4f(at, near, way.z), local, plate, i, darker);
}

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
  var darker = 1.0;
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
  } else if (m3.x > 15.5) {
    // (A box, its corners rounded: its middle, the way to the middle of a side of it; as far round it as its light goes.)
    let t = m0.zw / max(length(m0.zw), 1e-3);
    local = (s * 2.0 - 1.0) * (vec2f(length(m0.zw), m1.x) + m1.z + max(m1.w, 2.0) + 2.0);
    px = m0.xy + local.x * t + local.y * vec2f(-t.y, t.x);
  } else if (m3.x > 14.5) {
    // (A piece of a ship's picture from above: its first corner, the one across from it, those under them; which of its pieces, across then down, sixteen a row, each so much of it.)
    px = mix(mix(m0.xy, m0.zw, s.x), mix(m1.xy, m1.zw, s.x), s.y);
    local = (vec2f(m3.y - 16.0 * floor(m3.y / 16.0), floor(m3.y / 16.0)) + s) * m3.zw;
  } else if (m3.x > 13.5) {
    // (A letter on a sheet that stands aslant: as one turned along a curve, over no land.)
    px = m0.xy + s.x * (m0.zw - m0.xy) + s.y * (m1.xy - m0.xy);
    local = m1.zw + s * m3.zw;
  } else if (m3.x > 12.5) {
    // (A plate's triangle, so bright at each of its corners.)
    px = select(select(m0.xy, m0.zw, v == 1u), m1.xy, v >= 2u);
    local = vec2f(select(select(m3.y, m3.z, v == 1u), m3.w, v >= 2u), 0.0);
  } else if (m3.x > 11.5) {
    // (A letter turned along a curve: its top left, its top right, its bottom left on the window; its box in the letters' picture.)
    px = m0.xy + s.x * (m0.zw - m0.xy) + s.y * (m1.xy - m0.xy);
    local = m1.zw + s * m3.zw;
    // (Whether it lies on something bright: 1 on snow and pale sand. Narrow, so that few are ever as bright as what is behind them.)
    let a = m0.zw - m0.xy;
    let b = m1.xy - m0.xy;
    let far = 0.03 * hud.window.y;
    darker = smoothstep(0.28, 0.36, brightBehind_(m0.xy + 0.5 * (a + b), far * normalize(a), far * normalize(b)));
  } else if (m3.x > 10.5) {
    // (The light a display throws: as far across and up as it goes about its middle.)
    local = s * 2.0 - 1.0;
    px = m0.xy + local * m0.zw;
  } else if (m3.x > 9.5) {
    // (A pane's piece: its first corner, the one across from it, those under them; its colour's place holds the whole pane's sides and how dark it is.)
    let sides = hudMarks[4u * i + 2u];
    px = mix(mix(m0.xy, m0.zw, s.x), mix(m1.xy, m1.zw, s.x), s.y);
    local = s;
    darker = behind_(vec4f(sides.x, m0.y - m3.z, sides.y, m0.y + m3.w));
  } else if (m3.x > 8.5) {
    // (A letter drawn larger or smaller than it was made: its box on the window, and in its picture.)
    px = m0.xy + s * m0.zw;
    local = m1.xy + s * m1.zw;
  } else if (m3.x > 7.5) {
    // (A ring: as far round its middle as its light goes.)
    let out = m0.z + m0.w + max(m1.y, 2.0 * m1.x) + 2.0;
    px = m0.xy + (s * 2.0 - 1.0) * out;
    local = px - m0.xy;
  } else if (m3.x > 6.5) {
    // (A piece that fades across: its first corner, the one across from it, those under them.)
    px = mix(mix(m0.xy, m0.zw, s.x), mix(m1.xy, m1.zw, s.x), s.y);
    local = s;
  } else if (m3.x > 5.5) {
    // (A corner of the solids' picture: from its near corner in that picture to its far one.)
    px = m0.xy + s.x * (m0.zw - m0.xy) + s.y * (m1.xy - m0.xy);
    local = mix(m3.zw, m1.zw, s);
  } else if (m3.x < 3.5) {
    // (A piece of the hologram's picture: from its near corner in that picture to its far one.)
    px = m0.xy + s.x * (m0.zw - m0.xy) + s.y * (m1.xy - m0.xy);
    local = mix(m3.zw, m1.zw, s);
  } else {
    // (Its top left, its top right, its bottom left; how far into the picture its far corner is; a pane's, how wide and high it is, px.)
    px = m0.xy + s.x * (m0.zw - m0.xy) + s.y * (m1.xy - m0.xy);
    local = s * select(m1.zw, vec2f(length(m0.zw - m0.xy), length(m1.xy - m0.xy)), m3.x > 3.5);
    if (m3.x > 4.5) {
      darker = behind_(vec4f(m1.z, m0.y - m3.z, m1.w, m0.y + m3.w));
    }
  }
  return seen_(px, local, i, darker, m3.x > 10.5 && m3.x < 11.5);
}
