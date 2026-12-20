//! What today's Play in 3D tells the graphics card as it draws its gate's open event horizon, the rippling disc in the ring, in two steps. First a square
//! picture of it (`picture`: today's `lib/glHorizon.ts` `HorizonRenderer.draw`), by the game's own programs: its surface, its foam as it opens and closes.
//! Then that picture laid on a sheet of real points held by the ring, bent and standing in waves (`disc`: today's `tuner/camera/gateWorld.ts`
//! `GateWorld.disc`), with what is picked before (`prepare`: the picture's size, `picture_size`; what the sheet is told, `surface`) and after (`clear_of`:
//! how see-through it is from where the eye is). Every uniform by today's name, each draw call with the card's state then, as plain data; the sheet's
//! mesh (`sheet`). Sums in 64 bits as today's, made 32 where today's hands a number to the card. Held to today's to the bit: `tests/horizon_told.rs`.
//! Not told here: `u_see` (the view's), the pictures' units (`u_phaseMap`, `u_drawn`, `u_disc_`), and what every program of the scene is told of its
//! light and air. Nothing is asked of memory after a room's first drawings.
pub mod picture;

use super::{HorizonParams, MAX_WAVES, WAVE_SECONDS, Wave};
use crate::vortex::behind::{Vortex, bend_at, clear_at, whirl_at};
use crate::vortex::disc::swell_at;
use crate::vortex::own::{in_sea, own_of};
use crate::vortex::{Kind, Passage, SHUTS, VortexParams, WHEN};
use base::sums::length;
use forms::gate::told::{Footing, centre_for};
pub use picture::{Blend, Laid, PictureDraw, PictureSink, State, Step, Target, Veil, pictured, pictures};

/// The event horizon's radius, m (today's `gateShine.ts` `HORIZON_RADIUS`: the art's, a ring 6.7 m across being 756 of its units).
pub const HORIZON_RADIUS: f64 = super::HORIZON.r * (6.7 / 756.0);
/// How big its picture may be, px: as it is seen, twice over.
pub const SIZES: [usize; 7] = [256, 384, 512, 768, 1024, 1280, 1536];
/// The picture: eight bits a channel (RGBA8), its colours times how much of it there is (alpha), read smoothly (LINEAR), held at its edges
/// (CLAMP_TO_EDGE); once drawn, smaller copies of it are made (mipmaps, read LINEAR_MIPMAP_LINEAR), read up to so many times along a slant (anisotropy)
/// where the card can.
pub const ANISOTROPY: f64 = 8.0;
/// Its sheet: rings from its middle to the gate, points round it.
pub const SHEET: [usize; 2] = [96, 448];
/// How much of its light blooms (today's `BLOOMS.horizon`): the sheet's `u_gain` as its light alone is drawn.
pub const BLOOM: f64 = 0.3;

/// The size its picture is drawn at, seen `across` px wide, where it `was` drawn at (0: not yet): the first that is twice as big as it is seen, the
/// biggest past them all; smaller only once well under it, not back and forth at each step.
pub fn picture_size(across: f64, was: usize) -> usize {
    let size = SIZES.iter().copied().find(|s| *s as f64 >= across * 2.0).unwrap_or(SIZES[SIZES.len() - 1]);
    if size > was || across * 2.6 < size as f64 { size } else { was }
}

/// A skin's corners (from its middle to its edge, round it: two numbers each) and its triangles (today's `glVortex.ts` `skin`).
pub fn skin([rings, round]: [usize; 2]) -> (Vec<f32>, Vec<u16>) {
    let (mut corners, mut triangles) = (Vec::with_capacity((rings + 1) * (round + 1) * 2), Vec::with_capacity(rings * round * 6));
    for i in 0..=rings {
        for j in 0..=round {
            corners.extend([(i as f64 / rings as f64) as f32, (j as f64 / round as f64) as f32]);
            if i == rings || j == round {
                continue;
            }
            let at = i * (round + 1) + j;
            triangles.extend([at, at + 1, at + round + 1, at + 1, at + round + 2, at + round + 1].map(|k| k as u16));
        }
    }
    (corners, triangles)
}
/// The event horizon's sheet: 43,553 corners, 258,048 triangles' corners (86,016 triangles).
pub fn sheet() -> (Vec<f32>, Vec<u16>) {
    skin(SHEET)
}

