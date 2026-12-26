//! Our own gate's faces and engraved lines (today's `gate3d/mesh.ts`), from its measures (`layout`): a ninth of the frame and the inner rim with its
//! chevron, drawn nine times round; the symbol ring, which turns; a blade of the iris. Only what shows from in front. In radii. Held to today's to
//! the bit: `tests/gate.rs`.
pub mod back;
pub mod blade;
pub mod build;
pub mod carving;
pub mod chevron;
pub mod drawn;
pub mod frame;
pub mod joined;
pub mod layout;
pub mod lit;
pub mod maze;
pub mod rim;
pub mod ring;
pub mod signs;
pub mod told;
pub mod triangulate;

pub use back::{back_mesh, side_mesh};
pub use blade::{blade_edges, blade_mesh};
pub use build::Build;
pub use frame::{cut_angle, past_edge};
pub use joined::{JOINED, joined};
pub use ring::{SIGN, raise, ring_mesh};

pub type V2 = [f64; 2];
pub type V3 = [f64; 3];

/// What a face is: plain stone, one of the ring's panels or the frame's (patches of patina by its number), a round wall, the shade round a sign, the
/// lamps, the iris's blades, their edges and the shadows they cast on one another.
pub mod part {
    pub const STONE: f64 = 0.0;
    pub const PANEL: f64 = 1.0;
    pub const FRAME: f64 = 2.0;
    pub const WALL: f64 = 3.0;
    pub const UNDER: f64 = 4.0;
    pub const LAMP: f64 = 5.0;
    pub const SLAT: f64 = 6.0;
    pub const BLADE: f64 = 7.0;
    pub const EDGE: f64 = 8.0;
    pub const CAST: f64 = 9.0;
}
/// What moves of a chevron (the top one's, as it locks): its V, its wedge. A corner's part has it in its tens, a line's fineness in its twos.
pub mod moves {
    pub const NONE: f64 = 0.0;
    pub const ARMS: f64 = 1.0;
    pub const WEDGE: f64 = 2.0;
}
/// What a corner is made of, by its number (today's `gate3d/texture.ts` `STONE`, the order of its colours).
pub mod stone {
    pub const FRAME: f64 = 0.0;
    pub const EDGE: f64 = 1.0;
    pub const RING: f64 = 2.0;
    pub const SIGN: f64 = 3.0;
    pub const SIGN_SIDE: f64 = 4.0;
    pub const RIDGE: f64 = 5.0;
    pub const RIM: f64 = 6.0;
    pub const STEEL: f64 = 7.0;
    pub const SLATE: f64 = 8.0;
    pub const PLATE: f64 = 9.0;
    pub const FLOOR: f64 = 10.0;
    pub const COLLAR_PLATE: f64 = 11.0;
    pub const COLLAR_FLOOR: f64 = 12.0;
    pub const WALL: f64 = 13.0;
    pub const DARK: f64 = 14.0;
    pub const PANEL: f64 = 15.0;
    pub const GROOVE: f64 = 16.0;
    pub const SLAB: f64 = 17.0;
    pub const DEEP: f64 = 18.0;
    pub const BLADE: f64 = 19.0;
    pub const GLASS: f64 = 20.0;
    pub const SLAT: f64 = 21.0;
    /// How many there are: on the gate's back, as many more.
    pub const COUNT: f64 = 22.0;
}
/// Numbers a corner: its place, its way out, what it is made of, its part, its number.
pub const CORNER: usize = 9;
/// Numbers an engraved line: from, to (x, y), how high, half its width, how light it is against the stone, how fine, how high its far end.
pub const LINE: usize = 9;
/// Added to how light a line is: a groove's far side, drawn just past it, on the side the light falls on.
pub const LIT: f64 = 10.0;

/// A mesh: its corners, `CORNER` numbers each; its triangles, three corners' each; its engraved lines, `LINE` numbers each.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub corners: Vec<f32>,
    pub triangles: Vec<u16>,
    pub lines: Vec<f32>,
    pub count: usize,
}

/// A chevron's ninth of the frame and of the inner rim.
pub fn sector_mesh() -> Mesh {
    let mut b = Build::default();
    for side in [-1.0, 1.0] {
        frame::frame(&mut b, side);
        frame::scales(&mut b, side);
        chevron::shoulder(&mut b, side);
        maze::maze(&mut b, side);
        chevron::arm(&mut b, side, true);
        chevron::wedge(&mut b, side, true, &layout::maze_at);
    }
    chevron::foot(&mut b);
    rim::rim(&mut b, &layout::rim_at, false);
    rim::inside(&mut b);
    b.done()
}

pub(crate) fn mix(a: f64, b: f64, k: f64) -> f64 {
    a + (b - a) * k
}
/// JavaScript's `Math.sign`: 0 for 0, with its own sign.
pub(crate) fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
