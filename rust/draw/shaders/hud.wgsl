// The jumper's HUD (draw/src/hud.rs): what its pass is told each frame, its marks, the glass's outline, its letters.
struct Hud {
  // The window, px; a pixel's way from the eye a pixel off its middle; how bright it all is.
  window: vec2f,
  per_px: f32,
  bright: f32,
  // How many marks; how many corners the glass's outline has.
  marks: u32,
  outline: u32,
  // How many times as dark a display's pane is over land as over sky (desk/src/hud.rs, `over_land`).
  over_land: f32,
  // The first mark that stands on the second plane, in the cockpit.
  split: u32,
  // The pane's plane in the eye's frame (right, up, ahead; m): where the glass's reckoning begins, its way across and up it.
  origin: vec4f,
  across: vec4f,
  up: vec4f,
  // The star's way in the eye's frame, and the cosine of how wide it is; over 1: none one flies close to.
  star: vec4f,
  // That plane: where it begins, its ways across and up.
  stands: array<vec4f, 3>,
}
@group(3) @binding(110) var<uniform> hud: Hud;
// A mark, four in a row: its place, its shape, its colour (premultiplied), its kind (0 a line, 1 a letter, 2 a triangle, 3 the hologram's picture) and
// how strong the light round it is.
@group(3) @binding(111) var<storage, read> hudMarks: array<vec4f>;
@group(3) @binding(112) var<storage, read> hudGlass: array<vec2f>;
@group(3) @binding(113) var u_hudLetters: texture_2d<f32>;
// The hologram's own picture (draw/src/holo.rs), premultiplied.
@group(3) @binding(115) var u_holo: texture_2d<f32>;
// Its displays' solids, each in its corner (draw/src/solids.rs), premultiplied.
@group(3) @binding(120) var u_solids: texture_2d<f32>;

struct HudSeen {
  @builtin(position) at: vec4f,
  // Across and along a line, px; a letter's pixel in its picture; the hologram's place in its own: spread over the window as it is.
  @location(0) @interpolate(linear) local: vec2f,
  // On the glass's own reckoning, m: spread as the glass is seen.
  @location(1) plate: vec2f,
  @location(2) @interpolate(flat) mark: u32,
  // How many times as dark a pane is as over sky alone; of a name's letter on the land, how much it lies on something bright.
  @location(3) @interpolate(flat) darker: f32,
}

// Whether a place of the glass's reckoning is inside its outline (the even-odd rule, as today's nav mark); anywhere, where it has none (from outside).
fn onGlass_(p: vec2f) -> bool {
  if (hud.outline == 0u) {
    return true;
  }
  var inside = false;
  var j = hud.outline - 1u;
  for (var i = 0u; i < hud.outline; i++) {
    let a = hudGlass[i];
    let b = hudGlass[j];
    if ((a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x) {
      inside = !inside;
    }
    j = i;
  }
  return inside;
}
