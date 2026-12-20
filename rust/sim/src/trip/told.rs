//! What today's game tells the graphics card as it draws a trip through the wormhole (today's `web/src/lib/wormhole/glWormhole.ts`
//! `WormholeRenderer`: `draw`, `white`, `setPicture`, `sized`, `tube`). A frame of it, in order (`draw`): the wall's picture made anew where the
//! window's size changed (`Step::Wall`); the tube's rings handed over (`Step::Rings`); the wall's picture emptied, then drawn into, what is far
//! first: the tube's three walls one in the other, the stars that close in (soft, for what spills round them), the light at the end between the
//! bands, the light's own dashes, the specks; then over the view: the wall's light exposed, its smaller copies made first (`Step::Copies`), the stars
//! outside, the stars that close in again (crisp), one's last view and the white. Once out of it, only the view emptied to less and less white.
//! Every uniform by today's name, each draw call with the card's state then, as plain data (the kawoosh's way: `vortex::told`). Sums in 64 bits as
//! today's, made 32 where today's hands a number to the card. Held to today's to the bit: `tests/trip_told.rs`.
//! Nothing is tested or left out by the card in any of it (depth and cull off, no scissor); the stars, the dashes and the corners have no mesh: their
//! shaders make them of their numbers alone. Not told here: the pictures' units (`u_rings` 0, `u_clouds` 1, `u_wall` 2, `u_was` 3), told once as a
//! program is made; that today's draws nothing till its programs are compiled.
mod made;

use super::rings::RINGS;
use super::slit::{STARS_LIT, STREAM};
use super::tunnel::{least, most};
use super::{View, WormholeParams};
use crate::horizon::told::Program;
pub use crate::horizon::told::Table;
pub use made::{ROUND, SOFT, SPECKS, STARS, STREAKS, Shell, WALLS, tube};
use base::sums::{atan, cos, round, sin, tan};
use std::f64::consts::PI;