/// What a program has been told, by name, in the order each was first told.
pub type Table = Vec<(&'static str, Vec<f32>)>;
/// A program's uniforms, kept from one drawing to the next.
#[derive(Clone, Debug, Default)]
pub(crate) struct Program {
    pub(crate) table: Table,
}
impl Program {
    pub(crate) fn tell(&mut self, name: &'static str, values: impl Iterator<Item = f32>) {
        match self.table.iter_mut().find(|(n, _)| *n == name) {
            Some(at) => {
                at.1.clear();
                at.1.extend(values);
            }
            None => self.table.push((name, values.collect())),
        }
    }
    pub(crate) fn f64s(&mut self, name: &'static str, values: &[f64]) {
        self.tell(name, values.iter().map(|v| *v as f32));
    }
}

/// How a picture's renderer starts: the clock its water begins at (today's a chance's, 0 to 1000 s); whether its player asked for less motion
/// (it fades in and stands still); whether its light is measured (a small copy drawn again; the gate's own is).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Start {
    pub clock: f64,
    pub still: bool,
    pub measure: bool,
}
/// What a picture's renderer keeps from one frame to the next (today's `HorizonRenderer`'s own): its clock, s; when it was last drawn; since when it is
/// drawn and whether it was found open then; how visible it is; how much of it is its calm water; its phases' map's size; whether it stands still.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Kept {
    pub(crate) clock: f64,
    pub(crate) drawn_at: f64,
    pub(crate) shown: Option<(f64, bool)>,
    pub(crate) alpha: f64,
    pub(crate) calm: f64,
    pub(crate) px: usize,
    pub(crate) done: bool,
}
/// The room its drawings are told in, kept from one to the next: its programs' uniforms, its picture's renderer while there is one, its picture's size.
#[derive(Clone, Debug)]
pub struct Room {
    /// How the next renderer starts (one is made as the gate opens, let go once it has closed).
    pub start: Start,
    pub(crate) kept: Option<Kept>,
    size: usize,
    pub(crate) phase: Table,
    pub(crate) surface: Program,
    pub(crate) foam: Program,
    pub(crate) blur: Program,
    disc: Program,
}
impl Room {
    pub fn new(start: Start) -> Room {
        Room { start, kept: None, size: 0, phase: Table::new(), surface: Program::default(), foam: Program::default(), blur: Program::default(), disc: Program::default() }
    }
    pub(crate) fn renderer(&mut self) -> &mut Kept {
        let start = self.start;
        self.kept.get_or_insert(Kept { clock: start.clock, drawn_at: f64::NEG_INFINITY, shown: None, alpha: 0.0, calm: 1.0, px: 0, done: false })
    }
    /// Whether there is an event horizon to draw.
    pub fn shown(&self) -> bool {
        self.kept.is_some()
    }
    /// Its picture's size, px (0: none).
    pub fn size(&self) -> usize {
        self.size
    }
    /// How much of it is its calm water as last drawn, its clock then (s), how visible it was, whether it stands still (less motion).
    pub fn calm(&self) -> f64 {
        self.kept.map_or(0.0, |k| k.calm)
    }
    pub fn time(&self) -> f64 {
        self.kept.map_or(0.0, |k| k.clock)
    }
    pub fn alpha(&self) -> f64 {
        self.kept.map_or(0.0, |k| k.alpha)
    }
    pub fn done(&self) -> bool {
        self.kept.is_some_and(|k| k.done)
    }
}

