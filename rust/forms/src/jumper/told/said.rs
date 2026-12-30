//! What a caller gives of the jumper as it is shown, and what it is given back: the draw calls' kinds and the card's state at each.
use super::super::V3;
use super::Table;

/// How it is shown: so far over the ground, m; its cockpit's lamps lit and its aft cabin's (0 to 1); its side lamps and its dashboard apart from
/// those (none: as the cockpit's), and each group of its lamps by its place among them, where they are told apart (`sim::aboard::groups`; none: by those); its dimmers, each 0 all down to 1 all up (none: all up); its engines lit; its ramp turned down so far
/// (radians; 0 shut); its pods so much of the way out; the door between its rooms so far open; its headlight lit; its weapon bays so far out; the
/// Tel'tak's landing gear so far out, with the panels that go with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub lift: f64,
    pub power: [f64; 2],
    pub panels: Option<[f64; 2]>,
    pub dials: Option<[f64; 3]>,
    pub groups: Option<[f64; 6]>,
    pub drive: f64,
    pub turn: f64,
    pub pods: f64,
    pub door: f64,
    pub head: f64,
    pub weapons: f64,
    pub gear: f64,
    pub hood: f64,
    /// How much of its white lights' light is taken (night vision).
    pub whites: f64,
    /// How near the ground it is, 1 stood on it, 0 out of its reach (`draw/shaders/teltak_nooks.wgsl`: how dark that is under it).
    pub low: f64,
}
/// The eye, on the chart: where, its right and its up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub at: V3,
    pub right: V3,
    pub up: V3,
}
/// The world's light where it stands (the star's on a face turned to it, the sky's on level ground, the sunlit ground's onto a face turned down
/// once known), how the eye has adapted (1 by day), and how much of that light one cd/m² is (0: the eye not open yet).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldLight {
    pub direct: V3,
    pub ambient: V3,
    pub ground: Option<V3>,
    /// The way that comes from on the whole, on the chart, and the sine of half its width: 1, all the ground under it.
    pub ground_to: [f64; 4],
    /// Close to its star: that one's light on a face turned to it, and the sine of how wide it is there (`direct` is then what is left of a beam).
    pub wide: [f64; 4],
    pub adapt: f64,
    pub cd: f64,
}
/// A mesh of it: the ship's own (its pods' parts, its door's leaves and its weapon bays' by their number in the ship's lists), the nozzles'
/// glows (`glows()`), the headlight's (`head_glow()`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Outside,
    Fore,
    Aft,
    Ramp,
    Pod(usize),
    Leaf(usize),
    Weapon(usize),
    /// The Tel'tak's wings and its hatch.
    Moved(usize),
    Glass,
    Glow(usize),
    HeadGlow,
}
/// Which faces are left out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cull {
    Front,
    Back,
    Off,
}
/// When a call is drawn, and the card's state then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pass {
    /// Into its own picture from the sun (`SUN_PX` a side, a depth alone): what turns its back on the sun (the front faces left out), nothing
    /// blended, no stencil, held to the depths and writing its own.
    Sun,
    /// Into the shadow map the scene has bound, as the scene set it: the front faces left out; the rest (depth, blend) the scene's.
    Cast,
    /// Into what the scene draws now: the back faces left out, nothing blended, its depth written; held to the depths as the scene has it.
    Solid,
    /// Its panes: the back faces left out, laid over what is there (ONE, ONE_MINUS_SRC_ALPHA), no depth written.
    Glass,
    /// A glow: as its panes, no face left out.
    Glow,
}
/// The card's state at a call: what is not the jumper's to say (`None`) is as the scene left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    pub cull: Cull,
    pub blend: Option<bool>,
    pub depth_write: Option<bool>,
    pub depth_test: Option<bool>,
    pub stencil: Option<bool>,
}
impl Pass {
    pub fn state(self) -> State {
        let (cull, blend, depth_write) = match self {
            Pass::Sun => (Cull::Front, Some(false), Some(true)),
            Pass::Cast => (Cull::Front, None, None),
            Pass::Solid => (Cull::Back, Some(false), Some(true)),
            Pass::Glass => (Cull::Back, Some(true), Some(false)),
            Pass::Glow => (Cull::Off, Some(true), Some(false)),
        };
        let sun = self == Pass::Sun;
        State { cull, blend, depth_write, depth_test: sun.then_some(true), stencil: sun.then_some(false) }
    }
}
/// A step of its drawing, in today's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step<'a> {
    /// Its picture from the sun begun: no picture bound at `UNITS[0]`, its own frame buffer bound (no colour, the depth), the view `SUN_PX` a
    /// side, the depth emptied. After its calls (`SunDone`) no frame buffer is bound and the scene's state is as it was.
    Sun,
    SunDone,
    /// Its pictures bound for what follows: its depths from the sun at `UNITS[0]`, its glyphs at `UNITS[1]`.
    Pictures,
    /// A draw call: all of a mesh's triangles, once; what the program has been told by then.
    Draw(Pass, Part, &'a Table),
}