/// Which program draws: the tube's wall; the dashes and the specks; the stars that close in; the stars outside; the light at the end; the wall's
/// light exposed; one's last view and the white.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Tube,
    Streak,
    Slit,
    Star,
    Light,
    Shown,
    Picture,
}
/// What is drawn into: the wall's picture (`Step::Wall`), which `Star` and `Shown` read as `u_wall` (bound to nothing while it is drawn into); the
/// view itself, the window's size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Wall,
    View,
}
/// What is drawn: the tube's mesh (`tube`), its triangles numbered in 16 bits; one triangle's three corners with nothing to them, that covers the
/// picture; a strip of four corners with nothing to them, once an instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mesh {
    Tube,
    Corner,
    Square,
}
/// How a drawing is laid over what is there: in its place (BLEND off); over it, its colours already times how much of it there is (ONE,
/// ONE_MINUS_SRC_ALPHA); added to it (ONE, ONE).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Blend {
    Off,
    Over,
    Added,
}
/// A draw call of the trip's, with the card's state: into what, how big (px); so many corners, so many times (0: once, not by instances); how it is
/// laid over what is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub by: By,
    pub target: Target,
    pub size: [usize; 2],
    pub mesh: Mesh,
    pub count: usize,
    pub instances: usize,
    pub blend: Blend,
}
/// A step of the frame, in today's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step<'a> {
    /// The wall's picture made anew, so big: halves (RGBA16F) where the card draws into them, else bytes (RGBA8); with so many smaller copies of it
    /// (`levels` in all), read smoothly through them (LINEAR_MIPMAP_LINEAR), held at its edges.
    Wall { size: [usize; 2], halves: bool, levels: usize },
    /// The tube's rings (`View::rings`): a picture of `RINGS.many` by `rings::ROWS`, four numbers of 32 bits each (RGBA32F), read as they are (NEAREST).
    Rings(&'a [f32]),
    /// A target emptied to a colour, all of it.
    Emptied { target: Target, size: [usize; 2], colour: [f32; 4] },
    /// A draw call, and what its program has been told by then.
    Draw(Drawn, &'a Table),
    /// The wall's picture's smaller copies made of what was drawn into it.
    Copies,
}
/// Who is given each step.
pub type Sink<'a> = &'a mut dyn FnMut(Step);

/// The room its drawings are told in, kept from one frame to the next: its programs' uniforms, the wall's picture's size, whether the card draws
/// into halves, whether one's last view was handed over.
#[derive(Clone, Debug)]
pub struct Room {
    tube: Program,
    streak: Program,
    slit: Program,
    star: Program,
    light: Program,
    shown: Program,
    picture: Program,
    wall: [usize; 2],
    halves: bool,
    was: bool,
}
impl Room {
    /// `halves`: whether the card draws into pictures of halves (today's asks for EXT_color_buffer_float or EXT_color_buffer_half_float, and tries).
    pub fn new(halves: bool) -> Room {
        let p = Program::default;
        Room { tube: p(), streak: p(), slit: p(), star: p(), light: p(), shown: p(), picture: p(), wall: [0, 0], halves, was: false }
    }
    /// One's last view handed over, to be broken up into streaks, or taken back (none: a plain blue). Today's `setPicture`: the caller makes its
    /// picture (RGBA8 with its smaller copies, LINEAR_MIPMAP_LINEAR, mirrored across, held at its top and bottom), read as `u_was`.
    pub fn pictured(&mut self, has: bool) {
        self.was = has;
    }
}

/// All white, whatever is ready of it (today's `white`): what the page shows till one's last view is there.
pub fn white(size: [usize; 2], sink: Sink) {
    sink(Step::Emptied { target: Target::View, size, colour: [1.0; 4] });
}

/// What every draw of a frame goes by.
struct Frame<'a> {
    view: &'a View<'a>,
    p: &'a WormholeParams,
    /// The view's half width and half height at a distance of 1.
    wide: [f64; 2],
    /// The window, and the wall's picture, px.
    window: [f64; 2],
    wall: [usize; 2],
    /// Bytes hold so much less of the light.
    gain: f64,
}

/// The stars that close in (today's `closing`): `half`, half the picture, px.
fn closing(t: &mut Program, f: &Frame, target: Target, half: [f64; 2], much: f64, sink: Sink) {
    let (view, p) = (f.view, f.p);
    t.tell("u_eye", view.eye.iter().copied());
    t.f64s("u_wide", &f.wide);
    t.f64s("u_since", &[view.slit]);
    t.tell("u_own", [view.which as f32].into_iter());
    t.f64s("u_px", &half);
    t.f64s("u_thick", &[most(1.0, (half[1] / 540.0) * 1.9 * p.slit_thick)]);
    t.f64s("u_much", &[much * p.slit_bright]);
    t.f64s("u_tilt", &[cos(view.lean), -sin(view.lean)]);
    t.f64s("u_stream", &[view.stream]);
    let instances = STARS_LIT + if view.stream > 0.0 { STREAM.many } else { 0 };
    let size = [(half[0] * 2.0) as usize, (half[1] * 2.0) as usize];
    sink(Step::Draw(Drawn { by: By::Slit, target, size, mesh: Mesh::Square, count: 4, instances, blend: Blend::Added }, &t.table));
}
/// The light's own dashes as one steps in; the specks rushing past (today's `dashes`).
fn dashes(t: &mut Program, f: &Frame, much: f64, [fast, reach, long]: [&[f64]; 3], many: usize, sink: Sink) {
    t.tell("u_eye", f.view.eye.iter().copied());
    t.f64s("u_wide", &f.wide);
    t.f64s("u_px", &[f.wall[0] as f64 / 2.0, f.wall[1] as f64 / 2.0]);
    t.f64s("u_time", &[f.view.time]);
    t.f64s("u_much", &[much]);
    t.f64s("u_fast", fast);
    t.f64s("u_reach", reach);
    t.f64s("u_long", long);
    sink(Step::Draw(Drawn { by: By::Streak, target: Target::Wall, size: f.wall, mesh: Mesh::Square, count: 4, instances: many, blend: Blend::Added }, &t.table));
}

