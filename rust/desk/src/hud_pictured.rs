//! The hologram's own picture (rust/docs/systems/the-jumpers-hud.md, phase 3; the owner, 2026-12-22: "Build the pass, but only for near trees anyway,
//! not far ones"): what it is told this frame, laid by `hud_holo.rs` (its eye as the block's, its ground's depth, what stands by a solid of its form,
//! the trees it shows (`hud_relief::KEPT`) by their pictures, `draw::holo`), and its mark on the glass, between the ground and the jumper.
use draw::holo::{Block, FLATS, Flat};
use draw::trees::Stood;

use crate::hud_holo::{EASE, P3, SIDE, View};
use crate::hud_stands::{Stands, Tree};

/// Its picture's side is made in steps of so many px: it is made again only as the window or the view changes it by so much; one it was made at is kept
/// while the block fits in it, and is under so many steps smaller (the view widens and comes back with the speed).
const STEP: u32 = 64;
const LOOSE: u32 = 3;
/// Its picture's longer side at the most, px: larger on the window than this (seen aslant, on a sheet of light one turns one's head from), it is drawn coarser there. A card holds 8,192.
const FINEST: f64 = 2048.0;
/// So many trees on it at the most.
const TREES: usize = 4096;

/// What its picture is told this frame (none laid: not drawn), kept from frame to frame.
#[derive(Default)]
pub struct Pictured {
    pub block: Block,
    /// How much of its picture it draws into, and how large the picture is (px).
    pub used: [u32; 2],
    pub size: [u32; 2],
    pub flat: Vec<Flat>,
    pub stood: Vec<Stood>,
    pub laid: bool,
    /// Where on the window its picture's top left, top right and bottom left are (px).
    corners: [[f64; 2]; 3],
}
impl Pictured {
    /// A frame's begun for a view: its lists emptied (their room made once), its eye the block's, its picture as large as the block is seen there.
    pub fn begin(&mut self, v: &View, (light, shade): (P3, f64), (thing, room): (([f32; 3], f32), ([f32; 3], f32))) {
        if self.flat.capacity() < FLATS {
            self.flat.reserve(FLATS);
            self.stood.reserve(TREES);
        }
        self.flat.clear();
        self.stood.clear();
        self.laid = false;
        // (The block as far as it may reach, seen: its sides, its ground eased no higher or lower than so far.)
        let mut box_ = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
        for k in 0..8 {
            let q = [if k & 1 == 0 { -SIDE } else { SIDE }, if k & 2 == 0 { -EASE } else { EASE }, if k & 4 == 0 { -SIDE } else { SIDE }];
            if let Some(([x, y], _)) = v.projected(q) {
                box_ = [box_[0].min(x - 2.0), box_[1].max(x + 2.0), box_[2].min(y - 2.0), box_[3].max(y + 2.0)];
            }
        }
        let [x0, x1, y0, y1] = box_;
        let unit = v.unit().min(FINEST / (x1 - x0).max(y1 - y0).max(1.0));
        self.used = [((x1 - x0) * unit).ceil().max(1.0) as u32, ((y1 - y0) * unit).ceil().max(1.0) as u32];
        let was = self.size;
        self.size = [0, 1].map(|k| if self.used[k] <= was[k] && was[k] - self.used[k] < LOOSE * STEP { was[k] } else { self.used[k].div_ceil(STEP) * STEP });
        self.corners = [v.window([x0, y1]), v.window([x1, y1]), v.window([x0, y0])];
        let f = |v: f64| v as f32;
        let [fx, fz] = v.shown.ahead;
        let eye = v.eye();
        self.block = Block {
            see: see(v.camera(), box_),
            ways: [f(fx), f(fz), f(v.k), f(SIDE)],
            light: [f(light[0]), f(light[1]), f(light[2]), f(shade)],
            thing: [thing.0[0], thing.0[1], thing.0[2], thing.1],
            room: [room.0[0], room.0[1], room.0[2], room.1],
            eye: [f(eye[0]), f(eye[1]), f(eye[2]), 1.0],
        };
    }
    /// A tree on it by its pictures, so much of it seen: its foot on the relief's ground there (m over the spot's), eased as the block eases it; none past its sides.
    pub fn tree(&mut self, v: &View, (st, tree): (&Stands, &Tree), ground: f64, (in_room, seen): (bool, f32)) {
        let at = v.own(st.at);
        if at[0].abs() > v.radius || at[1].abs() > v.radius || self.stood.len() >= TREES {
            return;
        }
        let foot = v.at(at, ground);
        let tall = tree.tall.max(0.1);
        // (Its height eased as a whole, as much as its top is: its own shape kept.)
        let lift = ((v.lift(ground + tall) - foot[1]) / (tall * v.k)).clamp(0.05, 1.0);
        let f = |v: f64| v as f32;
        self.stood.push(Stood {
            place: [f(foot[0]), f(foot[1]), f(foot[2]), tree.size],
            how: [tree.turn, f(lift), if in_room { 1.0 } else { 0.0 }, seen],
            how2: [if tree.lies { 1.0 } else { 0.0 }, if tree.south { 1.0 } else { 0.0 }, 0.0, 0.0],
            which: tree.which,
            bend: draw::trees::BEND,
        });
    }
    /// The trees told.
    pub fn told(&mut self) {
        self.laid = true;
    }
    /// Its mark on the window, its picture as much as it was drawn into.
    pub fn mark(&self, p: &mut crate::hud_painter::Painter) {
        let far = [self.used[0] as f32 / self.size[0].max(1) as f32, self.used[1] as f32 / self.size[1].max(1) as f32];
        p.picture(self.corners, far, 1.0);
    }
}

