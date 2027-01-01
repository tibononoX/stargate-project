//! Edges smoothed over several frames: each frame seen from a hair aside, laid over the ones before, moved to where things are now.
use base::bytemuck::{Pod, Zeroable};
use packet::Stood;

/// How edges are smoothed: not at all; in this frame alone; over several frames.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Edges {
    Off,
    Simple,
    #[default]
    Frames,
}

/// What the pass is told (`smoothing.wgsl`, `Smoothing`): from this frame's eye to the last one's, its turn and how far it went, m, as the last eye had its
/// right, up and back; how (0 not, 1 in this frame alone, 2 over the frames before, 3 with no frame before); the tangents of half the window, now and then (`was`
/// nought where no frame before is known). All but `mode` however edges are smoothed: the clouds near are put together over the frames whatever is chosen.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    turn: [[f32; 4]; 3],
    went: [f32; 3],
    mode: f32,
    wide: [f32; 2],
    was: [f32; 2],
    /// The way up, by the same three: what is seen from under water goes by it (`throughWater`).
    up: [f32; 3],
    /// How long since the last frame, s, by the world's own clock: what sways in the wind has gone so far since (`sway`).
    later: f32,
    /// From this frame's eye to the last one's for what goes with the jumper, and whether it is known (1).
    rides_turn: [[f32; 4]; 3],
    rides_went: [f32; 3],
    ridden: f32,
    /// How much more open the eye is than at the last frame: what was kept of it is told so (`kept_`). 1 where the picture holds the screen's numbers.
    exposed: f32,
    /// The walls' paint: which frame it is, 1 to 9, over and over; under 0 where none was laid at the last one (`pass/walls.wgsl`).
    pub(crate) walls: f32,
    /// How far aside this frame is seen, of its points.
    aside: [f32; 2],
}
/// Where the jumper is as a frame is drawn: its place, m, and its own three ways, in the frame the eye is told in (`Stood`).
pub type Ridden = ([f64; 3], [[f64; 3]; 3]);

