//! What our own gate's stone looks like (today's `gate3d/texture.ts`): the colour of each thing it is made of, its patina, its cuts and worn edges. The
//! game's own, the owner's numbers; none are saved over them today (`web/src/defaults/textures.ts` is empty).
type Rgb = [f64; 3];

/// What it is made of, in today's order (`gate::stone`): the mesh has each by its number.
pub const STONES: [Rgb; 22] = [
    [0.49, 0.465, 0.418],
    [0.545, 0.518, 0.468],
    [0.575, 0.549, 0.498],
    [0.665, 0.636, 0.578],
    [0.44, 0.416, 0.373],
    [0.635, 0.606, 0.55],
    [0.53, 0.505, 0.456],
    [0.514, 0.482, 0.435],
    [0.36, 0.332, 0.325],
    [0.425, 0.401, 0.359],
    [0.36, 0.339, 0.303],
    [0.43, 0.406, 0.364],
    [0.31, 0.292, 0.262],
    [0.42, 0.397, 0.356],
    [0.33, 0.31, 0.279],
    [0.5, 0.475, 0.428],
    [0.225, 0.21, 0.19],
    [0.27, 0.25, 0.232],
    [0.15, 0.14, 0.128],
    [0.43, 0.435, 0.445],
    [0.376, 0.243, 0.224],
    [0.4, 0.18, 0.135],
];
/// The lamps' glass and its slats: not stone, left as they are.
const GLASS: usize = 20;
/// Its patches of patina, a little darker or lighter than the stone; the colour of a worn edge; the stone the patches were chosen on.
pub const PATCHES: [Rgb; 3] = [[0.453, 0.479, 0.525], [0.444, 0.47, 0.515], [0.473, 0.501, 0.549]];
pub const WORN: Rgb = [0.84, 0.812, 0.75];
const UNDER: Rgb = [0.464, 0.491, 0.538];

/// Its numbers: all of its stone at once (how light, from cold to warm, how coloured); its patina (how much, how big its patches, how much one panel
/// differs from the next); small patches cut straight (how much, how big, cm); its cuts (how dark, how wide, their lit side) and worn edges; how much its
/// light and dark sides differ; its back against its front (how light, how grey).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    pub light: f64,
    pub warm: f64,
    pub colour: f64,
    pub patina: f64,
    pub patina_size: f64,
    pub panels: f64,
    pub mottle: f64,
    pub mottle_size: f64,
    pub cuts_dark: f64,
    pub cuts_wide: f64,
    pub cuts_lit: f64,
    pub worn: f64,
    pub relief: f64,
    pub back_light: f64,
    pub back_grey: f64,
}
pub const NUMBERS: Numbers = Numbers {
    light: 0.97,
    warm: 0.0,
    colour: 0.68,
    patina: 1.0,
    patina_size: 0.4,
    panels: 0.0,
    mottle: 0.06,
    mottle_size: 2.0,
    cuts_dark: 1.25,
    cuts_wide: 0.58,
    cuts_lit: 1.58,
    worn: 1.42,
    relief: 0.9,
    back_light: 1.0,
    back_grey: 0.0,
};

/// A colour so much lighter, warmer, more coloured.
fn changed(c: Rgb, light: f64, warm: f64, colour: f64) -> Rgb {
    let l = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    [(l + (c[0] - l) * colour) * light * (1.0 + 0.14 * warm), (l + (c[1] - l) * colour) * light, (l + (c[2] - l) * colour) * light * (1.0 - 0.14 * warm)]
}
fn held(v: f64) -> f64 {
    if v < 0.0 {
        0.0
    } else if v > 1.0 {
        1.0
    } else {
        v
    }
}

/// The colours its mesh has by number, as the card keeps them: the front's, then the back's.
pub fn palette(n: &Numbers) -> Vec<f32> {
    let front: Vec<Rgb> = STONES.iter().enumerate().map(|(k, c)| if k >= GLASS { *c } else { changed(*c, n.light, n.warm, n.colour) }).collect();
    let back = front.iter().map(|c| changed(*c, n.back_light, 0.0, 1.0 - n.back_grey));
    front.iter().copied().chain(back).flatten().map(|v| held(v) as f32).collect()
}

/// Its patches of patina, each as what it makes of the stone it is on, and its worn edges' colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shades {
    pub patches: [f64; 9],
    pub worn: Rgb,
}
/// Its front's, or its back's.
pub fn shades(n: &Numbers, back: bool) -> Shades {
    let (light, colour) = if back { (n.light * n.back_light, n.colour * (1.0 - n.back_grey)) } else { (n.light, n.colour) };
    let mut patches = [0.0; 9];
    for (k, c) in PATCHES.iter().enumerate() {
        patches[3 * k..3 * k + 3].copy_from_slice(&changed([c[0] / UNDER[0], c[1] / UNDER[1], c[2] / UNDER[2]], 1.0, 0.0, colour));
    }
    Shades { patches, worn: changed(WORN, if light > 1.2 { 1.2 } else { light }, n.warm, colour) }
}