/// From the block's frame to its picture, for its eye (its height's sine and cosine, how far it is, points) and so much of what it sees (across, from
/// and to; up, from and to; points as the window has them): columns of four. Its depth from 0 at a fifth of its distance to 1 at three times it.
pub fn see((s, c, w): (f64, f64, f64), [x0, x1, y0, y1]: [f64; 4]) -> [f32; 16] {
    let (cx, cy, hx, hy) = (0.5 * (x0 + x1), 0.5 * (y0 + y1), 0.5 * (x1 - x0), 0.5 * (y1 - y0));
    let (near, far) = (0.2 * w, 3.0 * w);
    let (a, b) = (far / (far - near), -far * near / (far - near));
    let rows =
        [[w / hx, cx * s / hx, -cx * c / hx, -cx * w / hx], [0.0, (w * c + cy * s) / hy, (w * s - cy * c) / hy, -cy * w / hy], [0.0, -a * s, a * c, a * w + b], [0.0, -s, c, w]];
    core::array::from_fn(|k| rows[k % 4][k / 4] as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the picture's eye sees of a place is where the block's own reckoning puts it: the same place across and up its picture, nearer nearer.
    /// Seen ever so large (the owner's Tel'tak, one's head turned from its HUD: 10,880 px across, and the game fell, 2026-12-28), its picture is no larger than so much, and lies on the
    /// window as large as it is seen.
    #[test]
    fn its_picture_has_a_most() {
        let shown = crate::hud_holo::tests::view(25.0).shown;
        let wide = |unit: f64| {
            let v = View::of(25.0, ([792.0, 700.0], [1.0, 0.0], [0.0, -1.0], unit), shown, 0.0);
            let mut p = Pictured::default();
            p.begin(&v, ([0.0, 1.0, 0.0], 0.35), (([1.0; 3], 1.0), ([1.0; 3], 1.0)));
            assert!(p.size.iter().all(|s| f64::from(*s) <= FINEST + f64::from(STEP)), "{unit}: {:?}", p.size);
            (p.corners[1][0] - p.corners[0][0], p.used[0])
        };
        let (one, many) = (wide(1.0), wide(40.0));
        assert!((many.0 / one.0 - 40.0).abs() < 1e-6 && many.1 > one.1, "{one:?} {many:?}");
        assert!((f64::from(one.1) - one.0).abs() <= 1.0, "a pixel of it for one of the window's");
    }
    #[test]
    fn the_picture_sees_as_the_block_does() {
        let v = crate::hud_holo::tests::view(25.0);
        let mut p = Pictured::default();
        p.begin(&v, ([0.0, 1.0, 0.0], 0.35), (([1.0; 3], 1.0), ([1.0; 3], 1.0)));
        let m = p.block.see;
        let clip = |q: P3| -> [f64; 4] { core::array::from_fn(|r| (0..4).map(|c| f64::from(m[c * 4 + r]) * [q[0], q[1], q[2], 1.0][c]).sum()) };
        let mut depths = Vec::new();
        for q in [[0.0, 0.0, 0.0], [100.0, 30.0, -100.0], [-110.0, -40.0, 110.0], [0.0, 60.0, 120.0]] {
            let (on, _) = v.seen(q).expect("seen");
            let c = clip(q);
            let (x, y, z) = (c[0] / c[3], c[1] / c[3], c[2] / c[3]);
            assert!(x.abs() <= 1.0 && y.abs() <= 1.0 && (0.0..=1.0).contains(&z), "{q:?}: {x} {y} {z}");
            // (Across its picture as the window has it, then on the window from its corners.)
            let (u, t) = (0.5 * (x + 1.0), 0.5 * (1.0 - y));
            let [a, b, cc] = p.corners;
            let w = [a[0] + u * (b[0] - a[0]) + t * (cc[0] - a[0]), a[1] + u * (b[1] - a[1]) + t * (cc[1] - a[1])];
            assert!((w[0] - on[0]).abs() < 0.01 && (w[1] - on[1]).abs() < 0.01, "{q:?}: {w:?} against {on:?}");
            depths.push((v.seen(q).expect("seen").1, z));
        }
        depths.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(depths.windows(2).all(|w| w[0].1 < w[1].1), "{depths:?}");
        assert!(p.size[0] % STEP == 0 && p.size[0] >= p.used[0] && p.used[0] > 200);
    }

    /// A tree is told where it stands on the block, as high as the block eases it, its shape kept.
    #[test]
    fn a_tree_is_told_where_it_stands() {
        let v = crate::hud_holo::tests::view(25.0);
        let mut p = Pictured::default();
        p.begin(&v, ([0.0, 1.0, 0.0], 0.35), (([1.0; 3], 1.0), ([1.0; 3], 1.0)));
        let tree = |which: u32, tall: f64| Tree { which, turn: 0.5, size: 1.2, lies: false, south: false, tall };
        let st = |at: [f64; 2]| Stands { at, foot: 0.0, form: crate::hud_stands::Form::Round { wide: 1.0, high: 1.0 }, what: "TREES", drawn: true, tree: None };
        let (shown, ahead) = (v.shown.at, v.shown.ahead);
        let at = |a: f64, b: f64| [shown[0] - a * ahead[1] + b * ahead[0], shown[1] + a * ahead[0] + b * ahead[1]];
        p.tree(&v, (&st(at(5.0, 10.0)), &tree(3, 4.0)), 0.0, (false, 1.0));
        p.tree(&v, (&st(at(-8.0, 2.0)), &tree(1, 40.0)), 2.0, (true, 1.0));
        p.tree(&v, (&st(at(40.0, 0.0)), &tree(2, 4.0)), 0.0, (false, 1.0));
        p.told();
        assert_eq!(p.stood.len(), 2, "none past its sides");
        let (low, tall) = (&p.stood[0], &p.stood[1]);
        assert_eq!((low.which, tall.which), (3, 1));
        assert!((low.place[0] as f64 - 5.0 * v.k).abs() < 1e-3 && (low.place[2] as f64 - 10.0 * v.k).abs() < 1e-3 && low.place[1].abs() < 1e-3);
        assert!(low.how[1] > 0.9 && tall.how[1] < 0.5 && tall.how[2] == 1.0, "{:?} {:?}", low.how, tall.how);
        assert!((f64::from(tall.place[1]) + f64::from(tall.how[1]) * 40.0 * v.k - v.lift(42.0)).abs() < 1e-3);
    }
}