/// What the gate does now, of what its event horizon hangs on (today's `GateNow`): the server's time, ms; how its surface and its opening look; its
/// wormhole; the opening whose vortex shows (none known: as an iris in the way); what touched it; whether it is under the sea; what it stands on; the
/// lightning it reflects (how bright, from which side: today's `currentFlash`).
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    pub ms: f64,
    pub horizon: &'a HorizonParams,
    pub look: &'a VortexParams,
    pub passage: Option<Passage>,
    pub vortex: Option<Vortex>,
    pub ripples: &'a [Wave],
    pub sea: bool,
    pub footing: Footing,
    pub sheen: [f64; 2],
}
impl Now<'_> {
    /// Its wormhole while its event horizon is drawn: as it opens and is open, and until it is gone as it closes.
    pub fn drawn(&self) -> Option<Passage> {
        self.passage.filter(|p| p.kind == Kind::Opening || self.ms - p.at < SHUTS.gone)
    }
    /// The gate's middle over the ground, m.
    pub fn centre(&self) -> f64 {
        centre_for(self.footing)
    }
    fn clear(&self) -> bool {
        self.vortex.is_some_and(|v| v.clear)
    }
}

/// What the sheet is told of the surface (today's `GateWorld`'s `surface`): how it is bent; the wave over it; what comes back of it; its ripples; how
/// high they stand and how its calm water's waves run; its whirlpool and its look; how much of it is calm water and its clock; its settings.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Surface {
    pub bent: [f64; 3],
    pub swell: [f64; 4],
    pub backwash: f64,
    pub waves: [f32; MAX_WAVES * 4],
    pub ripple: [f64; 3],
    pub whirl: [f64; 4],
    pub whirled: [f64; 4],
    pub calm: [f64; 2],
    pub params: HorizonParams,
}

/// The waves the vortex makes as it sinks back into the surface's middle: from when (ms from when it is back in), how strong.
const SINKS: [[f64; 2]; 2] = [[-250.0, 1.6], [130.0, 1.2]];
/// The fine ripples the vortex sends over it as it sinks back in, `ms` into the opening (today's `wavesOf`'s own, before those already there).
fn sinking(ms: f64, now: f64, p: &VortexParams) -> ([Wave; 2], usize) {
    let mut all = ([Wave { x: 0.0, y: 0.0, at: 0.0, strong: None }; 2], 0);
    if p.fine_waves > 0.0 {
        for [from, strong] in SINKS {
            let at = now - (ms - (WHEN.flat + p.wave_start + from));
            if at < now && now - at < WAVE_SECONDS * 1000.0 {
                all.0[all.1] = Wave { x: 0.0, y: 0.0, at, strong: Some(strong * p.fine_waves) };
                all.1 += 1;
            }
        }
    }
    all
}
/// What a shader is given of the ripples alive at `now`, the sinking vortex's first where it opens (`opening`: so many ms into it), then as many of
/// those that touched it as there is room left for (today's `waveUniforms` of `wavesOf`).
pub fn waves_told(opening: Option<(f64, &VortexParams)>, others: &[Wave], now: f64) -> [f32; MAX_WAVES * 4] {
    let (own, n) = opening.map_or(([Wave { x: 0.0, y: 0.0, at: 0.0, strong: None }; 2], 0), |(ms, p)| sinking(ms, now, p));
    let others = if n == 0 { others } else { &others[others.len().saturating_sub(MAX_WAVES - n)..] };
    let all = || own[..n].iter().chain(others).filter(|w| now - w.at < WAVE_SECONDS * 1000.0 && now >= w.at);
    let mut out = [0.0; MAX_WAVES * 4];
    for (i, w) in all().skip(all().count().saturating_sub(MAX_WAVES)).enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&[w.x as f32, w.y as f32, ((now - w.at) / 1000.0) as f32, w.strong.unwrap_or(1.0) as f32]);
    }
    out
}