/// So many places within a pixel, one a frame, round and round.
const PLACES: u32 = 16;
/// Where each point drawn is brought to several of the window's: so many more, each of those come by as often; to 64.
fn places(points: f32) -> u32 {
    PLACES * (points.ceil() as u32).clamp(1, 4)
}
/// A place of Halton's run by 2 and 3, the `k`th of so many: from -0.5 to 0.5 of a pixel.
fn place(k: u32, of: u32) -> [f32; 2] {
    let run = |mut i: u32, by: u32| {
        let (mut f, mut out) = (1.0, 0.0);
        while i > 0 {
            f /= by as f32;
            out += f * (i % by) as f32;
            i /= by;
        }
        out - 0.5
    };
    [run(k % of + 1, 2), run(k % of + 1, 3)]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// What goes with the jumper carried to where the last eye saw it: from this eye into the jumper, from it as it was into that one.
fn rides(b: &mut Block, (was, rode): (&Stood, &Ridden), (now, ridden): (&Stood, &Ridden)) {
    // (Each eye's ways and place in the jumper's own frame then: a place aboard stays where it is in it.)
    let into = |s: &Stood, r: &Ridden| {
        let off: [f64; 3] = core::array::from_fn(|k| s.at[k] - r.0[k]);
        (s.axes.map(|a| r.1.map(|w| dot(w, a))), r.1.map(|w| dot(w, off)))
    };
    let ((was_axes, was_at), (axes, at)) = (into(was, rode), into(now, ridden));
    let gone: [f64; 3] = core::array::from_fn(|k| at[k] - was_at[k]);
    for c in 0..3 {
        for r in 0..3 {
            b.rides_turn[c][r] = dot(was_axes[r], axes[c]) as f32;
        }
        b.rides_went[c] = dot(was_axes[c], gone) as f32;
    }
    b.ridden = 1.0;
}

#[derive(Default)]
pub struct Smooth {
    pub edges: Edges,
    frame: u32,
    /// How many were drawn from a place that is known, however edges are smoothed (`ray_of_four`).
    sent: u32,
    /// How many of the window's points one drawn is brought to, told before each frame (`pictures::Size::points`); under 1, one.
    pub(crate) points: f32,
    /// Where the last frame was drawn from, on a window so large, smoothed so.
    last: Option<(Stood, [u32; 2], Edges)>,
    /// The wind's clock now, s (`u_wind`'s last), and at the last frame.
    pub(crate) clock: f32,
    was: f32,
    /// How open the eye is this frame, told before it, by how much light one of its units is, cd/m²: 0 where the picture holds the screen's numbers. And as open
    /// as what is kept was drawn for.
    pub(crate) open: f32,
    kept: f32,
    /// Where the jumper is this frame, told before it; and where it was at the last one drawn, with the eye's place then, both in the frame of the world
    /// flown over then.
    pub ridden: Option<Ridden>,
    rode: Option<(Stood, Ridden)>,
}
impl Smooth {
    /// The next way of smoothing, as a key goes through them; its name.
    pub fn turned(&mut self) -> &'static str {
        let (next, name) = match self.edges {
            Edges::Frames => (Edges::Simple, "in each frame alone"),
            Edges::Simple => (Edges::Off, "not at all"),
            Edges::Off => (Edges::Frames, "over several frames"),
        };
        self.edges = next;
        name
    }
    /// By how much the next frame will be seen aside (`step`'s first answer, if it is told where one stands): for what is drawn by a view of its own
    /// (the jumper), to be smoothed with the land. `points`: as it will be told.
    pub fn ahead(&self, size: [u32; 2], points: f32) -> [f32; 2] {
        if self.edges != Edges::Frames {
            return [0.0; 2];
        }
        let p = place(self.frame.wrapping_add(1), places(points));
        [2.0 * p[0] / size[0].max(1) as f32, 2.0 * p[1] / size[1].max(1) as f32]
    }
    /// By how much the noise by which one level of detail gives way to the next is moved this frame, 0 to 1, by the golden section each (`u_light.y`, made/flora.wgsl `shownNow`): never twice
    /// near the same in the frames that count, so that their mean is the two levels mixed. 0 where there is no past to lay it over.
    pub fn grain(&self) -> f32 {
        if self.edges != Edges::Frames {
            return 0.0;
        }
        (self.frame.wrapping_mul(0x9E37_79B9) >> 8) as f32 / (1u32 << 24) as f32
    }
    /// Its next frame seen as far aside as another's next, smoothed as that one is: what it draws is laid into that one's (another world's land).
    pub fn as_with(&mut self, other: &Smooth) {
        (self.frame, self.sent, self.edges) = (other.frame, other.sent, other.edges);
    }
    /// What another kept taken as its own (`Scene::take_over`): for an eye as open as that one's, and what goes with the jumper where that one saw it.
    pub fn kept_of(&mut self, other: &Smooth) {
        (self.kept, self.rode) = (other.kept, other.rode);
    }
    /// Its past thrown away: a jump (a gate's trip, another camera, another world).
    pub fn anew(&mut self) {
        self.last = None;
    }
    /// The same, its places within a pixel begun from the first: a still thing is the same picture so many frames later, whenever it is taken.
    pub fn begins(&mut self) {
        (self.last, self.frame, self.sent) = (None, 0, 0);
    }
    /// Of what sends one of a point's four rays a frame (the clouds near): which this frame's is, never two beside each other in a row, and how often that one was sent before. However
    /// edges are smoothed: the first alone where they are not over the frames, a cloud's edge was stairs of squares four pixels wide.
    pub(crate) fn ray_of_four(&self) -> [f32; 2] {
        [[0.0, 3.0, 1.0, 2.0][self.sent as usize % 4], (self.sent % 4096 / 4) as f32]
    }
    /// Which frame it is of so many, round and round.
    pub(crate) fn turn(&self, of: u32) -> u32 {
        self.frame % of
    }
    /// A frame more: by how much of the window's half width and height it is seen aside, and what its pass is told.
    pub fn step(&mut self, now: Option<Stood>, size: [u32; 2]) -> ([f32; 2], Block) {
        let mut b = Block { exposed: 1.0, ..Block::zeroed() };
        // (A clock moved by hand, or run faster than a player sees: nothing said of it.)
        b.later = Some(self.clock - self.was).filter(|t| (0.0..0.25).contains(t)).unwrap_or(0.0);
        self.was = self.clock;
        let kept = core::mem::replace(&mut self.kept, self.open);
        if kept > 0.0 && self.open > 0.0 {
            b.exposed = kept / self.open;
        }
        (b.turn[0][0], b.turn[1][1], b.turn[2][2]) = (1.0, 1.0, 1.0);
        if let Some(s) = &now {
            let high = dot(s.at, s.at).sqrt().max(1e-9);
            (b.wide, b.up) = (s.wide, s.axes.map(|a| (dot(a, s.at) / high) as f32));
        }
        let (ridden, rode) = (self.ridden, core::mem::replace(&mut self.rode, now.zip(self.ridden)));
        b.mode = if self.edges == Edges::Simple { 1.0 } else { 0.0 };
        let Some(now) = now else {
            self.last = None;
            return ([0.0; 2], b);
        };
        let frames = self.edges == Edges::Frames;
        if frames {
            b.mode = 3.0;
        }
        if let Some((was, _, _)) = self.last.filter(|l| l.1 == size && l.2 == self.edges) {
            let gone: [f64; 3] = core::array::from_fn(|k| now.at[k] - was.at[k]);
            for c in 0..3 {
                for r in 0..3 {
                    b.turn[c][r] = dot(was.axes[r], now.axes[c]) as f32;
                }
                b.went[c] = dot(was.axes[c], gone) as f32;
            }
            b.was = was.wide;
            if frames {
                b.mode = 2.0;
                if let (Some(r), Some((eye, w))) = (ridden, rode) {
                    rides(&mut b, (&eye, &w), (&now, &r));
                }
            }
        }
        self.last = Some((now, size, self.edges));
        self.sent = self.sent.wrapping_add(1);
        if !frames {
            return ([0.0; 2], b);
        }
        self.frame = self.frame.wrapping_add(1);
        let p = place(self.frame, places(self.points));
        b.aside = p;
        ([2.0 * p[0] / size[0].max(1) as f32, 2.0 * p[1] / size[1].max(1) as f32], b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STILL: Stood = Stood { at: [0.0, 10.0, 0.0], axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], wide: [1.0, 0.5] };

    #[test]
    fn begun_again_it_goes_through_the_same_places() {
        let mut s = Smooth::default();
        let some = |s: &mut Smooth, n: u32| (0..n).map(|_| (s.step(Some(STILL), [800, 400]).0, s.grain())).collect::<Vec<_>>();
        let first = some(&mut s, 5);
        some(&mut s, 7);
        s.begins();
        assert_eq!(some(&mut s, 5), first);
    }

    /// What is kept is light in the units of the eye that saw it: as that eye opens, or as another world's takes over, it is told by how much.
    #[test]
    fn what_is_kept_is_told_how_much_more_open_the_eye_is() {
        let mut s = Smooth::default();
        let mut at = |open: f32| {
            s.open = open;
            s.step(Some(STILL), [200, 100]).1.exposed
        };
        assert_eq!([0.0, 0.0, 8000.0, 8000.0, 4000.0, 0.0, 4000.0].map(&mut at), [1.0, 1.0, 1.0, 1.0, 2.0, 1.0, 1.0]);
        let mut next = Smooth { open: 100.0, ..Smooth::default() };
        let _ = next.step(Some(STILL), [200, 100]);
        s.open = 400.0;
        let _ = s.step(Some(STILL), [200, 100]);
        next.kept_of(&s);
        assert_eq!(next.step(Some(STILL), [200, 100]).1.exposed, 4.0, "the next world's eye, four times as open as the last one's");
    }
    #[test]
    fn the_places_within_a_pixel_fill_it_evenly() {
        let all: Vec<[f32; 2]> = (0..PLACES).map(|k| place(k, PLACES)).collect();
        for axis in 0..2 {
            let mean = all.iter().map(|p| p[axis]).sum::<f32>() / PLACES as f32;
            assert!(mean.abs() < 0.06 && all.iter().all(|p| p[axis].abs() <= 0.5), "{mean}");
        }
        // (No two in the same sixteenth across.)
        let mut across: Vec<u32> = all.iter().map(|p| ((p[0] + 0.5) * PLACES as f32) as u32).collect();
        across.sort_unstable();
        across.dedup();
        assert_eq!(across.len(), PLACES as usize);
    }

    /// Two levels half way from one to the other: over the frames kept, by their weight, each pixel shows near half of each, wherever its own noise begins.
    #[test]
    fn the_frames_together_mix_two_levels() {
        let mut s = Smooth::default();
        let (mut worst, starts) = (0.0f32, 32);
        let mut seen = vec![0.5f32; starts];
        for k in 0..200 {
            let _ = s.step(Some(STILL), [200, 100]);
            for (i, m) in seen.iter_mut().enumerate() {
                let shown = (i as f32 / starts as f32 + s.grain()).fract() < 0.5;
                *m = 0.9 * *m + 0.1 * f32::from(u8::from(shown));
                if k > 50 {
                    worst = worst.max((*m - 0.5).abs());
                }
            }
        }
        assert!(worst < 0.1, "{worst}");
        s.edges = Edges::Simple;
        assert_eq!(s.grain(), 0.0, "no past to mix it with: the same pixels each frame");
    }

    /// The jumper flown on and turned between two frames, the eye in it: nothing of its cabin has gone anywhere, seen from there (ticket 135: each
    /// point of it was looked for as far off as it had flown); seen from beside, it was where it was, not where it is.
    #[test]
    fn what_goes_with_the_jumper_is_looked_for_in_it() {
        let one = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let turned = |a: f64| [[a.cos(), 0.0, -a.sin()], [0.0, 1.0, 0.0], [a.sin(), 0.0, a.cos()]];
        let seated = |r: &Ridden| {
            let own = [0.5, 1.6, 1.5];
            Stood { at: core::array::from_fn(|k| r.0[k] + (0..3).map(|j| r.1[j][k] * own[j]).sum::<f64>()), axes: r.1, wide: [1.0, 0.5] }
        };
        let (was, now) = (([6.0e6, 0.0, 0.0], one), ([6.0e6, 1.0, -1.7], turned(0.02)));
        let mut s = Smooth { ridden: Some(was), ..Smooth::default() };
        assert_eq!(s.step(Some(seated(&was)), [200, 100]).1.ridden, 0.0, "no frame before");
        s.ridden = Some(now);
        let b = s.step(Some(seated(&now)), [200, 100]).1;
        assert_eq!(b.ridden, 1.0);
        for c in 0..3 {
            assert!(b.rides_went[c].abs() < 1e-6, "{:?}", b.rides_went);
            for r in 0..3 {
                assert!((b.rides_turn[c][r] - f32::from(u8::from(c == r))).abs() < 1e-6, "{:?}", b.rides_turn);
            }
        }
        assert!(b.went[2].abs() > 1.0, "the land went by");
        // (From an eye that stays, the jumper 2 m on: its places were 2 m back.)
        let mut s = Smooth { ridden: Some((STILL.at, one)), ..Smooth::default() };
        let _ = s.step(Some(STILL), [200, 100]);
        s.ridden = Some(([2.0, 10.0, 0.0], one));
        let b = s.step(Some(STILL), [200, 100]).1;
        assert!((b.rides_went[0] + 2.0).abs() < 1e-6 && b.went == [0.0; 3], "{:?}", b.rides_went);
    }

    /// The clouds near are put together over the frames however edges are smoothed: where the last eye stood is told, and each of their four rays has its turn.
    #[test]
    fn the_clouds_have_their_past_however_edges_are_smoothed() {
        for edges in [Edges::Off, Edges::Simple, Edges::Frames] {
            let mut s = Smooth { edges, ..Smooth::default() };
            assert_eq!(s.step(Some(STILL), [200, 100]).1.was, [0.0; 2], "no frame before");
            let b = s.step(Some(Stood { at: [2.0, 10.0, 0.0], ..STILL }), [200, 100]).1;
            assert_eq!((b.was, b.went), (STILL.wide, [2.0, 0.0, 0.0]), "{edges:?}");
            let mut rays: Vec<f32> = (0..4).map(|_| (s.ray_of_four()[0], s.step(Some(STILL), [200, 100])).0).collect();
            rays.sort_by(f32::total_cmp);
            assert_eq!(rays, [0.0, 1.0, 2.0, 3.0], "{edges:?}");
            s.anew();
            assert_eq!(s.step(Some(STILL), [200, 100]).1.was, [0.0; 2], "a jump");
        }
    }

    #[test]
    fn a_frame_is_carried_to_where_the_last_one_saw_it() {
        let mut s = Smooth::default();
        let (shift, first) = s.step(Some(STILL), [200, 100]);
        assert!(first.mode == 3.0 && shift[0].abs() <= 0.005 && shift[1].abs() <= 0.01, "no frame before, a pixel's half at most");
        // Gone 2 m to its right and turned a quarter to its left: what was ahead is now to the right, and the last eye is 2 m to the left.
        let now = Stood { at: [2.0, 10.0, 0.0], axes: [[0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]], ..STILL };
        let (_, b) = s.step(Some(now), [200, 100]);
        assert_eq!(b.mode, 2.0);
        // (What the next frame's shift will be is told ahead, as it then is.)
        let ahead = s.ahead([200, 100], 1.0);
        assert_eq!(s.step(Some(now), [200, 100]).0, ahead);
        let _ = s.step(Some(now), [200, 100]);
        // (A point 5 m ahead of the new eye: at -5 along its back, which is the old right: 5 m to the old eye's right, and the 2 m gone.)
        let carried: Vec<f32> = (0..3).map(|r| b.turn[2][r] * -5.0 + b.went[r]).collect();
        assert!((carried[0] - -3.0).abs() < 1e-6 && carried[1].abs() < 1e-6 && carried[2].abs() < 1e-6, "{carried:?}");
        // (What sways has gone on by the wind's clock, not by one moved by hand.)
        for (clock, later) in [(100.0, 0.0), (100.0625, 0.0625), (100.0625, 0.0), (90.0, 0.0), (90.125, 0.125)] {
            s.clock = clock;
            assert_eq!(s.step(Some(now), [200, 100]).1.later, later, "{clock}");
        }
        // Another size, or not smoothed so: no frame before.
        assert_eq!(s.step(Some(now), [100, 100]).1.mode, 3.0);
        s.edges = Edges::Simple;
        let (shift, alone) = s.step(Some(now), [100, 100]);
        assert_eq!((shift, alone.mode), ([0.0; 2], 1.0));
        // (The way up told all the same, and how wide the window is: what lies under water is seen by them.)
        assert!((alone.up[1] - 0.98).abs() < 0.01 && alone.wide == STILL.wide, "{:?}", alone.up);
    }
}
