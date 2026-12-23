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

// A mark's pixel: off the glass, none; a line's by how far it is from its middle (its core and its light round it), a letter's by its cover and the
// light round it (its edge in the letters' picture), a triangle's its colour, the hologram's its picture's (read between its four nearest pixels); as
// bright as the HUD is now. No dark edge: lit in its own colour, as a light would be, its core adding to what is behind more than hiding it (the owner,
// 2026-12-22, of Elite Dangerous's: "the lines, texts etc don't have a black outline, yet it's still readable because the colors are luminescent").
// Premultiplied, laid over the view.
@fragment
fn pixels(in: HudSeen) -> @location(0) vec4f {
  if (!onGlass_(in.plate)) {
    discard;
  }
  let m1 = hudMarks[4u * in.mark + 1u];
  let c = hudMarks[4u * in.mark + 2u];
  let m3 = hudMarks[4u * in.mark + 3u];
  var cover = 0.0;
  var halo = 0.0;
  if (m3.x < 0.5) {
    let d = abs(in.local.x);
    let long = length(hudMarks[4u * in.mark].zw - hudMarks[4u * in.mark].xy);
    // (How far past its ends, px: its soft ends fade there, its light a little further.)
    let past = max(-in.local.y, in.local.y - long);
    let soft = m1.w > 0.5;
    let core = clamp(m1.x - d + 0.5, 0.0, 1.0);
    // (Its light round it: as far as its glow where it has one, else as its edge was, fading as the square of the way out.)
    let reach = max(m1.z, 2.0 * m1.y);
    let out = pow(clamp(1.0 - (d - m1.x) / max(reach, 1.0), 0.0, 1.0), 2.0);
    let strong = select(0.12, 0.4, m1.z > 0.0);
    cover = core * select(1.0, clamp(0.5 - past, 0.0, 1.0), soft);
    halo = strong * out * select(1.0, clamp(m1.y + 0.5 - past, 0.0, 1.0), soft);
  } else if (m3.x < 1.5) {
    let t = textureLoad(u_hudLetters, vec2i(in.local), 0);
    cover = t.r;
    halo = 0.06 * t.g;
  } else if (m3.x < 2.5) {
    cover = 1.0;
  } else if (m3.x < 3.5) {
    return holoAt_(in.local) * c.a * hud.bright;
  } else {
    // (A pane under a display, or a piece of one: its colour, darker over land, fading smoothly to nothing over its soft width inside its sides and inside the whole
    // pane's top and bottom.)
    let m0 = hudMarks[4u * in.mark];
    let across = min(in.local.x, length(m0.zw - m0.xy) - in.local.x);
    let fade = smoothstep(0.0, m3.y, across) * smoothstep(0.0, m3.y, m3.z + in.local.y) * smoothstep(0.0, m3.y, m3.w - in.local.y);
    return c * fade * hud.bright * in.darker;
  }
  // (Its light: its core its own colour, laid over what is behind; the light round it its colour too, added to what is behind, dimming it little.)
  let lit = cover * c.a;
  let round = halo * (1.0 - cover) * c.a * m3.y;
  return vec4f(c.rgb * (lit + round), 0.85 * lit + 0.2 * round) * hud.bright;
}