/// The tube's three walls into the wall's picture, the widest first.
fn walls(t: &mut Program, f: &Frame, sink: Sink) {
    let (view, p) = (f.view, f.p);
    t.tell("u_eye", view.eye.iter().copied());
    t.f64s("u_wide", &f.wide);
    t.f64s("u_gone", &[view.gone % 4096.0]);
    t.f64s("u_left", &[view.left]);
    t.f64s("u_drawn", &[view.drawn]);
    t.f64s("u_light", &[view.light]);
    t.f64s("u_seen", &[view.seen]);
    t.f64s("u_glow", &[p.glow]);
    t.f64s("u_thick", &[p.thick]);
    t.f64s("u_ribs", &[p.ribs]);
    t.tell("u_bands", view.bands.iter().copied());
    t.f64s("u_edge", &[view.edge]);
    t.f64s("u_rim", &[view.rim * p.bright]);
    t.f64s("u_open", &[view.open]);
    t.f64s("u_flat", &view.flat);
    t.f64s("u_top", &view.top);
    t.f64s("u_band", &[p.bands_wide, p.bands_glow, p.bands_pale]);
    t.tell("u_across", view.level[..3].iter().copied());
    t.tell("u_upright", view.level[3..].iter().copied());
    for wall in WALLS {
        t.f64s("u_shell", &[wall.wide]);
        t.f64s("u_much", &[wall.much]);
        t.f64s("u_shift", &wall.at);
        t.f64s("u_slow", &[wall.slow]);
        let count = 6 * (RINGS.many - 1) * ROUND;
        sink(Step::Draw(Drawn { by: By::Tube, target: Target::Wall, size: f.wall, mesh: Mesh::Tube, count, instances: 0, blend: Blend::Over }, &t.table));
    }
}

/// The wall's light, what is far first: into its picture, emptied.
fn walled(room: &mut Room, f: &Frame, sink: Sink) {
    let (view, p) = (f.view, f.p);
    sink(Step::Emptied { target: Target::Wall, size: f.wall, colour: [0.0; 4] });
    if !(view.white < 1.0) {
        return;
    }
    if view.edge > RINGS.from {
        walls(&mut room.tube, f, sink);
    }
    let tall = f.wide[1];
    // (The stars that close in, twice: into the wall's light, soft, for what spills round them, then crisp over the whole.)
    if view.slit >= 0.0 {
        closing(&mut room.slit, f, Target::Wall, [f.wall[0] as f64 / 2.0, f.wall[1] as f64 / 2.0], 0.4 / f.gain, sink);
    }
    let [right, up, ahead] = view.end;
    if view.light * view.open > 0.001 && ahead > 0.05 {
        let t = &mut room.light;
        t.f64s("u_at", &[right / ahead / tall, up / ahead / tall]);
        t.f64s("u_size", &[0.6 / (most(1.0, view.left) * tall)]);
        t.f64s("u_shape", &[f.window[0] / f.window[1]]);
        t.f64s("u_much", &[(view.light * view.open) / f.gain]);
        sink(Step::Draw(Drawn { by: By::Light, target: Target::Wall, size: f.wall, mesh: Mesh::Corner, count: 3, instances: 0, blend: Blend::Added }, &t.table));
    }
    if view.streaks > 0.01 {
        dashes(&mut room.streak, f, view.streaks, [&[6.0, 9.0], &[13.0], &[0.1, 0.28]], STREAKS, sink);
    }
    if view.specks > 0.01 {
        let fast = [-1.1 * p.speed, -0.7 * p.speed];
        dashes(&mut room.streak, f, view.specks, [&fast, &[28.0], &[-most(p.exposure, 1.0 / 60.0), 0.0]], SPECKS, sink);
    }
}