/// How the surface is bent where it is drawn so: how far out at the rim of the vortex's base, in its radius (none behind an iris, until the vortex is
/// back in), that base's radius, how it curves from the ring.
pub fn bent_of(now: &Now, passage: &Passage) -> [f64; 3] {
    let since = now.ms - passage.at;
    let opens = passage.kind == Kind::Opening && since.is_finite();
    let [far, base, curve] = if opens { bend_at(since, &in_sea(&own_of(passage.at, now.look), now.sea).shape, HORIZON_RADIUS, now.look) } else { [0.0, 0.0, 1.0] };
    [if now.clear() || since > WHEN.flat { far / HORIZON_RADIUS } else { 0.0 }, base, curve]
}
/// What the sheet is told of the surface at the beat `beat` (ms), its picture drawn before (its calm water and its clock are that drawing's); none
/// where no event horizon is drawn.
pub fn surface(room: &Room, now: &Now, beat: f64) -> Option<Surface> {
    let (passage, look, params) = (now.drawn()?, now.look, now.horizon);
    let since = now.ms - passage.at;
    let opens = passage.kind == Kind::Opening && since.is_finite();
    let [run, high] = if opens { swell_at(since, look) } else { [0.0, 0.0] };
    let [tip, much, clock] = if opens && now.clear() { whirl_at(since, look) } else { [0.0; 3] };
    Some(Surface {
        bent: bent_of(now, &passage),
        swell: [run, high * look.waves, 1.0 / look.wave_width, 1.0 / (look.wave_rings * look.wave_width)],
        backwash: look.wave_back,
        waves: waves_told(opens.then_some((since, look)), now.ripples, beat),
        ripple: [look.ripple_high, params.wave_speed, params.wave_length],
        whirl: [tip / HORIZON_RADIUS, much, 0.45 * look.spiral_whip * much, clock],
        whirled: [look.spiral_twist, look.spiral_glints, look.spiral_spin, look.spiral_water],
        calm: [params.relief * room.calm(), room.time()],
        params: *params,
    })
}

/// The event horizon's picture drawn, before anything else is, and what its sheet is then told (today's `prepare`, its event horizon's part): seen
/// `across` px wide, at the beat `beat` (ms). Each draw call of the picture is given to `sink`. None where none is drawn: its renderer is let go.
pub fn prepare(room: &mut Room, now: &Now, beat: f64, across: f64, sink: PictureSink) -> Option<Surface> {
    let Some(passage) = now.drawn() else {
        (room.kept, room.size) = (None, 0);
        return None;
    };
    room.size = picture_size(across, room.size);
    let state = State {
        params: now.horizon,
        vortex: now.look,
        waves: now.ripples,
        passage,
        ms: now.ms - passage.at,
        veil: None,
        px: room.size,
        bent: Some(bent_of(now, &passage)),
        sheen: now.sheen,
    };
    pictured(room, &state, beat, sink);
    surface(room, now, beat)
}

/// How see-through the event horizon is, seen from `eye` (m, the gate's own frame; `centre`: its middle over the ground): from behind only, coming as
/// one walks round to its back (today's `from`).
pub fn clear_of(now: &Now, eye: [f64; 3], centre: f64) -> f64 {
    let Some(passage) = now.passage else { return 0.0 };
    let far = length([eye[0], eye[1] - centre, eye[2]]);
    let back = -eye[2] / if far > 0.5 { far } else { 0.5 };
    let behind = back * 5.0;
    let behind = if behind > 1.0 {
        1.0
    } else if behind > 0.0 {
        behind
    } else {
        0.0
    };
    now.horizon.see_through * behind * clear_at(passage.kind, now.ms - passage.at, now.look, now.sea)
}

