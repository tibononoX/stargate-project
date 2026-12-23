//! What today's Play in 3D tells the graphics card as it draws whoever walks (today's `tuner/camera/glTrial.ts` `TrialRenderer.person`, `use`;
//! `lib/character/glPerson.ts` `drawModel`, `runsOf`, `bodyOn`; `tuner/camera/farOrigin.ts` `seenFrom`, `fromIt`). His model's buffers are
//! `forms::person::model::BUFFER` and its corners and triangles as they are; each use binds them and draws his parts in as few calls as it takes
//! (one, for the game's figures), triangles, by his program (`By::Person`: today's `person()` with `fs(KIND.person)`) or its depth alone
//! (`By::Depth`: `person(true)` with `FS_DEPTH`).
//! Today's uses, in a frame's order, each `person` here (the card's state is its caller's then, none is set here):
//! - his shadow (`Use::Shadow`): by `By::Depth` into the picture of his own shadows, seen from the sun over him (`seenBy([who.x, who.y + 1,
//!   who.z], OWN_REACH = 1.7, OWN_SHADOWS, OWN_DEEP = 60)`), depth tested and written, pushed back (polygon offset): while the sun shines
//!   (the most of its light's three over 0.004);
//! - in the view (`Use::Seen`): by `By::Person`, the first thing of each of the view's slices of depth that begins nearer than 12 m (`all`), unless
//!   the eye is his own (`eyes`);
//! - before the kawoosh and before the gate's lights (`Use::Hidden`, twice): by `By::Depth` into their pictures' depth, unless the eye is his own
//!   or less than half of him is there.
//!
//! Told: `u_see` (the view's matrix, its last column moved by the drawing's origin in 64 bits), `u_from` (his space's place from the chart's:
//! today's `aside`, `from`), `u_eyeAt` (the eye from the origin) and `u_there` (how much of him is there) for `By::Person` alone, `u_bones`
//! (his skin). Not told here: what every program of the scene is told of its light, its air, its shadows and its lamps (today's `lights`, set
//! for `main.person` with the others'). Held to today's to the bit: `tests/person_moves.rs`.
pub use crate::horizon::told::Table;
use crate::horizon::told::Program;
use forms::person::model::Model;

/// The program he is drawn by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Person,
    Depth,
}
/// Which of today's uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Use {
    Shadow,
    Seen,
    Hidden,
}
impl Use {
    pub fn by(self) -> By {
        if self == Use::Seen { By::Person } else { By::Depth }
    }
}
/// A draw call: so many of his triangles' corners from which, each a number of 16 bits or (`wide`) of 32, as triangles, his model's buffers bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drawn {
    pub by: By,
    pub from: usize,
    pub count: usize,
    pub wide: bool,
}
impl Drawn {
    /// Where its first corner's number is in the triangles' buffer, bytes.
    pub fn offset(&self) -> usize {
        self.from * if self.wide { 4 } else { 2 }
    }
}
/// A step of the frame, in today's order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step<'a> {
    /// A draw call, and what its program has been told by then.
    Draw(Drawn, &'a Table),
}
/// Who is given each step.
pub type Sink<'a> = &'a mut dyn FnMut(Step);

/// His two programs' uniforms, kept from one drawing to the next.
#[derive(Clone, Debug, Default)]
pub struct Room {
    person: Program,
    depth: Program,
}
/// Him as he is drawn: the view's matrix (by columns); his space's place from the chart's (`aside`, `from`); the eye; the drawing's origin, far from
/// the chart's own; how much of him is there (none said: all); his skin (given from the origin: `skin_from`).
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    pub see: [f64; 16],
    pub aside: f64,
    pub from: f64,
    pub eye: [f64; 3],
    pub origin: Option<[f64; 3]>,
    pub there: Option<f64>,
    pub skin: &'a [f32],
}
/// Whether a use draws him at all (today's `all`, `shadows`, `hide`): `eyes`, the eye is his own; `beyond`, where the view's slice begins, m;
/// `shines`, the sun does.
pub fn shown(of: Use, eyes: bool, there: Option<f64>, beyond: f64, shines: bool) -> bool {
    match of {
        Use::Shadow => shines,
        Use::Seen => !eyes && beyond < 12.0,
        Use::Hidden => !eyes && there.unwrap_or(1.0) > 0.5,
    }
}
/// A view's matrix that sees what is given from the origin where it truly is (today's `seenFrom`).
pub fn seen_from(see: &[f64; 16], o: Option<[f64; 3]>) -> [f64; 16] {
    let Some(o) = o else { return *see };
    let mut out = *see;
    for i in 0..4 {
        out[12 + i] = see[i] * o[0] + see[4 + i] * o[1] + see[8 + i] * o[2] + see[12 + i];
    }
    out
}
/// A place less the origin (today's `fromIt`).
pub fn from_it(at: [f64; 3], o: Option<[f64; 3]>) -> [f64; 3] {
    o.map_or(at, |o| [at[0] - o[0], at[1] - o[1], at[2] - o[2]])
}

/// One use of him (today's `person`): his program told, his model drawn.
pub fn person(room: &mut Room, by: By, model: &Model, v: &Seen, sink: Sink) {
    let program = if by == By::Person { &mut room.person } else { &mut room.depth };
    program.f64s("u_see", &seen_from(&v.see, v.origin));
    program.f64s("u_from", &[v.aside, v.from]);
    if by == By::Person {
        program.f64s("u_eyeAt", &from_it(v.eye, v.origin));
    }
    program.tell("u_bones", v.skin.iter().copied());
    if by == By::Person {
        program.f64s("u_there", &[v.there.unwrap_or(1.0)]);
    }
    for [from, count] in model.runs() {
        sink(Step::Draw(Drawn { by, from, count, wide: model.triangles.bytes() == 4 }, &program.table));
    }
}
