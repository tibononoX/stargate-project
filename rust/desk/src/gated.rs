//! The gate drawn where it stands: its model's pieces given to the scene once; then each frame, while it is in view, what today's game tells its
//! programs (forms::gate::told `draws`) laid in the scene's one block: its front's numbers, its back's, each thing drawn's own.
use base::bytemuck;
use draw::gate::{Cuts, DRAWN, Piece as Laid, Told};
use draw::scene::Scene;
use forms::gate::told::{Count, Counts, Foot, Footing, Lamps, Light, Now, Piece, Program, Room, Table, lit_sectors, told};
use forms::gate::{Mesh, signs};
use rules::ring::GateSymbols;

use crate::card::Card;

/// A ball all of it lies in, in its own land's frame (today's `STONES`: it and its DHD), m.
pub const BALL: ([f64; 3], f64) = ([-1.0, 3.0, 1.5], 9.5);
/// How many times each piece goes round, and the first of those drawn it is: the ninth, its side, the ring, the back.
const ROUND: [(u32, u32); 4] = [(0, 9), (9, 9), (18, 1), (19, 9)];

/// What it does now: its ring's turn (degrees), its locking chevron's parts, how many chevrons are lit and whether the top one is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Doing {
    pub ring: f64,
    pub lock_top: f64,
    pub lock_bottom: f64,
    pub lit: i32,
    pub lock_lit: bool,
}
/// How it is seen this frame: the eye in its land's frame (m), a metre's pixels a metre away, the window, the land's light, its foot.
pub struct Seen {
    pub eye: [f64; 3],
    pub px: f64,
    pub size: (f64, f64),
    pub light: Light,
    pub foot: Foot,
}

pub struct Gated {
    meshes: [Mesh; 4],
    counts: Counts,
    lamps: Lamps,
    pub doing: Doing,
    /// Its ground at its foot (till its land there is held: today's own before it is read), and what reads it.
    pub foot: Foot,
    ground: Option<world::moment::gate_foot::GateFoot>,
    told: Box<Told>,
    room: Room,
}
impl Gated {
    /// Its pieces made: the gate of this address and point of origin's.
    pub fn new(gate: GateSymbols) -> Gated {
        let meshes: [Mesh; 4] = [forms::gate::sector_mesh(), forms::gate::side_mesh(), forms::gate::ring_mesh(&signs::ring_signs(gate)), forms::gate::back_mesh()];
        let [sector, side, ring, back] = [0, 1, 2, 3].map(|k| Count::of(&meshes[k]));
        Gated { meshes, counts: Counts { sector, ring, side, back }, lamps: Lamps::default(), doing: Doing::default(), foot: Foot { foot: [0.36, 0.33, 0.24], high: 0.0, aged: [0.0; 3], moss: [0.3, 0.36, 0.18] }, ground: None, told: Box::new(bytemuck::Zeroable::zeroed()), room: Room::default() }
    }
    /// The gate of a seed's own world. (A canon world's has canon's address: those are told in no seed, and not here yet.)
    pub fn of_seed(seed: u32) -> Option<Gated> {
        let (address, poo) = rules::address::seeded_address(seed, |_| false)?;
        Some(Gated::new(GateSymbols { address: &address, poo }))
    }
    /// A frame: its lamps a step on (`beat`: the clock, ms), and it told to the scene as it is seen; none: it is not here. `in_view`: whether it
    /// is drawn (out of the view it still casts its shadow).
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, beat: f64, seen: Option<&Seen>, in_view: bool) {
        let d = self.doing;
        let levels = self.lamps.step(lit_sectors(d.lit, d.lock_lit), beat);
        let Some(s) = seen else { return scene.gate_told(&card.queue, None, false) };
        // (A scene that has not its pieces yet: another card's, or its world's come back to.)
        if !scene.gate_has() {
            let pieces: Vec<Laid> = self.meshes.iter().zip(ROUND).map(|(m, (first, many))| Laid { corners: &m.corners, triangles: &m.triangles, lines: &m.lines, first, many }).collect();
            if let Err(e) = scene.gate_put(&card.device, &pieces) {
                println!("the gate's pieces: {e}");
                return;
            }
        }
        let now = Now { ring: d.ring, lock_top: d.lock_top, lock_bottom: d.lock_bottom, footing: Footing::Buried, levels, foot: s.foot, counts: self.counts };
        let (mut cuts, block) = (Cuts::default(), &mut *self.told);
        told(&mut self.room, &now, (s.eye, s.px, s.size), &s.light, &mut |program, piece, _, table| laid(block, &mut cuts, program, piece, table));
        scene.gate_told(&card.queue, Some((&self.told, cuts)), in_view);
    }
}

