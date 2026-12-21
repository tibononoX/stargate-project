//! What the screens (menus, hints, the star map: `ui`) ask to be drawn over the frame: triangles in the window's pixels, each cut to its own
//! rectangle and coloured by a picture of their own (the letters' or another), and those pictures as they change.

/// A corner: where it is in the window, px from its top left, and where in its picture, 0 to 1. Its colour is in `colours`, the same place.
pub type Corner = [f32; 4];

/// A run of triangles: its indices, from `first`, `count` of them; the window's rectangle it is cut to, px (left, top, width, height); its picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    pub first: u32,
    pub count: u32,
    pub cut: [u32; 4],
    pub picture: u64,
}

/// A picture, or a part of one, as it changes: its rows from the top, four bytes a pixel, in its colours as shown, each multiplied by how opaque
/// it is; `at`, where the part goes in it (none: the whole, made anew); `smooth`, read between its pixels, or each the nearest.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    pub id: u64,
    pub at: Option<[u32; 2]>,
    pub size: [u32; 2],
    pub rgba: Vec<u8>,
    pub smooth: bool,
}

/// A frame's screens: kept from one frame to the next, emptied and filled again.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shapes {
    pub corners: Vec<Corner>,
    /// Each corner's colour, four bytes (red first), multiplied by how opaque it is.
    pub colours: Vec<u32>,
    pub indices: Vec<u32>,
    pub runs: Vec<Run>,
    pub pictures: Vec<Picture>,
    pub freed: Vec<u64>,
    /// The star map, drawn in the game's view under the screens.
    pub map: Option<crate::map::Map>,
}
impl Shapes {
    pub fn clear(&mut self) {
        self.corners.clear();
        self.colours.clear();
        self.indices.clear();
        self.runs.clear();
        self.pictures.clear();
        self.freed.clear();
        self.map = None;
    }
    /// Nothing to draw nor to change.
    pub fn none(&self) -> bool {
        self.runs.is_empty() && self.pictures.is_empty() && self.freed.is_empty() && self.map.is_none()
    }
}