/// Over the view: the wall's light exposed, the stars outside, the stars that close in, crisp.
fn shown(room: &mut Room, f: &Frame, dpr: f64, sink: Sink) {
    let (view, p) = (f.view, f.p);
    let size = [f.window[0] as usize, f.window[1] as usize];
    sink(Step::Copies);
    let t = &mut room.shown;
    t.f64s("u_gain", &[f.gain]);
    // (Between the bands the light's own glow does most of it.)
    t.f64s("u_flood", &[view.flood * (1.0 - 0.7 * view.open)]);
    t.f64s("u_open", &[view.open]);
    sink(Step::Draw(Drawn { by: By::Shown, target: Target::View, size, mesh: Mesh::Corner, count: 3, instances: 0, blend: Blend::Off }, &t.table));
    let t = &mut room.star;
    t.tell("u_eye", view.eye.iter().copied());
    t.f64s("u_wide", &f.wide);
    t.f64s("u_px", &[f.window[0] / 2.0, f.window[1] / 2.0]);
    t.tell("u_travelled", view.travelled.iter().copied());
    t.tell("u_goes", view.goes.iter().copied());
    t.f64s("u_trail", &[most(0.35, p.speed * 0.9 * most(p.exposure, 1.0 / 60.0) * (1.0 + view.open))]);
    t.f64s("u_much", &[p.stars * view.night]);
    t.f64s("u_dpr", &[dpr]);
    sink(Step::Draw(Drawn { by: By::Star, target: Target::View, size, mesh: Mesh::Square, count: 4, instances: STARS, blend: Blend::Added }, &t.table));
    if view.slit >= 0.0 {
        closing(&mut room.slit, f, Target::View, [f.window[0] / 2.0, f.window[1] / 2.0], 1.0, sink);
    }
}

/// A frame of the trip at `width` by `height` real pixels, `dpr` of them a page's (today's `draw`), each step given to `sink`.
pub fn draw(room: &mut Room, view: &View, p: &WormholeParams, [width, height]: [usize; 2], dpr: f64, sink: Sink) {
    // (All white at its end, less and less of it: the page under it comes out of that.)
    if view.there < 1.0 {
        sink(Step::Emptied { target: Target::View, size: [width, height], colour: [view.there as f32; 4] });
        return;
    }
    let window = [width as f64, height as f64];
    let scale = least(SOFT[0], SOFT[1] / most(window[0], window[1]));
    let wall = [most(2.0, round(window[0] * scale)) as usize, most(2.0, round(window[1] * scale)) as usize];
    if room.wall != wall {
        room.wall = wall;
        let levels = wall[0].max(wall[1]).ilog2() as usize + 1;
        sink(Step::Wall { size: wall, halves: room.halves, levels });
    }
    let tall = tan((p.wide * PI) / 360.0);
    let f = Frame { view, p, wide: [tall * (window[0] / window[1]), tall], window, wall, gain: if room.halves { 1.0 } else { 4.0 } };
    sink(Step::Rings(view.rings));
    walled(room, &f, sink);
    if view.white < 1.0 {
        shown(room, &f, dpr, sink);
    }
    if view.picture > 0.0 || view.white > 0.0 {
        let t = &mut room.picture;
        t.f64s("u_has", &[if room.was { 1.0 } else { 0.0 }]);
        t.f64s("u_picture", &[view.picture]);
        t.f64s("u_smear", &[view.smear]);
        t.f64s("u_closer", &[view.closer]);
        t.f64s("u_slid", &[view.turned / (2.0 * atan(f.wide[0]))]);
        t.f64s("u_white", &[view.white]);
        t.f64s("u_time", &[view.time]);
        let state = Drawn { by: By::Picture, target: Target::View, size: [width, height], mesh: Mesh::Corner, count: 3, instances: 0, blend: Blend::Over };
        sink(Step::Draw(state, &t.table));
    }
}
