//! What today's Play in 3D tells the graphics card as it draws its gate's kawoosh, the unstable vortex bursting out of the opening wormhole (today's
//! `tuner/camera/gateWorld.ts` `GateWorld.vortex`, `drawVortex` and `lay`, the part of `prepare` that says whether there is any of it; `lib/glVortex.ts`
//! `VortexBody.draw`, `drawBubbles`, `nearestFirst`; `lib/glBlur.ts` `lay`). A frame of it, in order (`vortex`): a picture of its own begun, four
//! samples a pixel (`Step::Begin`); what may stand before it and the event horizon's sheet drawn there, their depth alone (`Step::Hide`,
//! `Step::Place`: the caller's); its puffs' places for the card, the nearest first (`Step::Places`); its puffs, its body and its spray, twice: which
//! of them shows at each place, then the colours of that one alone; its bubbles under the sea; all of it made one sample a pixel
//! (`Step::Resolve`), blurred where it is soft or moves, and laid over the view. Later, its light alone over the bloom (`lay`).
//! Every uniform by today's name, each draw call with the card's state then, as plain data (the horizon's way: `horizon::told`). Sums in 64 bits as
//! today's, made 32 where today's hands a number to the card. Held to today's to the bit: `tests/vortex_told.rs`.
//! Not told here: the pictures' units (`u_disc_`, `u_drawn`, `u_picture`: all 0), and what every program of the scene is told of its light and air.
mod body;

use super::behind::{Vortex, behind_at, last_of};
use super::disc::{haze_at, smear_at};
use super::own::{Own, in_sea, own_of};
use super::plume::{BOILS, PUFF_FLOATS, PUFFS, Puff, reach_at};
use super::{VortexParams, WHEN};
use crate::horizon::told::picture::HAZE;
pub use crate::horizon::told::{Blend, Table};
use crate::horizon::told::{HORIZON_RADIUS, Now, Program, skin};
use base::sums::{round, sqrt};
use body::{body_drawn, shape};

/// At most this many pixels of it are drawn (today's `gateWorld.ts` `MOST_PIXELS`).
pub const MOST_PIXELS: f64 = 1_100_000.0;
/// How far its outline is blurred at the most, of the disc's width.
pub const EDGE: f64 = 0.05;
/// Its body's skin, rings from its tip to its foot and points round; a puff's, where it is seen from all round.
pub const BODY: [usize; 2] = [52, 72];
pub const PUFF: [usize; 2] = [12, 28];
/// The tufts of its spray, a square each; its bubbles under the sea, a square each.
pub const TUFTS_OF_SPRAY: usize = 1500;
pub const BUBBLES_DRAWN: usize = 900;
/// The samples a pixel of the picture it is drawn into (as many as the card allows, four at the most): a colour that only says how many of a pixel's
/// samples are covered (RGBA4, the shaders' first output), the colour drawn (RGBA8, their second, the one kept), a depth (24 bits).
pub const SAMPLES: usize = 4;
/// The side of its picture while it is drawn unseen, px.
pub const UNSEEN: usize = 16;
/// How much of its light blooms (today's `BLOOMS.horizon`): `lay`'s gain over the bloom.
pub const BLOOM: f64 = 0.3;

/// Its body's mesh, a puff's (two numbers a corner: along it, round it) and its spray's (a square a tuft, its four corners told its number, twice).
pub fn body() -> (Vec<f32>, Vec<u16>) {
    skin(BODY)
}
pub fn puff() -> (Vec<f32>, Vec<u16>) {
    skin(PUFF)
}
pub fn tufts() -> (Vec<f32>, Vec<u16>) {
    let corners = (0..TUFTS_OF_SPRAY * 8).map(|i| (i / 8 + 1) as f32).collect();
    let triangles = (0..TUFTS_OF_SPRAY * 6).map(|i| (4 * (i / 6) + [0, 1, 2, 1, 3, 2][i % 6]) as u16).collect();
    (corners, triangles)
}

