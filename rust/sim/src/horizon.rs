//! The event horizon's look, its pure parts (today's `web/src/lib/eventHorizon.ts`, to the bit): where the art's disc is, how it fades in and out, the
//! ripples of what touches it, its settings and the order its shader is given them in. Not here: the shaders' text, and who listens for a touch.
pub mod told;

/// Where the art's wormhole disc is, in its 800 × 800 view box: its middle, its radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Disc {
    pub cx: f64,
    pub cy: f64,
    pub r: f64,
}
pub const HORIZON: Disc = Disc { cx: 400.0, cy: 398.305, r: 293.427 };

/// How long it fades in where it is found open (a player arriving), and, for those who asked for less motion, as the gate opens, and out as it closes.
pub const FADE_IN_MS: f64 = 400.0;
pub const FADE_OUT_MS: f64 = 500.0;
/// How visible the surface is, eased: `since_shown` ms since it appeared; `until_dark` ms until the gate goes dark while it closes (none while open).
pub fn horizon_alpha(since_shown: f64, until_dark: Option<f64>) -> f64 {
    let fade_in = f64::min(1.0, f64::max(0.0, since_shown / FADE_IN_MS));
    let fade_out = until_dark.map_or(1.0, |until| f64::min(1.0, f64::max(0.0, until / FADE_OUT_MS)));
    let k = f64::min(fade_in, fade_out);
    k * k * (3.0 - 2.0 * k)
}

/// Click ripples drawn at once (the oldest gives way), and how long one lasts.
pub const MAX_WAVES: usize = 4;
pub const WAVE_SECONDS: f64 = 3.0;
/// Something touched the surface: where (disc coordinates, y up, 1 at its edge), when (ms), how hard (none: a click, a step: 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wave {
    pub x: f64,
    pub y: f64,
    pub at: f64,
    pub strong: Option<f64>,
}
/// What its shader is given of the ripples alive at `now` (ms): where each is, its age in seconds, its strength; unused slots are zero.
pub fn wave_uniforms(waves: &[Wave], now: f64) -> [f32; MAX_WAVES * 4] {
    let mut out = [0.0; MAX_WAVES * 4];
    let alive: Vec<&Wave> = waves.iter().filter(|w| now - w.at < WAVE_SECONDS * 1000.0 && now >= w.at).collect();
    for (i, w) in alive[alive.len().saturating_sub(MAX_WAVES)..].iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&[w.x as f32, w.y as f32, ((now - w.at) / 1000.0) as f32, w.strong.unwrap_or(1.0) as f32]);
    }
    out
}

/// The look's settings: the colours (0 to 1 a channel), the glow, the glints and their cluster, its water, the ripples of a click.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HorizonParams {
    pub deep: [f64; 3],
    pub body: [f64; 3],
    pub core: [f64; 3],
    pub glint_color: [f64; 3],
    pub tint: [f64; 3],
    pub glow: f64,
    pub glow_size: f64,
    pub glints: f64,
    pub middle: f64,
    pub reach: f64,
    pub stretch: f64,
    pub soft: f64,
    pub halo: f64,
    pub water: f64,
    pub curve: f64,
    pub small: f64,
    pub rings: f64,
    pub ring_count: f64,
    pub drift: f64,
    pub ripples: f64,
    pub speed: f64,
    /// How see-through it is from behind, in 3D.
    pub see_through: f64,
    /// In 3D, how high its calm waves stand: 1 as steep as their glints.
    pub relief: f64,
    pub wave_strength: f64,
    pub wave_speed: f64,
    pub wave_length: f64,
    pub wave_turb: f64,
}
/// The look, set against the owner's clips of the show, calm. The numbers the game runs by: the owner's saved ones (`web/src/defaults/horizon.ts`,
/// `surface`) over the code's own, of which two differ (see_through 0.35, relief 0.45).
pub const HORIZON_DEFAULTS: HorizonParams = HorizonParams {
    deep: [0.11, 0.185, 0.345],
    body: [0.215, 0.345, 0.605],
    core: [0.88, 0.97, 1.0],
    glint_color: [0.97, 0.99, 1.0],
    tint: [0.6, 0.78, 0.98],
    glow: 0.3,
    glow_size: 3.6,
    glints: 0.16,
    middle: 1.6,
    reach: 1.95,
    stretch: 0.55,
    soft: 0.12,
    halo: 0.1,
    water: 12.5,
    curve: 0.8,
    small: 0.04,
    rings: 0.15,
    ring_count: 9.0,
    drift: 0.6,
    ripples: 0.6,
    speed: 8.35,
    see_through: 0.4,
    relief: 0.4,
    wave_strength: 0.59,
    wave_speed: 0.56,
    wave_length: 0.145,
    wave_turb: 0.41,
};

/// What a shader is given of a setting: a colour or a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Given {
    Color([f64; 3]),
    Number(f64),
}
/// The settings its shader is given, one each, by today's names, in the order they are given in (not the speed, which scales the time given to it,
/// nor how see-through it is and how high its waves stand, which 3D alone reads).
pub const HORIZON_UNIFORMS: [&str; 24] = [
    "body",
    "deep",
    "core",
    "glintColor",
    "tint",
    "glow",
    "glowSize",
    "glints",
    "middle",
    "reach",
    "stretch",
    "soft",
    "halo",
    "water",
    "curve",
    "small",
    "rings",
    "ringCount",
    "drift",
    "ripples",
    "waveStrength",
    "waveSpeed",
    "waveLength",
    "waveTurb",
];
impl HorizonParams {
    /// Those, in that order.
    pub const fn uniforms(&self) -> [Given; HORIZON_UNIFORMS.len()] {
        use Given::{Color, Number};
        [
            Color(self.body),
            Color(self.deep),
            Color(self.core),
            Color(self.glint_color),
            Color(self.tint),
            Number(self.glow),
            Number(self.glow_size),
            Number(self.glints),
            Number(self.middle),
            Number(self.reach),
            Number(self.stretch),
            Number(self.soft),
            Number(self.halo),
            Number(self.water),
            Number(self.curve),
            Number(self.small),
            Number(self.rings),
            Number(self.ring_count),
            Number(self.drift),
            Number(self.ripples),
            Number(self.wave_strength),
            Number(self.wave_speed),
            Number(self.wave_length),
            Number(self.wave_turb),
        ]
    }
    /// All of them, in today's order (a colour's three, then the next).
    pub fn values(&self) -> Vec<f64> {
        let ones = [self.glow, self.glow_size, self.glints, self.middle, self.reach, self.stretch, self.soft, self.halo, self.water, self.curve, self.small, self.rings];
        let more = [self.ring_count, self.drift, self.ripples, self.speed, self.see_through, self.relief, self.wave_strength, self.wave_speed, self.wave_length, self.wave_turb];
        [&self.deep[..], &self.body, &self.core, &self.glint_color, &self.tint, &ones, &more].concat()
    }
}
