//! uses: hud

// The hologram's picture at a place of it (0 to 1 across and down), between its four nearest pixels.
fn holoAt_(uv: vec2f) -> vec4f {
  let size = vec2f(textureDimensions(u_holo));
  let p = uv * size - 0.5;
  let f = fract(p);
  let at = vec2i(floor(p));
  let most = vec2i(size) - 1;
  let a = textureLoad(u_holo, clamp(at, vec2i(0), most), 0);
  let b = textureLoad(u_holo, clamp(at + vec2i(1, 0), vec2i(0), most), 0);
  let c = textureLoad(u_holo, clamp(at + vec2i(0, 1), vec2i(0), most), 0);
  let d = textureLoad(u_holo, clamp(at + vec2i(1, 1), vec2i(0), most), 0);
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// The solids' picture at a place of it, the same.
fn solidAt_(uv: vec2f) -> vec4f {
  let size = vec2f(textureDimensions(u_solids));
  let p = uv * size - 0.5;
  let f = fract(p);
  let at = vec2i(floor(p));
  let most = vec2i(size) - 1;
  let a = textureLoad(u_solids, clamp(at, vec2i(0), most), 0);
  let b = textureLoad(u_solids, clamp(at + vec2i(1, 0), vec2i(0), most), 0);
  let c = textureLoad(u_solids, clamp(at + vec2i(0, 1), vec2i(0), most), 0);
  let d = textureLoad(u_solids, clamp(at + vec2i(1, 1), vec2i(0), most), 0);
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// A ship's inside from above, at a place of its picture, the same.
fn cutAt_(uv: vec2f) -> vec4f {
  let size = vec2f(textureDimensions(u_cut));
  let p = uv * size - 0.5;
  let f = fract(p);
  let at = vec2i(floor(p));
  let most = vec2i(size) - 1;
  let a = textureLoad(u_cut, clamp(at, vec2i(0), most), 0);
  let b = textureLoad(u_cut, clamp(at + vec2i(1, 0), vec2i(0), most), 0);
  let c = textureLoad(u_cut, clamp(at + vec2i(0, 1), vec2i(0), most), 0);
  let d = textureLoad(u_cut, clamp(at + vec2i(1, 1), vec2i(0), most), 0);
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}

// A picture as a HUD of gold and red has it: what is blue in it as warm as it was cool, its greens and its golds as they are.
fn warmed_(c: vec4f, much: f32) -> vec4f {
  let m = max(max(c.r, c.g), max(c.b, 1e-4));
  let blue = smoothstep(0.0, 0.15, (c.b - c.r) / m) * smoothstep(-0.1, 0.05, (c.b - 0.75 * c.g) / m);
  return vec4f(mix(c.rgb, vec3f(c.b, 0.5 * (c.r + c.g), c.r), much * blue), c.a);
}
// What a pane darkens what is behind it with (the painter's `PANE`).
const INK_ = vec3f(0.0118, 0.0392, 0.0863);
// A letter's cover and the light round it at a place of the letters' picture (px), between its four nearest pixels.
fn letterNear_(at: vec2f) -> vec2f {
  let p = at - 0.5;
  let f = fract(p);
  let i = vec2i(floor(p));
  let a = textureLoad(u_hudLetters, i, 0).rg;
  let b = textureLoad(u_hudLetters, i + vec2i(1, 0), 0).rg;
  let c = textureLoad(u_hudLetters, i + vec2i(0, 1), 0).rg;
  let d = textureLoad(u_hudLetters, i + vec2i(1, 1), 0).rg;
  return mix(mix(a, b, f.x), mix(c, d, f.x), f.y);
}
// The same for a pixel that takes in so much of the picture across and down: seen small, from far back in the cabin, over all it takes in.
fn letterAt_(at: vec2f, dx: vec2f, dy: vec2f) -> vec2f {
  if (max(dot(dx, dx), dot(dy, dy)) < 1.4) {
    return letterNear_(at);
  }
  let a = letterNear_(at - 0.25 * dx - 0.25 * dy) + letterNear_(at + 0.25 * dx - 0.25 * dy);
  return 0.25 * (a + letterNear_(at - 0.25 * dx + 0.25 * dy) + letterNear_(at + 0.25 * dx + 0.25 * dy));
}
// A ring, a part of one or a disc: how much of a pixel so far from its middle it covers, and the light round it. `of`: its radius and half its line's
// width; `how`: its soft edge, its glow, from which angle to which it goes (round from the right, down first); `fill`, how filled it is; `wide`, how much of it
// a pixel takes in.
fn ringAt_(at: vec2f, of_: vec2f, how: vec4f, fill: f32, wide: f32) -> vec2f {
  let r = length(at);
  var off = abs(r - of_.x) - of_.y;
  var cover = clamp(0.5 - off / wide, 0.0, 1.0) * step(1e-3, of_.y);
  if (fill > 0.0) {
    off = r - of_.x - of_.y;
    cover = max(cover, fill * clamp((of_.x + of_.y - r) / wide + 0.5, 0.0, 1.0));
  }
  let out = pow(clamp(1.0 - off / max(max(how.y, 2.0 * how.x), 1.0), 0.0, 1.0), 2.0);
  var here = 1.0;
  if (how.w - how.z < 6.28) {
    let turn = atan2(at.y, at.x) - 0.5 * (how.z + how.w);
    let past = (abs(turn - 6.2831853 * round(turn / 6.2831853)) - 0.5 * (how.w - how.z)) * r;
    here = clamp(0.5 - past / wide, 0.0, 1.0);
  }
  return vec2f(cover, select(0.12, 0.4, how.y > 0.0) * out) * here;
}

// A box with rounded corners, the same: `half_`, half how wide and how high it is; `how`: that, its corners' radius, half its line's width, its glow.
fn boxAt_(at: vec2f, half_: vec2f, how: vec4f, fill: f32, wide: f32) -> vec2f {
  let q = abs(at) - half_ + how.y;
  let off = length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - how.y;
  let cover = max(clamp(0.5 - (abs(off) - how.z) / wide, 0.0, 1.0) * step(1e-3, how.z), fill * clamp(0.5 - (off - how.z) / wide, 0.0, 1.0));
  let out = pow(clamp(1.0 - (select(abs(off), off, fill > 0.0) - how.z) / max(how.w, 1.0), 0.0, 1.0), 2.0);
  return vec2f(cover, select(0.12, 0.4, how.w > 0.0) * out);
}

// A name's letters on snow and pale sand, where pale ones are lost: a deep blue, more of it.
const ON_BRIGHT_ = vec3f(0.04, 0.22, 0.62);
// How bright it all is, as the player has it: over 1, its light alone, what it hides no more than all.
fn lit_() -> vec4f {
  return vec4f(vec3f(hud.bright), min(hud.bright, 1.0));
}
// A mark's pixel: off the glass, none; a line's by how far it is from its middle (its core and its light round it), a letter's by its cover and the
// light round it (its edge in the letters' picture), a triangle's its colour, the hologram's its picture's (read between its four nearest pixels); as
// bright as the HUD is now. No dark edge: lit in its own colour, as a light would be, its core adding to what is behind more than hiding it (the owner,
// 2026-12-22, of Elite Dangerous's: "the lines, texts etc don't have a black outline, yet it's still readable because the colors are luminescent").
// Premultiplied, laid over the view.
@fragment
fn pixels(in: HudSeen) -> @location(0) vec4f {
  let m1 = hudMarks[4u * in.mark + 1u];
  var c = hudMarks[4u * in.mark + 2u];
  let m3 = hudMarks[4u * in.mark + 3u];
  // (The light a display throws falls on the cabin by it, never on the view: off the glass alone. Every other mark is on it alone.)
  let thrown = m3.x > 10.5 && m3.x < 11.5;
  // (How much of the window it is laid on a pixel takes in, across and down: one, as the eye at rest has it.)
  let dx = dpdx(in.local);
  let dy = dpdy(in.local);
  if (onGlass_(in.plate.xy / in.plate.z) == thrown) {
    discard;
  }
  if (thrown) {
    let k = clamp(1.0 - length(in.local), 0.0, 1.0);
    return vec4f(c.rgb * k, 0.0) * lit_();
  }
  var cover = 0.0;
  var halo = 0.0;
  if (m3.x < 0.5) {
    let d = abs(in.local.x);
    let wide = clamp(length(vec2f(dx.x, dy.x)), 0.25, 8.0);
    let long = length(hudMarks[4u * in.mark].zw - hudMarks[4u * in.mark].xy);
    // (How far past its ends, px: its soft ends fade there, its light a little further.)
    let past = max(-in.local.y, in.local.y - long);
    let soft = m1.w > 0.5;
    // (Its light round it: as far as its glow where it has one, else as its edge was, fading as the square of the way out.)
    let reach = max(m1.z, 2.0 * m1.y);
    // (Round its ends as along it: a small mark's sides cross past its corners, and would shine there as spikes.)
    let off = length(vec2f(d, max(past, 0.0)));
    let core = clamp((m1.x - select(off, d, soft)) / wide + 0.5, 0.0, 1.0);
    let out = pow(clamp(1.0 - (off - m1.x) / max(reach, 1.0), 0.0, 1.0), 2.0);
    let strong = select(0.12, 0.4, m1.z > 0.0);
    cover = core * select(1.0, clamp(0.5 - past / wide, 0.0, 1.0), soft);
    halo = strong * out * select(1.0, clamp(m1.y + 0.5 - past, 0.0, 1.0), soft);
  } else if (m3.x < 1.5 || (m3.x > 8.5 && m3.x < 9.5) || (m3.x > 13.5 && m3.x < 14.5)) {
    let t = letterAt_(in.local, dx, dy);
    cover = t.x;
    halo = 0.06 * t.y;
  } else if (m3.x < 2.5) {
    cover = 1.0;
  } else if (m3.x < 3.5) {
    return warmed_(holoAt_(in.local), m3.y) * c.a * lit_();
  } else if (m3.x > 15.5) {
    // (A light on a ship's map: added to it, hiding none of it.)
    let t = boxAt_(in.local, vec2f(length(hudMarks[4u * in.mark].zw), m1.x), m1, m3.z, clamp(max(length(dx), length(dy)), 0.25, 8.0));
    return vec4f(c.rgb * (t.x + t.y * (1.0 - t.x) * m3.y), 0.0) * lit_();
  } else if (m3.x > 14.5) {
    return cutAt_(in.local) * c.a * lit_();
  } else if (m3.x > 12.5) {
    return vec4f(c.rgb * in.local.x, c.a) * lit_();
  } else if (m3.x > 11.5) {
    // (A name on the land: faint, it is its own light still, as it is told dimmed by its faintness already: twice, it would lie dark on the land.)
    c = vec4f(mix(c.rgb / max(c.a, 1e-3), ON_BRIGHT_, in.darker), min(c.a * mix(1.0, 1.5, in.darker), 1.0));
    let t = letterAt_(in.local, dx, dy);
    cover = t.x;
    halo = 0.06 * t.y;
  } else if (m3.x > 9.5) {
    // (A piece of a display's pane, of four corners: as the others, its soft width in from its two sides, and from the whole pane's top and bottom.)
    let m0 = hudMarks[4u * in.mark];
    let wide = mix(length(m0.zw - m0.xy), length(m1.zw - m1.xy), in.local.y);
    let high = 0.5 * (length(m1.xy - m0.xy) + length(m1.zw - m0.zw)) * in.local.y;
    let across = min(in.local.x, 1.0 - in.local.x) * wide;
    let fade = smoothstep(0.0, m3.y, across) * smoothstep(0.0, m3.y, m3.z + high) * smoothstep(0.0, m3.y, m3.w - high);
    let a = clamp(c.z * fade * in.darker, 0.0, 1.0);
    return vec4f(INK_ * a, a) * lit_();
  } else if (m3.x > 7.5) {
    let t = ringAt_(in.local, hudMarks[4u * in.mark].zw, m1, m3.z, clamp(max(length(dx), length(dy)), 0.25, 8.0));
    cover = t.x;
    halo = t.y;
  } else if (m3.x > 6.5) {
    return c * mix(m3.y, m3.z, in.local.x) * lit_();
  } else if (m3.x > 5.5) {
    return warmed_(solidAt_(in.local), m3.y) * c.a * lit_();
  } else {
    // (A pane under a display, or a piece of one: its colour, darker over land, fading smoothly to nothing over its soft width inside its sides and inside the whole
    // pane's top and bottom.)
    let m0 = hudMarks[4u * in.mark];
    let across = min(in.local.x, length(m0.zw - m0.xy) - in.local.x);
    let fade = smoothstep(0.0, m3.y, across) * smoothstep(0.0, m3.y, m3.z + in.local.y) * smoothstep(0.0, m3.y, m3.w - in.local.y);
    return c * fade * lit_() * in.darker;
  }
  // (Its light: its core its own colour, laid over what is behind; the light round it its colour too, added to what is behind, dimming it little.)
  let lit = cover * c.a;
  let round = halo * (1.0 - cover) * c.a * m3.y;
  return vec4f(c.rgb * (lit + round), 0.85 * lit + 0.2 * round) * lit_();
}
