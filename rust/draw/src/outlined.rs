//! The thin line round what the use key would act on (desk/src/using.rs): one pass over the view by the depth it was drawn with (`pass/outlined.wgsl`), round what of the picture lies in a box
//! of the thing's own frame, or in a part of a ring there (a key of the DHD's). Nothing of the thing's own drawing knows of it.
use base::bytemuck::{self, Pod, Zeroable};

/// Its block, as the shaders name it.
pub const BLOCK: &str = "outlined";
/// So many px about a thing its line may lie.
const ROUND: f64 = 4.0;
/// The points an outline may have.
pub const MOST: usize = 12;

/// A thing as the eye sees it: the eye's place in the thing's own frame, then the eye's right, up and ahead there; its least corner and its greatest: across, up, along; `slope`: how much
/// higher it lies a metre farther along. `round`: across is how far round its middle (radians, from straight along), along how far out of it. `line`: its
/// outline in that box, across and along, `MOST` points at the most (none: the box is). `flat`: that outline itself, at 0 up,
/// not what of the picture lies in it: a way through. `narrows`: from so far along its last axis it is so much less wide on
/// either side a metre on (0: it is not).
#[derive(Clone, Copy, Debug)]
pub struct Seen<'a> {
    pub eye: [[f64; 3]; 4],
    pub lo: [f64; 3],
    pub hi: [f64; 3],
    pub slope: f64,
    pub round: bool,
    pub flat: bool,
    pub narrows: [f64; 2],
    pub line: &'a [[f64; 2]],
}

/// What its pass is told each frame: the window, px; a pixel's way from the eye a pixel off the middle; how much of the line is there, 0 to 1; what of the window it may lie in, px, from its
/// least corner to its greatest; the eye in the thing's frame; its least corner, then its slope; its greatest, then 1 where it is round;
/// how many points its outline has, 1 where it is flat, and those, two to a row.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    pub window: [f32; 2],
    pub per_px: f32,
    pub much: f32,
    pub about: [f32; 4],
    pub eye: [[f32; 4]; 4],
    pub lo: [f32; 4],
    pub hi: [f32; 4],
    pub points: [f32; 4],
    pub line: [[f32; 4]; MOST / 2],
}
impl Block {
    pub fn of(size: [u32; 2], focal: f64, much: f64, s: &Seen) -> Block {
        let four = |v: [f64; 3], w: f64| [v[0], v[1], v[2], w].map(|v| v as f32);
        let window = size.map(f64::from);
        let mut line = [[0.0; 4]; MOST / 2];
        for (k, p) in s.line.iter().take(MOST).enumerate() {
            line[k / 2][2 * (k % 2)..][..2].copy_from_slice(&p.map(|v| v as f32));
        }
        Block {
            window: window.map(|v| v as f32),
            per_px: (1.0 / focal) as f32,
            much: much as f32,
            about: about(window, focal, s).map(|v| v as f32),
            eye: s.eye.map(|v| four(v, 0.0)),
            lo: four(s.lo, s.slope),
            hi: four(s.hi, f64::from(u8::from(s.round))),
            points: [s.line.len().min(MOST) as f32, f32::from(u8::from(s.flat)), s.narrows[0] as f32, s.narrows[1] as f32],
            line,
        }
    }
    pub fn any(&self) -> bool {
        self.much > 0.0
    }
}
/// What of the window a thing's box is seen in, and a little round it: all of it where some of the box is not ahead of the eye.
fn about([w, h]: [f64; 2], focal: f64, s: &Seen) -> [f64; 4] {
    // (Something round: the box round all of it that is as far out.)
    let (mut lo, mut hi) = (s.lo, s.hi);
    if s.round {
        let far = s.hi[2];
        (lo, hi) = ([-far, s.lo[1], if s.lo[2] < 0.0 { -far } else { 0.0 }], [far, s.hi[1], far]);
    }
    let rises = [s.slope * (hi[2] - lo[2]), 0.0];
    (lo[1], hi[1]) = (lo[1] + rises[0].min(0.0), hi[1] + rises[0].max(0.0));
    let mut on = [f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY];
    for k in 0..8 {
        let p = [0, 1, 2].map(|i| if k >> i & 1 == 0 { lo[i] } else { hi[i] } - s.eye[0][i]);
        let [x, y, z] = [1, 2, 3].map(|i| s.eye[i][0] * p[0] + s.eye[i][1] * p[1] + s.eye[i][2] * p[2]);
        if z < 0.02 {
            return [0.0, 0.0, w, h];
        }
        // (The picture's rows go up the view: `pass/onland.wgsl`.)
        let at = [0.5 * w + focal * x / z, 0.5 * h + focal * y / z];
        on = [on[0].min(at[0]), on[1].min(at[1]), on[2].max(at[0]), on[3].max(at[1])];
    }
    [(on[0] - ROUND).max(0.0), (on[1] - ROUND).max(0.0), (on[2] + ROUND).min(w), (on[3] + ROUND).min(h)]
}

#[derive(Default)]
pub struct Line {
    shown: bool,
}
impl Line {
    pub(crate) fn drawn(&self) -> bool {
        self.shown
    }
}
impl crate::scene::Scene {
    /// Its block made, on this card and in this view: once, before the first frame that may show any.
    pub fn outlined_put(&mut self, device: &wgpu::Device) -> Result<(), String> {
        let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        let d = wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<Block>() as u64, usage, mapped_at_creation: false };
        self.data.buffers.insert(BLOCK.into(), device.create_buffer(&d));
        self.regroup(device)
    }
    pub fn outlined_has(&self) -> bool {
        self.data.buffers.contains_key(BLOCK)
    }
    /// This frame's (nothing in it: nothing of it is drawn).
    pub fn outlined_told(&mut self, queue: &wgpu::Queue, block: &Block) {
        self.outlined.shown = block.any() && self.outlined_has();
        if let Some(b) = self.data.buffers.get(BLOCK).filter(|_| self.outlined.shown) {
            queue.write_buffer(b, 0, bytemuck::bytes_of(block));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The window's part a line may lie in holds the thing, and little more; all of the window with the eye in it.
    #[test]
    fn a_line_is_looked_for_about_the_thing_alone() {
        let straight = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let s = Seen { eye: straight, lo: [-0.1, -0.2, 2.0], hi: [0.1, 0.0, 3.0], slope: 0.0, round: false, flat: false, narrows: [0.0; 2], line: &[] };
        let near = |a: [f64; 4], b: [f64; 4]| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9);
        assert!(near(about([1600.0, 900.0], 800.0, &s), [756.0, 366.0, 844.0, 454.0]));
        assert!(near(about([1600.0, 900.0], 800.0, &Seen { lo: [-0.1, -0.2, -1.0], ..s }), [0.0, 0.0, 1600.0, 900.0]));
        assert_eq!(size_of::<Block>() % 16, 0);
        assert!(!Block::default().any() && Block::of([1600, 900], 800.0, 0.5, &s).any());
    }
}