/// The greater and the lesser as today's `Math.max` and `Math.min` give them (the first where they are equal).
pub(super) fn most(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}
pub(super) fn least(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

/// The kawoosh there is to draw: its opening, how long it has been clear (ms), how far out it is (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Out {
    pub vortex: Vortex,
    pub ms: f64,
    pub reach: f64,
}
/// That opening's own shape, under the sea or not (today's `ownFor`).
fn own_for(at: f64, now: &Now) -> Own {
    in_sea(&own_of(at, now.look), now.sea)
}
/// Whether there is some of it now (today's `prepare`, its `own`): out past a hair's breadth, or, under the sea, while its bubbles last.
pub fn out_now(now: &Now) -> Option<Out> {
    let vortex = now.vortex?;
    let ms = if vortex.clear { now.ms - vortex.at } else { -1.0 };
    let reach = if ms > WHEN.burst && ms < last_of(now.sea) { reach_at(ms, own_for(vortex.at, now).shape.length) } else { 0.0 };
    (reach > 0.02 || (now.sea && ms > WHEN.burst && ms < last_of(true))).then_some(Out { vortex, ms, reach })
}

/// Which program draws: the kawoosh's own (its puffs, body and spray), its bubbles', the blur's, the one that lays a picture over the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Vortex,
    Bubbles,
    Blur,
    Lay,
}
/// What is drawn into: its picture of many samples; the plume's picture (RGBA8, LINEAR, held at its edges), which `lay` reads; the view itself
/// (today's: no framebuffer bound, the window's size).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Samples,
    Plume,
    View,
}
/// What is drawn: a puff's skin once a puff (its place and its look the instance's eight numbers, two `vec4` at 1 and 2); the body's skin; the
/// spray's tufts; a bubble's square, a strip of four corners with nothing to them, once a bubble; one triangle's three corners with nothing to
/// them, that covers the picture; a square's strip of four corners (0, 0 to 1, 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mesh {
    Puffs,
    Body,
    Tufts,
    Bubbles,
    Corner,
    Square,
}
/// How a draw call stands to the depths: not held to them; drawn where it is as near as what is there (LEQUAL), its own depth written; drawn only
/// where its depth is the one there (EQUAL), nothing written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Depth {
    Off,
    Nearest,
    Same,
}
/// A draw call of the kawoosh's, with the card's state: into what, how big (px); so many corners (`mesh`'s triangles', numbered in 16 bits, or a
/// strip's), so many times (0: once, not by instances); whether its colours are written; its depth; how it is laid over what is there; whether a
/// pixel's samples are covered by how much of it there is (SAMPLE_ALPHA_TO_COVERAGE). No face is left out (cull off), nothing is cut (scissor and
/// stencil off).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub by: By,
    pub target: Target,
    pub size: [usize; 2],
    pub mesh: Mesh,
    pub count: usize,
    pub instances: usize,
    pub colour: bool,
    pub depth: Depth,
    pub blend: Blend,
    pub coverage: bool,
}
/// A step of the frame, in today's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step<'a> {
    /// Its picture of many samples made the target, so big, emptied (colours 0, 0, 0, 0; depth 1): depth held LEQUAL and written, colours written,
    /// nothing blended, culled or cut.
    Begin { size: [usize; 2] },
    /// The caller draws there what may stand before it, its depth alone (colours off).
    Hide,
    /// The caller draws there the event horizon's sheet, its place alone (`horizon::told::Way::Place`), colours off, pushed back (polygon offset 2,
    /// 8). After it the colours are written again.
    Place,
    /// Its puffs' places, the nearest to the eye first, eight numbers each: written at the start of the instances' buffer (room for `PUFFS + BOILS`).
    Places(&'a [f32]),
    /// A draw call, and what its program has been told by then.
    Draw(Drawn, &'a Table),
    /// What was drawn (the samples' second colour) made one sample a pixel, as it is (NEAREST): into the picture set aside for the blur (RGBA8,
    /// LINEAR, held at its edges; the blur reads it as `u_drawn`), or straight into the plume's. The plume's picture is so big by then.
    Resolve { blurred: bool, size: [usize; 2] },
}
/// Who is given each step.
pub type Sink<'a> = &'a mut dyn FnMut(Step);

/// The room its drawings are told in, kept from one frame to the next: its programs' uniforms, the puffs of the opening shown, their places.
#[derive(Clone, Debug)]
pub struct Room {
    body: Program,
    bubbles: Program,
    blur: Program,
    lay: Program,
    puffs: Option<(f64, Vec<Puff>)>,
    places: Vec<f32>,
    all: Vec<f32>,
    order: Vec<(f32, usize)>,
}
impl Default for Room {
    fn default() -> Room {
        Room::new()
    }
}
impl Room {
    pub fn new() -> Room {
        let floats = (PUFFS + BOILS) * PUFF_FLOATS;
        Room {
            body: Program::default(),
            bubbles: Program::default(),
            blur: Program::default(),
            lay: Program::default(),
            puffs: None,
            places: vec![0.0; floats],
            all: Vec::with_capacity(floats),
            order: Vec::with_capacity(PUFFS + BOILS),
        }
    }
}

/// How a frame is seen: the view's matrix (`u_see`, sixteen numbers, columns first); the window, device px; how many px a metre is, a metre off; how
/// big the disc is seen, px; the eye (m, the gate's own frame); how the event horizon is bent (its `Surface::bent`; 0, 0, 1 before any); whether
/// this is one of the gate's first three frames (today's `warmed < 3`: drawn once unseen, nowhere, 16 px, so that nothing is compiled as it bursts).
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    pub see: &'a [f64; 16],
    pub w: f64,
    pub h: f64,
    pub px: f64,
    pub across: f64,
    pub eye: [f64; 3],
    pub bent: [f64; 3],
    pub first: bool,
}

