//! The DHD drawn where it stands, beside its gate: its model and the picture of its keys' symbols given to the scene once; then each frame what
//! today's game tells its program (forms::dhd::told) laid in the scene's block.
use base::bytemuck;
use draw::bound::made;
use draw::scene::Scene;
use forms::dhd::layout::{DhdKey, MAX_KEYS, dhd_glyphs, dhd_keys};
use forms::dhd::look::{Look, look_of};
use forms::dhd::mesh::{DhdMesh, dhd_mesh};
use forms::dhd::picture::{Picture, smaller, symbol_picture};
use forms::dhd::told::{self, DhdLights, Foot, Kind, Light, Now, Ranges, Room, key_places, place_at};

use crate::card::Card;
use crate::gated::Seen;

pub struct Dhded {
    /// Whether it dials: every one does today. Where one does not, the address one goes to glows on the gate's ring (`Gated::on_its_ring`).
    pub works: bool,
    mesh: DhdMesh,
    pub keys: Vec<DhdKey>,
    places: [f32; MAX_KEYS * 4],
    /// The picture of its keys' symbols, with its smaller sizes.
    pictures: Vec<Picture>,
    /// How its keys and its dome stand (nothing dialled, till its gate's machine says), and their lights as they come on and go out.
    pub look: Look,
    lights: DhdLights,
    room: Room,
    told: Box<made::Dhd>,
    /// It on the card, once put there (`Gated::kept_on`).
    kept: Option<draw::dhd::Kept>,
}
impl Dhded {
    /// How many triangles it is.
    pub fn triangles(&self) -> usize {
        self.mesh.triangles.len() / 3
    }
    /// The DHD of the gate of this address and point of origin, on the world of this seed; none: its keys cannot be laid (said).
    pub fn new(address: &str, poo: u32, world: u32) -> Option<Dhded> {
        let keys = dhd_keys(&dhd_glyphs(poo, Some((address, world))));
        let symbols: Vec<_> = keys.iter().map(forms::dhd::symbols::symbol_of).collect();
        let first = symbol_picture(&symbols);
        let mut pictures = smaller(&first);
        pictures.insert(0, first);
        let mesh = dhd_mesh(&keys).map_err(|e| println!("the DHD's model: {e}")).ok()?;
        Some(Dhded { works: true, mesh, places: key_places(&keys), look: look_of(&keys, None, ""), keys, pictures, lights: DhdLights::default(), room: Room::default(), told: Box::new(bytemuck::Zeroable::zeroed()), kept: None })
    }
    pub(crate) fn kept(&self) -> Option<&draw::dhd::Kept> {
        self.kept.as_ref()
    }
    /// Put on the card, on any thread, if it is not.
    pub(crate) fn kept_on(&mut self, by: (&wgpu::Device, &draw::writes::Queue)) {
        if self.kept.is_none() {
            let sizes: Vec<&[u8]> = self.pictures.iter().map(|p| p.bytes.as_slice()).collect();
            let first = (self.pictures[0].wide as u32, self.pictures[0].high as u32);
            self.kept = Some(draw::dhd::Kept::of(by, (&self.mesh.corners, &self.mesh.triangles, self.mesh.solid as u32), first, &sizes));
        }
    }
    pub(crate) fn lost(&mut self) {
        self.kept = None;
    }
    /// Its lights as they are the first time: each there at once, at its next frame.
    pub(crate) fn afresh(&mut self) {
        self.lights = DhdLights::default();
    }
    /// A frame: its lights a step on (`beat`: the clock, ms), and it told to the scene as it is seen; none: it is not here. `high`: its ground's
    /// height where it stands, m; `ground`: the light off the ground; `in_view`: whether it is drawn (out of the view it still casts its shadow).
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, beat: f64, seen: Option<(&Seen, f64, [f64; 3])>, in_view: bool) {
        let look = told::Look { keys: &self.look.keys, dome: self.look.dome, dome_next: self.look.dome_next, down: None, over: None };
        self.lights.step(&look, beat);
        let Some((s, high, ground)) = seen else { return scene.dhd_told(&card.queue, None, false) };
        // (A scene that has not its model yet: another card's, or its world's come back to.)
        if !scene.dhd_has() {
            self.kept_on((&card.device, &card.queue));
            if let Some(Err(e)) = self.kept.as_ref().map(|k| scene.dhd_given(&card.device, k)) {
                println!("the DHD's model: {e}");
                return;
            }
        }
        let foot = Foot { foot: s.foot.foot, aged: s.foot.aged, moss: s.foot.moss };
        let now = Now { place: place_at(high), lights: &self.lights, places: &self.places, foot, ranges: Ranges::of(&self.mesh) };
        let light = Light { from: s.light.from, direct: s.light.direct, ambient: s.light.ambient, ground: Some(ground) };
        let block = &mut *self.told;
        told::told(&mut self.room, &now, (s.eye, Kind::Whole), &light, &mut |_, _, _, table| {
            for (name, v) in table {
                draw::dhd::put(block, name, v);
            }
        });
        scene.dhd_told(&card.queue, Some(&self.told), in_view);
    }
}