/// Which of those drawn a piece is.
fn number(piece: Piece) -> usize {
    match piece {
        Piece::Sector(i) => ROUND[0].0 as usize + i,
        Piece::Side(i) => ROUND[1].0 as usize + i,
        Piece::Ring => ROUND[2].0 as usize,
        Piece::Back(i) => ROUND[3].0 as usize + i,
    }
}
/// One of today's draw calls laid in the block: its side told all its program has been told by then, and its own turn, slide, number and light kept
/// by which of those drawn it is; `cuts`: which lines are drawn.
fn laid(told: &mut Told, cuts: &mut Cuts, program: Program, piece: Piece, table: &Table) {
    let n = number(piece).min(DRAWN - 1);
    let of = |name: &str| table.iter().find(|(n, _)| *n == name).map(|(_, v)| v.as_slice());
    let back = matches!(piece, Piece::Back(_));
    for (name, v) in table {
        told.put(back, name, v);
    }
    if let (Some(&[c, s]), Some(&[a, b])) = (of("u_turn"), of("u_slid")) {
        told.turned[n] = [c, s, a, b];
    }
    match program {
        Program::Faces => told.which[n] = [of("u_sector").map_or(0.0, |v| v[0]), of("u_lit").map_or(0.0, |v| v[0]), f32::from(!back), 0.0],
        Program::Cuts => match piece {
            Piece::Sector(_) | Piece::Ring => cuts.front = true,
            Piece::Side(_) => cuts.side = true,
            Piece::Back(_) => cuts.back = true,
        },
    }
}

impl crate::flown::Flown {
    /// The gate this frame: told as it is seen where the chart is its own and it is in the view, left out anywhere else and on any other world.
    pub(crate) fn gate_beat(&self, gated: &mut Option<Gated>, card: &Card, scene: &mut Scene, seen: &world::pieces::Seen, focal: f64) {
        let which = self.over.place().mapped.facts.which;
        if which.body != world::other_world::Body::Gate {
            return scene.gate_told(&card.queue, None, false);
        }
        if gated.is_none() {
            *gated = Gated::of_seed(which.seed);
        }
        let (chart, at) = (&self.over.under.chart, &self.at);
        let [ex, ez] = chart.flat(at.up, self.over.radius());
        let eye = [ex, at.y, ez];
        // (The eye's axes and the chart's there, both in the gate's land's frame: its ball told in the eye's.)
        let frame = chart.frame(at.up);
        let rel: [f64; 3] = core::array::from_fn(|k| BALL.0[k] - eye[k]);
        let way: [f64; 3] = core::array::from_fn(|k| frame[0][k] * rel[0] + frame[1][k] * rel[1] + frame[2][k] * rel[2]);
        let local = seen.axes.map(|a| a[0] * way[0] + a[1] * way[1] + a[2] * way[2]);
        let in_view = seen.sides.iter().all(|s| s[0] * local[0] + s[1] * local[1] + s[2] * local[2] + s[3] >= -BALL.1 * (s[0] * s[0] + s[1] * s[1] + s[2] * s[2]).sqrt());
        let f = &self.moment.frame;
        let three = |v: base::num::V3<f32>| [f64::from(v.x), f64::from(v.y), f64::from(v.z)];
        let light = Light { from: three(f.u_sunTo), direct: three(f.u_direct), ambient: three(f.u_ambient) };
        let size = scene.size();
        let now = self.when.time;
        let Some(gated) = gated else { return };
        let place = self.over.place().clone();
        if let (Some(squares), true) = (self.made.squares(), chart.at_gate) {
            let ground = gated.ground.get_or_insert_with(|| world::moment::gate_foot::GateFoot::new(&place));
            if let Some(foot) = ground.foot(&place, squares, f, &self.over.light.sky.colors) {
                gated.foot = foot;
            }
        }
        let here = chart.at_gate.then(|| Seen { eye, px: focal, size: (f64::from(size[0]), f64::from(size[1])), light, foot: gated.foot });
        gated.beat(card, scene, now, here.as_ref(), in_view);
    }
}
