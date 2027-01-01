//! The gate drawn where it stands: its model's pieces given to the scene once; then each frame, while it is in view, what today's game tells its
//! programs (forms::gate::told `draws`) laid in the scene's one block: its front's numbers, its back's, each thing drawn's own.
use base::bytemuck;
use draw::gate::{Cuts, DRAWN, Piece as Laid, Told};
use draw::scene::Scene;
use forms::gate::told::{Called, Count, Counts, Foot, Footing, Lamps, Light, Now, Piece, Program, Room, Signs, Table, lit_sectors, told};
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
    /// The eye's axes there: right, up, back.
    pub axes: [[f64; 3]; 3],
    pub px: f64,
    pub size: (f64, f64),
    pub light: Light,
    pub foot: Foot,
}

pub struct Gated {
    meshes: [Mesh; 4],
    counts: Counts,
    lamps: Lamps,
    /// Its ring's signs, a letter a slot, and those of the address one goes to on their way to lit.
    slots: Vec<char>,
    signs: Signs,
    pub doing: Doing,
    /// What it stands on: buried, but where a viewer shows it whole (`posed.rs`).
    pub(crate) footing: Footing,
    /// Its ground at its foot (till its land there is held: today's own before it is read), and what reads it.
    pub foot: Foot,
    pub(crate) ground: Option<world::moment::gate_foot::GateFoot>,
    told: Box<Told>,
    room: Room,
    /// Its DHD, and the land's height where that stands, once read.
    pub dhd: Option<crate::dhded::Dhded>,
    pub(crate) dhd_high: Option<f64>,
    /// How high its ground is along its water, from its left to its right, m.
    pub(crate) along: Option<[f32; draw::through::GROUND]>,
    /// Its machine, once it stands on a world of a seed.
    pub dialled: Option<crate::dialled::Dialled>,
    /// Its event horizon.
    pub(crate) horizon: crate::horizoned::Horizoned,
    /// Its kawoosh.
    pub(crate) kawoosh: crate::kawooshed::Kawooshed,
    /// What creeps up it.
    pub(crate) creepers: crate::creepers::Creepers,
    /// Its DHD used by hand.
    pub hand: crate::dhd_hand::Hand,
    /// Its pieces on the card, once put there: given again, not made again, to each scene that draws its world.
    kept: Option<draw::gate::Kept>,
}
/// How far out the splash goes and how wide its head is, m.
pub(crate) fn splash() -> [f64; 2] {
    let s = sim::vortex::own::roomiest(&sim::vortex::VORTEX_DEFAULTS);
    [s.length, s.head]
}
impl Gated {
    /// Whether its splash is all out at a moment played, or it is seen open with none.
    pub(crate) fn splashed(&self, played: f64) -> bool {
        let open = self.dialled.as_ref().and_then(|d| d.moves).and_then(|m| m.wormhole);
        open.is_some_and(|w| w.vortex.is_none_or(|v| played - v.at > sim::vortex::WHEN.full))
    }
    /// How many triangles all of it is.
    pub fn triangles(&self) -> usize {
        self.meshes.iter().zip(ROUND).map(|(m, (_, many))| m.triangles.len() / 3 * many as usize).sum()
    }
    /// Its pieces made: the gate of this address and point of origin's, on the world of this seed.
    pub fn new(gate: GateSymbols, world: u32) -> Gated {
        let dhd = crate::dhded::Dhded::new(gate.address, gate.poo, world);
        let slots = forms::gate::told::called::ring_letters(gate);
        let meshes: [Mesh; 4] = [forms::gate::sector_mesh(), forms::gate::side_mesh(), forms::gate::ring_mesh(&signs::ring_signs(gate, world)), forms::gate::back_mesh()];
        let [sector, side, ring, back] = [0, 1, 2, 3].map(|k| Count::of(&meshes[k]));
        Gated { meshes, counts: Counts { sector, ring, side, back }, lamps: Lamps::default(), slots, signs: Signs::default(), doing: Doing::default(), footing: Footing::Buried, foot: Foot { foot: [0.36, 0.33, 0.24], high: 0.0, aged: [0.0; 3], moss: [0.3, 0.36, 0.18] }, ground: None, told: Box::new(bytemuck::Zeroable::zeroed()), room: Room::default(), dhd, dhd_high: None, along: None, dialled: None, horizon: Default::default(), kawoosh: Default::default(), hand: Default::default(), creepers: Default::default(), kept: None }
    }
    /// The gate of a seed's world: a canon world's has canon's address and point of origin, as the book has them (`dialling::World::of`).
    pub fn of_seed(seed: u32) -> Option<Gated> {
        let w = crate::dialling::World::of(seed);
        (!w.address.is_empty()).then(|| Gated::new(GateSymbols { address: &w.address, poo: w.poo }, seed))
    }
    /// What it does, as the jumper's displays say it (`displays::go`): at `now`, its machine's clock, ms.
    pub fn dial(&self, now: f64) -> crate::displays::go::Dial {
        let Some(d) = &self.dialled else { return Default::default() };
        let open = d.moves.is_some_and(|m| m.wormhole.is_some());
        let left = d.machine.gate(d.here).and_then(|g| g.until).filter(|_| open).map(|t| ((t - now) / 1000.0).max(0.0));
        crate::displays::go::Dial { lit: (self.doing.lit.max(0) as usize + usize::from(self.doing.lock_lit)).min(7), open, left, ring: self.doing.ring.to_radians() }
    }
    /// It and its DHD put on the card, on any thread, if they are not: given to a scene the first time that draws them.
    pub(crate) fn kept_on(&mut self, (device, queue): (&wgpu::Device, &draw::writes::Queue)) {
        if self.kept.is_none() {
            let lines: Vec<Vec<f32>> = self.meshes.iter().map(|m| forms::gate::joined(&m.lines)).collect();
            let pieces: Vec<Laid> = self.meshes.iter().zip(&lines).zip(ROUND).map(|((m, lines), (first, many))| Laid { corners: &m.corners, triangles: &m.triangles, lines, first, many }).collect();
            self.kept = Some(draw::gate::Kept::of(device, queue, &pieces));
        }
        self.dhd.iter_mut().for_each(|d| d.kept_on((device, queue)));
    }
    /// The card lost: put on the new one as it is next drawn.
    pub(crate) fn lost(&mut self) {
        self.kept = None;
        self.creepers.again();
        self.dhd.iter_mut().for_each(crate::dhded::Dhded::lost);
    }
    /// What goes on from frame to frame as it is the first time: its lamps, lit or dark at once, its horizon's water and its kawoosh from their beginnings, whatever
    /// was seen of it before (a picture's: `views.rs`).
    pub(crate) fn afresh(&mut self) {
        (self.lamps, self.signs, self.horizon, self.kawoosh) = Default::default();
        self.dhd.iter_mut().for_each(crate::dhded::Dhded::afresh);
    }
    /// How high its ring's middle is over its ground, m.
    pub fn middle(&self) -> f64 {
        self.horizon.centre()
    }
    /// Shut, nothing dialled, nobody at its DHD.
    pub(crate) fn anew(&mut self) {
        (self.dialled, self.doing, self.hand) = Default::default();
        self.afresh();
    }
    /// The address that glows on its ring: where no DHD works alone, to dial by its ring. Beside one that works, "it kills the look" (the owner, 2026-12-31).
    fn on_its_ring(&self) -> Option<Called> {
        self.dialled.as_ref()?.called.filter(|_| !self.dhd.as_ref().is_some_and(|d| d.works))
    }
    /// A frame: its lamps a step on (`beat`: the clock, ms), and it told to the scene as it is seen; none: it is not here. `in_view`: whether it
    /// is drawn (out of the view it still casts its shadow).
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, beat: f64, seen: Option<&Seen>, in_view: bool) {
        let d = self.doing;
        let levels = self.lamps.step(lit_sectors(d.lit, d.lock_lit), beat);
        let eye = seen.map(|s| [s.eye[0], s.eye[1] - self.middle(), s.eye[2]]);
        let called = self.on_its_ring();
        for (k, v) in self.signs.step(&self.slots, called.as_ref(), eye, beat).into_iter().enumerate() {
            self.told.signs[k / 4][k % 4] = v as f32;
        }
        let Some(s) = seen else { return scene.gate_told(&card.queue, None, false) };
        // (A scene that has not its pieces yet: another card's, or its world's come back to.)
        if !scene.gate_has() {
            self.kept_on((&card.device, &card.queue));
            let dhd = self.dhd.as_ref().and_then(crate::dhded::Dhded::kept);
            if let Some(Err(e)) = self.kept.as_ref().map(|k| scene.gate_given(&card.device, k, dhd)) {
                println!("the gate's pieces: {e}");
                return;
            }
        }
        let now = Now { ring: d.ring, lock_top: d.lock_top, lock_bottom: d.lock_bottom, footing: self.footing, levels, foot: s.foot, counts: self.counts };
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

#[cfg(test)]
mod tests {
    use super::*;

    /// An address set glows on the ring only where the DHD does not work, or there is none.
    #[test]
    fn the_ring_is_dark_beside_a_dhd_that_works() {
        let mut g = Gated::of_seed(3000).expect("its gate");
        let mut d = crate::dialled::Dialled::new(3000, None);
        d.lights(Some(crate::dialling::HERE + 1));
        let dhd = g.dhd.as_mut().expect("its DHD");
        d.beat(&dhd.keys, 1000.0, &mut dhd.look);
        assert!(d.called.is_some(), "an address set");
        g.dialled = Some(d);
        assert_eq!(g.on_its_ring(), None);
        g.dhd.iter_mut().for_each(|d| d.works = false);
        assert!(g.on_its_ring().is_some_and(|c| c.done == 0), "a DHD that does not");
        g.dhd = None;
        assert!(g.on_its_ring().is_some(), "none");
    }
}