/// The vortex and its bubbles into their picture (today's `drawVortex`): `v`, the one there is, or the one drawn unseen at first.
fn drawn(room: &mut Room, now: &Now, seen: &Seen, (v, there): (&Out, bool), size: [usize; 2], sink: Sink) {
    let (own, centre, look) = (own_for(v.vortex.at, now), now.centre(), now.look);
    let t = &mut room.body;
    t.tell("u_see", seen.see.iter().map(|s| if there { *s as f32 } else { 0.0 }));
    let behind = behind_at(v.ms, &own.shape, HORIZON_RADIUS, look);
    t.f64s("u_behind", &[behind.water, behind.base, look.behind_mist, look.behind_spread]);
    t.f64s("u_over", &behind.over);
    t.f64s("u_bent", &seen.bent);
    t.f64s("u_behindClock", &[behind.clock, own.seed]);
    if v.reach > 0.02 {
        body_drawn(room, &own, v, (centre, look.white, seen.eye), size, sink);
    }
    if there && now.sea {
        let t = &mut room.bubbles;
        t.tell("u_see", seen.see.iter().map(|s| *s as f32));
        t.f64s("u_view", &[(2.0 * seen.px) / seen.w, (2.0 * seen.px) / seen.h, 0.0, 0.0]);
        shape(t, &own, centre, 1.0);
        t.f64s("u_ms", &[v.ms]);
        t.f64s("u_cut", &[1e6]);
        t.f64s("u_when", &[WHEN.burst, WHEN.full, WHEN.flat]);
        let state = Drawn {
            by: By::Bubbles,
            target: Target::Samples,
            size,
            mesh: Mesh::Bubbles,
            count: 4,
            instances: BUBBLES_DRAWN,
            colour: true,
            depth: Depth::Nearest,
            blend: Blend::Off,
            coverage: true,
        };
        sink(Step::Draw(state, &t.table));
    }
}

