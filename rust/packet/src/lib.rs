pub mod eye;
pub mod map;
pub mod screens;

/// The eye: how it is turned (radians, `pitch` down), where it is from where its land was taken (its right, up and back there, m), the tangent of half its
/// width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub yaw: f32,
    pub pitch: f32,
    /// Rolled to its right, radians: its right wing down.
    pub roll: f32,
    pub at: [f32; 3],
    pub wide: f32,
}

/// Where an eye stood for a frame: its place, m, and its right, its up and its back, in a frame that stays from one frame to the next (its world's own);
/// the tangents of half its window's width and height. What carries the frame before to where things are now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stood {
    pub at: [f64; 3],
    pub axes: [[f64; 3]; 3],
    pub wide: [f32; 2],
}

/// All the renderer is told of a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packet {
    pub eye: Eye,
}
