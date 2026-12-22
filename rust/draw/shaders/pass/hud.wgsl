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

// A mark's pixel: off the glass, none; a line's by how far it is from its middle (its core, its glow, its dark edge), a letter's by its cover and its edge
// in the letters' picture, a triangle's its colour, the hologram's its picture's (read between its four nearest pixels); as bright as the HUD is now.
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
  var dark = 0.0;
  if (m3.x < 0.5) {
    let d = abs(in.local.x);
    let long = length(hudMarks[4u * in.mark].zw - hudMarks[4u * in.mark].xy);
    // (How far past its ends, px: its soft ends fade there, its dark edge a little further.)
    let past = max(-in.local.y, in.local.y - long);
    let soft = m1.w > 0.5;
    let core = clamp(m1.x - d + 0.5, 0.0, 1.0);
    let glow = select(0.0, 0.45 * pow(clamp(1.0 - (d - m1.x) / m1.z, 0.0, 1.0), 2.0), m1.z > 0.0);
    cover = max(core, glow) * select(1.0, clamp(0.5 - past, 0.0, 1.0), soft);
    dark = clamp(m1.x + m1.y - d + 0.5, 0.0, 1.0) * select(1.0, clamp(m1.y + 0.5 - past, 0.0, 1.0), soft);
  } else if (m3.x < 1.5) {
    let t = textureLoad(u_hudLetters, vec2i(in.local), 0);
    cover = t.r;
    dark = t.g;
  } else if (m3.x < 2.5) {
    cover = 1.0;
  } else {
    return holoAt_(in.local) * c.a * hud.bright;
  }
  let a = cover * c.a;
  let under = (1.0 - a) * dark * m3.y;
  return vec4f(c.rgb * cover, a + under) * hud.bright;
}