/// How big its picture is, px: the window's, less where that is more than `MOST_PIXELS`, and less again right up against it (all its layers fill
/// the view there); and how much smaller than the window that is (today's `k`). By sixteenths, the next one up: a step nearer would be another size
/// else, and all its pictures made again at each frame of a walk up to it.
pub fn picture_size(seen: &Seen) -> ([usize; 2], f64) {
    let near = least(1.0, most(0.45, 1.3 - 0.75 * most(0.0, seen.across / seen.h - 0.4)));
    let k = least(1.0, sqrt(MOST_PIXELS / (seen.w * seen.h))) * (near * 16.0).ceil() / 16.0;
    (if seen.first { [UNSEEN, UNSEEN] } else { [round(seen.w * k) as usize, round(seen.h * k) as usize] }, k)
}

/// The kawoosh over the view (today's `GateWorld.vortex`), each step given to `sink`: nothing where there is none of it (`out`: `out_now`'s), but
/// in the gate's first frames, when it is drawn unseen. After it the depths are tested again (today's leaves DEPTH_TEST on, nothing blended).
pub fn vortex(room: &mut Room, now: &Now, out: Option<&Out>, seen: &Seen, sink: Sink) {
    if out.is_none() && !seen.first {
        return;
    }
    let (size, k) = picture_size(seen);
    sink(Step::Begin { size });
    if out.is_some() {
        sink(Step::Hide);
        sink(Step::Place);
    }
    let unseen = Out { vortex: Vortex { at: 1.0, clear: true }, ms: WHEN.full, reach: 1.0 };
    drawn(room, now, seen, (out.unwrap_or(&unseen), out.is_some()), size, sink);
    let look: &VortexParams = now.look;
    let across = least(seen.across, seen.h * 1.5) * k;
    let soft = out.map_or(0.0, |own| HAZE * look.haze * haze_at(own.ms) * across);
    let edge = EDGE * look.edge * across;
    let [nearer, wider] = out.map_or([0.0, 0.0], |own| {
        let shape = own_for(own.vortex.at, now).shape;
        smear_at(own.ms, shape.length, &shape.widths(), look.motion)
    });
    let blurred = soft > 0.3 || edge > 0.3 || (nearer + wider).abs() > 0.004;
    sink(Step::Resolve { blurred, size });
    if blurred {
        // (It grows from the middle of its head, where that is seen.)
        let at = out.map_or([0.0, 0.0, 0.0, 1.0], |own| [0.0, now.centre(), own.reach, 1.0]);
        let across = |i: usize| (0..4).fold(0.0, |s, j| s + at[j] * seen.see[j * 4 + i]);
        let (x, y, d) = (across(0), across(1), across(3));
        let t = &mut room.blur;
        t.f64s("u_size", &[size[0] as f64, size[1] as f64]);
        t.f64s("u_grows", &if d > 0.3 { [0.5 + (0.5 * x) / d, 0.5 + (0.5 * y) / d, nearer + wider] } else { [0.5, 0.5, 0.0] });
        t.f64s("u_disc", &[0.0, 0.0, 1.0, 0.0]);
        t.f64s("u_soft", &[soft]);
        t.f64s("u_edge", &[edge]);
        let state =
            Drawn { by: By::Blur, target: Target::Plume, size, mesh: Mesh::Corner, count: 3, instances: 0, colour: true, depth: Depth::Off, blend: Blend::Off, coverage: false };
        sink(Step::Draw(state, &t.table));
    }
    if out.is_some() {
        lay(room, 1.0, [seen.w as usize, seen.h as usize], sink);
    }
}

/// The plume's picture laid over what is bound (today's `GateWorld.lay`), `gain` times as bright: over the view once drawn (1), and again where the
/// gate's lights alone are drawn for the bloom (`BLOOM`; the caller's target, `size` its own), while there is some of it. Depths not tested, laid
/// over (ONE, ONE_MINUS_SRC_ALPHA); nothing is blended after it.
pub fn lay(room: &mut Room, gain: f64, size: [usize; 2], sink: Sink) {
    room.lay.f64s("u_gain", &[gain]);
    let state = Drawn { by: By::Lay, target: Target::View, size, mesh: Mesh::Square, count: 4, instances: 0, colour: true, depth: Depth::Off, blend: Blend::Over, coverage: false };
    sink(Step::Draw(state, &room.lay.table));
}