/// Which drawing of the sheet: over all that is behind it; its place alone, before the kawoosh (its depth, the caller having put the colours off and
/// pushed it back: today's polygon offset 2, 8); its light alone, for the bloom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Whole,
    Place,
    Light,
}
impl Way {
    /// Its `u_gain`, and whether its depth is written.
    pub fn asked(self) -> (f64, bool) {
        match self {
            Way::Whole => (1.0, false),
            Way::Place => (1.0, true),
            Way::Light => (BLOOM, false),
        }
    }
}
/// The card's state at a draw call of the sheet: whether its colours are written (none: as the caller left them), whether its depth is, whether it
/// is drawn where it is as near as what is there (LEQUAL; else the caller's own test), and how it is laid over what is behind it (always `Over`).
/// All its triangles each time: `count` corners, numbered in 16 bits. After the last, the depth is written again and nothing is laid over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sheeted {
    pub colour: Option<bool>,
    pub depth: bool,
    pub nearest: bool,
    pub blend: Blend,
    pub count: usize,
}
/// Who is given a draw call of the sheet: the card's state then, what its program has been told by then.
pub type Sink<'a> = &'a mut dyn FnMut(&Sheeted, &Table);
/// A draw call of the sheet.
#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub state: Sheeted,
    pub told: Table,
}

/// The sheet's settings, of the surface's, in the order they are told in.
fn settings(p: &HorizonParams) -> [(&'static str, f64); 10] {
    [
        ("u_waveSpeed", p.wave_speed),
        ("u_waveTurb", p.wave_turb),
        ("u_waveLength", p.wave_length),
        ("u_waveStrength", p.wave_strength),
        ("u_water", p.water),
        ("u_curve", p.curve),
        ("u_small", p.small),
        ("u_rings", p.rings),
        ("u_ringCount", p.ring_count),
        ("u_drift", p.drift),
    ]
}
/// The event horizon's sheet drawn (today's `disc`): `clear`, how see-through it is from where the eye is (`clear_of`); `centre`, the gate's middle
/// over the ground, m. Each draw call given to `sink`: one, or two where its calm water stands in waves that fold over one another, seen aslant (its
/// depth first, then its colour only where it is the nearest). Nothing where no event horizon is drawn.
pub fn disc(room: &mut Room, s: &Surface, (clear, centre): (f64, f64), way: Way, sink: Sink) {
    if room.kept.is_none() {
        return;
    }
    let ((gain, depth), t) = (way.asked(), &mut room.disc);
    t.f64s("u_gain", &[gain]);
    t.f64s("u_solid", &[1.0 - clear]);
    t.f64s("u_centre", &[centre]);
    t.f64s("u_bent", &s.bent);
    t.f64s("u_swell", &s.swell);
    t.f64s("u_backwash", &[s.backwash]);
    t.tell("u_waves", s.waves.iter().copied());
    t.f64s("u_ripple", &s.ripple);
    t.f64s("u_whirl", &s.whirl);
    t.f64s("u_whirled", &s.whirled);
    t.f64s("u_calm", &s.calm);
    for (name, v) in settings(&s.params) {
        t.f64s(name, &[v]);
    }
    let count = SHEET[0] * SHEET[1] * 6;
    // (A whirlpool has a near side and a far one.)
    let whirls = s.whirl[1] > 0.0;
    if !depth && s.calm[0] > 0.0 && !whirls {
        sink(&Sheeted { colour: Some(false), depth: true, nearest: false, blend: Blend::Over, count }, &t.table);
        sink(&Sheeted { colour: Some(true), depth: false, nearest: true, blend: Blend::Over, count }, &t.table);
    } else {
        sink(&Sheeted { colour: None, depth: depth || whirls, nearest: false, blend: Blend::Over, count }, &t.table);
    }
}
/// The same, its draw calls as a list.
pub fn discs(room: &mut Room, s: &Surface, seen: (f64, f64), way: Way) -> Vec<Draw> {
    let mut all = Vec::new();
    disc(room, s, seen, way, &mut |state, told| all.push(Draw { state: *state, told: told.clone() }));
    all
}
