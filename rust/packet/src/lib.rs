pub mod eye;

/// The eye: how it is turned (radians, `pitch` down), where it is from where its land was taken (its right, up and back there, m), the tangent of half its
/// width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub yaw: f32,
    pub pitch: f32,
    pub at: [f32; 3],
    pub wide: f32,
}

/// All the renderer is told of a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Packet {
    pub eye: Eye,
}
