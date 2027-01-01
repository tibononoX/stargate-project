use std::collections::HashMap;

use base::arena::Arena;
use base::bytemuck;
use base::jobs::Pool;
use base::num::{Pad, V3, V4};
use packet::{Eye, Packet, Stood};

use crate::bound::{What, made};
use crate::data::Data;
use crate::eye;
pub use crate::frame::Marks;
pub(crate) use crate::frame::{Aside, Standing};
use crate::given::{Given, Piece};
use crate::ground::Ground;
use crate::groups::{Groups, Source};
use crate::list::{FRAME, Res, needed};
use crate::pages::Pages;
use crate::pictures::{Common, Pictures, Size};
use crate::programs::{Lent, Programs, Trust};
use crate::whole::Whole;

/// What a frame's own lists take, bytes: the pieces moved, and a little.
const ARENA: usize = 1 << 20;

/// A view drawn: what it was given, what of it is on the card, what it is drawn with.
pub struct Scene {
    pub(crate) given: Given,
    pub(crate) data: Data,
    pub(crate) pictures: Pictures,
    pub(crate) groups: Groups,
    pub(crate) draws: wgpu::Buffer,
    pub programs: Programs,
    pub trust: Trust,
    /// The eye as it was last drawn from, on a window so large; whether it has climbed since the air's picture was drawn.
    eye: Option<(Eye, [u32; 2])>,
    pub(crate) climbed: bool,
    /// The pieces near enough for their water to be drawn apart from its bed, run by run (`waters.rs`).
    pub(crate) watered: Vec<core::ops::Range<u32>>,
    /// Whether northern lights lie over the land, the eye over them.
    pub(crate) northern: bool,
    /// The passes that run: with a screen to show it on, without, and drawn only to be laid into another's (`beside_only`).
    pub(crate) runs: [Vec<bool>; 3],
    /// Whether it is drawn only to be laid into another's.
    pub(crate) beside_only: bool,
    /// The part of its window it is drawn in then: its left, its top, its width, its height; all of it, if none is told (`only`).
    pub(crate) part: Option<[u32; 4]>,
    /// How many points its frames are drawn at, at the most (`drawn_as`).
    most: Option<u32>,
    arena: Arena,
    /// The land made here, in the place of the view's own.
    pub(crate) ground: Option<Ground>,
    /// A world drawn whole by its own numbers (`over`).
    pub(crate) whole: Option<Whole>,
    /// The sea's waves, once a world is drawn whole.
    pub(crate) waves: Option<crate::waves::Waves>,
    /// Told which pass is being drawn.
    pub marks: Marks,
    /// How each frame is seen a hair aside from the last, its edges smoothed.
    pub(crate) aside: Aside,
    /// A world's trees on the card, and those standing in view.
    pub trees: crate::trees::Trees,
    /// What lies among the trees: the kinds' models, those lying this frame; their pictures, once made; those far off, by the tile.
    pub things: crate::strewn::Things,
    pub(crate) specks: Option<crate::specks::Specks>,
    /// The pictures its world's stones are to wear, while they are painted.
    pub(crate) looks: Option<crate::looks::Painting>,
    /// Those of a world's own kinds far off, by the tile (`sown.rs`).
    pub sown_far: crate::specks::Tiles,
    /// Its own stones far off, by the tile (`stones.rs`).
    pub stone_far: crate::specks::Tiles,
    /// The grass near: its tufts, their blades.
    pub grass: crate::grass::Grass,
    /// The grass far off: its cards.
    pub meadow: crate::meadow::Meadow,
    /// What would grow in the far trees' cells, as the card works it out.
    pub sprouts: crate::sprouts::Sprouts,
    /// The gate: its model's pieces and what it is told.
    pub gate: crate::gate::Gate,
    /// The puddle jumper.
    pub ship: crate::ship::Ship,
    /// The ships seen from under, by which they press down what grows.
    pub(crate) soles: crate::pressed::Soles,
    /// The other ships there are, drawn as the jumper is, each in its turn (`Scene::ship_in_turn`); whose turn it is: 0 the jumper's.
    pub(crate) moored: Vec<crate::ship::Ship>,
    pub(crate) in_turn: usize,
    /// The person one plays.
    pub person: crate::person::Person,
    /// What the jumper's HUD lays on the land; what is seen of its speed, and its HUD.
    pub(crate) onland: crate::onland::OnLand,
    /// The caves near.
    pub(crate) caves: crate::caves::Caves,
    pub(crate) outlined: crate::outlined::Line,
    /// Its world's clouds from high up.
    pub(crate) clouds: crate::clouds::Clouds,
    pub(crate) sped: crate::sped::Sped,
    pub(crate) hud: crate::hud::Hud,
    /// Its hologram in hover, the picture the HUD lays on the glass.
    pub(crate) holo: crate::holo::Holo,
    /// Its displays' solids, in light, and the picture they go in.
    pub(crate) solids: crate::solids::Solids,
    /// A ship's inside seen from above, and the pictures it is drawn in.
    pub(crate) cutaway: crate::cutaway::Cutaway,
    pub dhd: crate::dhd::Dhd,
    pub horizon: crate::horizon::Horizon,
    pub kawoosh: crate::kawoosh::Kawoosh,
    pub(crate) trip: crate::trip::Trip,
    /// Whether the eye is past a gate's water, in the place behind it.
    pub(crate) through: crate::through::Shown,
    /// Whether the tunnel covers the frame: only the view's picture is put on the screen then.
    pub(crate) covered: bool,
    /// The sun's maps of the trees, once they are drawn.
    pub(crate) suns: Option<crate::suns::Suns>,
    /// Whether none of the land is waited for: what is painted of it before may have holes (the near ground's rings).
    pub(crate) land_whole: bool,
    /// How far round the eye the near ground may be painted, m (`world::pieces::Land::clear`).
    pub(crate) land_clear: f64,
    /// Which of its pieces drawn lie round the eye (`rings::Under`).
    pub(crate) land_under: crate::rings::Under,
    /// What crossed the ground near the eye, as the card was told.
    pub(crate) tracked: crate::tracked::Tracked,
    /// Their pictures from all sides, once the first is made.
    pub(crate) pictured: Option<crate::pictured::Pictured>,
    /// How much of the sun's disc all that stands leaves seen.
    pub(crate) sun_seen: crate::sunseen::SunSeen,
    /// Whether the sun's light through what stands is drawn this frame.
    pub(crate) sun_laid: bool,
    /// The layers hidden (`layers.rs`): none in the game.
    pub(crate) hidden: crate::layers::Layers,
    /// The window's frame in short parts: given before it is drawn, taken after. None: all in the recorder handed to `draw`.
    pub cuts: Option<crate::cuts::Cuts>,
}

/// What a scene lends one drawn beside it, to be opened with on any thread (`Scene::new_beside`): its programs, what their pictures have in common.
#[derive(Clone)]
pub struct Lends {
    programs: Lent,
    /// Others of its sort of world made already, if any.
    pub more: Option<Lent>,
    pictures: Common,
}

/// What changes on the card as the eye moves, worked out before any of it is told: nothing here asks the computer for memory.
struct Moved<'a> {
    see: [f32; 16],
    pieces: Option<&'a [Piece]>,
}

impl Scene {
    pub fn new(device: &wgpu::Device, queue: &crate::writes::Queue, pool: &Pool, given: Given, screen: wgpu::TextureFormat, trust: Trust) -> Result<Scene, String> {
        let mut s = Scene::made(device, queue, given, (screen, trust), None)?;
        s.asks(device, pool);
        Ok(s)
    }
    /// One drawn only to be laid into another's (`beside`) till it is taken over (`take_over`): its colour and its depth, its land and its air
    /// round it; none of its smoothing over frames, what it keeps of them, its sun's rays; an airless world's sky none either (phase 9a a, the
    /// owner, 2026-12-22: "make it cheap"). Nor what of its land cannot reach a pixel from so far: no pages of its finer relief, no grass's lists,
    /// till it is made whole (`whole_land`, the owner, 2026-12-22: "Cut it, with the check").
    /// Made on any thread, of what the one it is drawn beside lends it (`lends`); those of its programs that one has not are then to be asked for (`asks`).
    pub fn new_beside(device: &wgpu::Device, queue: &crate::writes::Queue, given: Given, (screen, trust): (wgpu::TextureFormat, Trust), by: &Lends) -> Result<Scene, String> {
        Scene::made(device, queue, given, (screen, trust), Some(by))
    }
    /// What it lends one drawn beside it.
    pub fn lends(&self) -> Lends {
        Lends { programs: self.programs.lent(), more: None, pictures: self.pictures.common() }
    }
    /// Its programs asked for, those it has not.
    pub fn asks(&mut self, device: &wgpu::Device, pool: &Pool) {
        self.programs.ask(device, pool, &self.trust, None);
    }
    fn made(device: &wgpu::Device, queue: &crate::writes::Queue, given: Given, (screen, trust): (wgpu::TextureFormat, Trust), beside: Option<&Lends>) -> Result<Scene, String> {
        let beside_only = beside.is_some();
        let mut programs = Programs::new(device, &given.kind, given.has_near(), screen);
        if let Some(by) = beside {
            programs.share(&by.programs);
            by.more.iter().for_each(|l| programs.share(l));
        }
        let mut data = Data::new(device, queue, &given)?;
        crate::waves::none(device, &mut data);
        data.pressed_begun(device);
        data.no_shade_in_the_air(device);
        if !beside_only {
            data.grass(device);
        }
        // (None but where a world's land is made: `live`.)
        Pages::new(device, &mut data, 1, false);
        let sizes = Size::beside(given.size, beside.map(|by| by.pictures.size));
        let pictures = Pictures::new(device, queue, sizes, (beside_only, !trust.rock_anew), beside.map(|by| &by.pictures)).ok_or("no pictures")?;
        let draws = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("draws"),
            size: size_of::<made::Draw>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let aside = Aside::begun(device, (&programs, &mut data), given.size, beside_only)?;
        let groups = grouped(device, &programs, &Source { data: &data, pictures: Some(&pictures), draws: Some(&draws), own: None, numbers: &[], but: &[] })?;
        let mut beside = needed(FRAME, &[Res::Colour, Res::Depth]);
        // (An airless world's sky is not laid in: the one it is laid into draws its own there.)
        beside.iter_mut().zip(FRAME).filter(|(_, p)| p.name == "walls").for_each(|(r, _)| *r = false);
        if given.kind == "airless" {
            beside.iter_mut().zip(FRAME).filter(|(_, p)| p.name == "sky").for_each(|(r, _)| *r = false);
        }
        let runs = [needed(FRAME, &[Res::Screen]), needed(FRAME, &[Res::View]), beside];
        let first = eye::of(&given.see);
        let mut s = Scene {
            given,
            data,
            pictures,
            groups,
            draws,
            programs,
            trust,
            eye: None,
            climbed: false,
            watered: Vec::new(),
            waves: None,
            northern: false,
            runs,
            beside_only,
            part: None,
            most: None,
            arena: Arena::new(ARENA),
            ground: None,
            whole: None,
            marks: Marks::default(),
            aside,
            trees: Default::default(),
            pictured: None,
            suns: None,
            things: Default::default(),
            specks: None,
            looks: None,
            sown_far: Default::default(),
            stone_far: Default::default(),
            grass: Default::default(),
            meadow: Default::default(),
            sprouts: Default::default(),
            gate: Default::default(),
            person: Default::default(),
            onland: Default::default(),
            caves: Default::default(),
            outlined: Default::default(),
            clouds: Default::default(),
            sped: Default::default(),
            hud: Default::default(),
            holo: Default::default(),
            solids: Default::default(),
            cutaway: Default::default(),
            ship: Default::default(),
            moored: Vec::new(),
            soles: Default::default(),
            in_turn: 0,
            dhd: Default::default(),
            horizon: Default::default(),
            kawoosh: Default::default(),
            trip: Default::default(),
            through: Default::default(),
            covered: false,
            land_whole: true,
            land_clear: f64::INFINITY,
            land_under: Default::default(),
            tracked: Default::default(),
            cuts: None,
            sun_seen: crate::sunseen::SunSeen::new(device),
            sun_laid: false,
            hidden: crate::layers::Layers::ALL,
        };
        queue.put(&s.draws, 0, bytemuck::bytes_of(&s.given.see));
        s.eye = Some((first, s.given.size));
        Ok(s)
    }

    /// The same on a card that took the place of a lost one: all made again from what the processor kept, the eye where it was. `trust`: this card's
    /// own, which may be had another way than the last (ticket 309).
    pub fn again(self, device: &wgpu::Device, queue: &crate::writes::Queue, pool: &Pool, (screen, trust): (wgpu::TextureFormat, Trust)) -> Result<Scene, String> {
        let much = self.much();
        let (eye, size, marks, edges, hidden) = (self.eye, self.pictures.window, self.marks, self.aside.smooth.edges, self.hidden);
        let mut s = Scene::new(device, queue, pool, self.given, screen, trust)?;
        (s.marks, s.aside.smooth.edges, s.hidden) = (marks, edges, hidden);
        s.much_as(much);
        s.most = self.most;
        s.resize(device, queue, size)?;
        if let Some((eye, _)) = eye {
            s.look(queue, &Packet { eye });
        }
        Ok(s)
    }

    pub(crate) fn regroup(&mut self, device: &wgpu::Device) -> Result<(), String> {
        self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] })?;
        self.sprouts.unbound();
        if let Some(a) = self.ground.as_mut().and_then(|g| g.afar.as_mut()) {
            a.bind(device, &self.programs, &self.data, (&self.pictures, &self.draws))?;
        }
        self.ship_regrouped(device)?;
        // (The sky's own numbers' group with them, as on a new size: else its pass reads the land's from then on.)
        self.sky_group(device)
    }

    /// Other worlds' lands laid in beside this one's, before its sky, up to `BESIDE` (the owner, 2026-12-22: "we'll very rarely have more than 3
    /// planets in the same sky"): each its colour and its depth as that world's own scene drew them this frame from the same eye (`as_drawn`);
    /// none, no more. Each place bound: those past the last hold the first again, which the nearest of them all, taken pixel by pixel, does not
    /// change (`pass/others.wgsl`). Told only as they change: its program's group is made again.
    pub fn beside(&mut self, device: &wgpu::Device, others: &[[wgpu::TextureView; 2]]) -> Result<(), String> {
        for (k, [colour, deep]) in OTHERS.iter().enumerate() {
            match others.get(k).or(others.first()) {
                Some([c, d]) => {
                    self.data.pictures.insert((*colour).into(), c.clone());
                    self.data.pictures.insert((*deep).into(), d.clone());
                }
                None => {
                    self.data.pictures.remove(*colour);
                    self.data.pictures.remove(*deep);
                }
            }
        }
        self.regroup(device)
    }
    /// Which of its sky's planets each of those laid in is (`Light::hour.planets`), for the ring of its air (`pass/others.wgsl`): none, below
    /// nought; how much more open the eye is over this world than over each of theirs, by which the light they drew is seen.
    pub fn beside_airs(&self, queue: &crate::writes::Queue, which: [i32; BESIDE], open: [f32; BESIDE]) {
        if let Some(b) = self.data.buffers.get(BESIDES) {
            let mut all = [[-1.0f32; 4], [1.0; 4]];
            for k in 0..BESIDE {
                (all[0][k], all[1][k]) = (which[k] as f32, open[k]);
            }
            queue.put(b, 0, bytemuck::bytes_of(&all));
        }
    }
    /// One drawn beside taken over as the one drawn (`from`, the one it takes the place of, at its size): its land made whole (`whole_land`), its
    /// pictures too, and what that one kept of its frames handed to it, so that its first frame is smoothed as that one's next would have been,
    /// from what was seen.
    pub fn take_over(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, from: &mut Scene) -> Result<(), String> {
        // (The walls' paint kept in them is that one's.)
        (self.aside.walls.laid, from.aside.walls.laid) = (false, false);
        if self.beside_only {
            self.most = from.most;
            self.beside_only = false;
            self.made_whole(device, queue);
            // (That one's own, which it draws in no more: none made in the switch's frame, some 370 MB of the card's at 2560 x 1440, nothing copied.)
            let whole = !from.beside_only;
            if whole {
                std::mem::swap(&mut self.pictures, &mut from.pictures);
            } else {
                self.pictures = Pictures::new(device, queue, from.pictures.sizes(), (false, !self.trust.rock_anew), Some(&from.pictures.common())).ok_or("no pictures")?;
            }
            self.glow_sized(device, from.much())?;
            self.hands(from);
            self.regroup(device)?;
            self.air_shade_made(device)?;
            if whole {
                self.aside.smooth.kept_of(&from.aside.smooth);
                return Ok(());
            }
        }
        // (Handed already as it was made whole, `Ahead::whole`: its groups made again only for what is new since.)
        self.handed(device, from)?;
        if let (Some(kept), Some(into)) = (from.pictures.view(Res::History), self.pictures.view(Res::History))
            && from.pictures.sizes() == self.pictures.sizes()
        {
            let mut encoder = device.create_command_encoder(&Default::default());
            encoder.copy_texture_to_texture(kept.texture().as_image_copy(), into.texture().as_image_copy(), kept.texture().size());
            queue.later(encoder.finish());
            self.aside.smooth.kept_of(&from.aside.smooth);
        }
        Ok(())
    }
    /// What it drew last, its colour before its edges are smoothed and its depth: for another scene to lay in beside its own (`beside`).
    pub fn as_drawn(&self) -> Option<[wgpu::TextureView; 2]> {
        Some([self.pictures.view(Res::Colour)?.clone(), self.pictures.deep.clone()])
    }
    /// Its next frames, while it is drawn only to be laid into another's, only in this part of the window (its left, its top, its width, its height),
    /// where its ball and its air are: nothing elsewhere, as if it had drawn nothing there.
    pub fn only(&mut self, part: [u32; 4]) {
        self.part = Some(part);
    }
    /// Its next frame seen as far aside as another's next (`Smooth::as_with`): what it draws is laid into that one's.
    pub fn aside_as(&mut self, other: &Scene) {
        self.aside.smooth.as_with(&other.aside.smooth);
    }

    /// Another view's numbers in the place of this one's.
    pub fn give(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, given: Given) -> Result<(), String> {
        if given.kind != self.given.kind || given.has_near() != self.given.has_near() {
            return Err("another kind of world, or of view: it must be opened anew".into());
        }
        let mut data = Data::new(device, queue, &given)?;
        crate::waves::none(device, &mut data);
        data.pressed_begun(device);
        data.no_shade_in_the_air(device);
        if self.data.has_grass() {
            data.grass(device);
        }
        (self.given, self.data) = (given, data);
        self.tracked.forget();
        // (The trees' pictures are another world's: made again as its own come.)
        self.pictured = None;
        self.specks = None;
        self.suns = None;
        self.glow_sized(device, self.much())?;
        self.regroup(device)?;
        if let Some((eye, _)) = self.eye.take() {
            self.look(queue, &Packet { eye });
        }
        Ok(())
    }

    /// The shaders' tables given anew: no program is made again for them.
    pub fn tables(&self, queue: &crate::writes::Queue, bytes: &[u8]) {
        if let Some(b) = self.data.buffers.get("tables").filter(|_| bytes.len() == made::TABLES.len()) {
            queue.put(b, 0, bytes);
        }
    }

    pub fn resize(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, size: [u32; 2]) -> Result<(), String> {
        self.resize_by(device, queue, size, None)
    }
    /// The same of one drawn beside another's (`by`): what they share of their pictures, that one's (`pictures::SHARED`).
    pub fn resize_by(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, size: [u32; 2], by: Option<&Scene>) -> Result<(), String> {
        self.most = by.map_or(self.most, |b| b.most);
        let sizes = Size::of(size, self.most);
        if sizes != self.pictures.sizes() && size[0] > 0 && size[1] > 0 {
            self.pictures = Pictures::new(device, queue, sizes, (self.beside_only, !self.trust.rock_anew), by.map(|b| b.pictures.common()).as_ref()).ok_or("no pictures")?;
            if let Some(w) = &mut self.whole {
                w.sized(device, &mut self.data, sizes.drawn);
            }
            // (What was kept of the frames before was in the pictures let go.)
            self.aside.smooth.anew();
            self.glow_sized(device, self.much())?;
            self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers: &[], but: &[] })?;
            self.sky_group(device)?;
        }
        Ok(())
    }

    /// Its frames drawn at so many points at the most from now on, their edges' smoothing bringing them up to the window's size; none, at that size. What they are then drawn at.
    pub fn drawn_as(&mut self, device: &wgpu::Device, queue: &crate::writes::Queue, most: Option<u32>) -> Result<[u32; 2], String> {
        if most != self.most {
            self.most = most;
            self.resize(device, queue, self.pictures.window)?;
        }
        Ok(self.drawn_size())
    }

    /// The numbers the view was given with; how its nearest part was seen.
    /// Its layers hidden from the next frame (`layers.rs`; the Ascended Editor's Light and layers), and which are.
    pub fn hide(&mut self, hidden: crate::layers::Layers) {
        self.hidden = hidden;
    }
    pub fn hidden(&self) -> crate::layers::Layers {
        self.hidden
    }
    pub fn numbers(&self) -> &made::Frame {
        &self.given.frame
    }
    pub fn sees(&self) -> &[f32; 16] {
        &self.given.see
    }
    /// The eye the view was given with.
    pub fn first_eye(&self) -> Eye {
        eye::of(&self.given.see)
    }
    /// How high it was over its sea's level, m.
    pub fn height(&self) -> f32 {
        self.given.frame.u_globe.y * self.given.world.R_
    }
    /// The window's size: its view's, and what is laid over it.
    #[allow(clippy::misnamed_getters, reason = "the scene's size is its window's; the pictures' own `size` is `drawn_size`")]
    pub fn size(&self) -> [u32; 2] {
        self.pictures.window
    }
    /// What its world is drawn at: the same, or fewer points (`drawn_as`).
    pub fn drawn_size(&self) -> [u32; 2] {
        self.pictures.size
    }
    /// What the view's data and the frame's pictures take on the card, bytes.
    pub fn bytes(&self) -> [u64; 2] {
        [self.data.bytes, self.pictures.bytes]
    }
    /// What a program of no frame's list is bound to (`alone.rs`): this view's numbers and pictures, some others in the place of those by their names.
    pub fn lent(
        &self,
        device: &wgpu::Device,
        (label, layout, binds): (&str, &wgpu::BindGroupLayout, &[crate::bound::Bind]),
        numbers: &[(&str, &wgpu::Buffer)],
        but: &[(&str, &wgpu::TextureView)],
    ) -> Result<wgpu::BindGroup, String> {
        Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, numbers, but }.group(device, label, layout, binds)
    }
    /// The view as it was last drawn, its first row the lowest.
    pub fn picture(&self) -> &wgpu::Texture {
        &self.pictures.view
    }
    /// The depth of the last frame drawn (its depth alone: so near over how far ahead, piece.wgsl `placed`), and how the window's places are
    /// seen by it (`packet::eye::way`, as the sky's passes read it, before it is seen a hair aside): for a viewer laying something over the
    /// view by where each place of it is (the Ascended Editor's Nature Viewer, its view bounded to a patch).
    pub fn seen_deep(&self) -> Option<(&wgpu::TextureView, [f32; 12])> {
        Some((&self.pictures.deep, self.aside.standing?.way))
    }

    /// Seen from there on: the pieces, what they are lit and coloured by as the eye's place changes it, the sky's ways.
    pub fn look(&mut self, queue: &crate::writes::Queue, p: &Packet) {
        let size = self.pictures.size;
        if self.eye == Some((p.eye, size)) {
            return;
        }
        let was = self.eye.map(|(e, _)| e.at);
        self.eye = Some((p.eye, size));
        self.arena.empty();
        let climbed = was != Some(p.eye.at);
        let mut frame = *self.given.frame;
        let tall = size[1] as f32 / size[0] as f32;
        let moved = moved(&self.arena, &self.given, &p.eye, tall, climbed, &mut frame);
        let stood = Stood { at: p.eye.at.map(f64::from), axes: eye::axes(&p.eye).map(|a| a.map(f64::from)), wide: [p.eye.wide, p.eye.wide * tall] };
        self.aside.standing = Some(Standing { see: moved.see, way: bytemuck::cast(frame.u_way), sky: None, stood: Some(stood), clock: frame.u_wind.w, open: frame.u_adapted.y });
        queue.put(&self.draws, 0, bytemuck::bytes_of(&moved.see));
        if let Some(b) = self.data.buffers.get("fr") {
            queue.put(b, 0, bytemuck::bytes_of(&frame));
        }
        if let Some(pieces) = moved.pieces {
            queue.put(&self.data.pieces, 0, bytemuck::cast_slice(pieces));
        }
        self.climbed |= climbed;
    }
}

fn moved<'a>(arena: &'a Arena, g: &Given, eye: &Eye, tall: f32, climbed: bool, frame: &mut made::Frame) -> Moved<'a> {
    let see = eye::see(eye, tall);
    frame.u_way = bytemuck::cast::<[f32; 12], [Pad; 3]>(eye::way(eye, tall));
    if eye.at == [0.0; 3] {
        return Moved { see, pieces: climbed.then(|| &*arena.list(g.pieces.len(), |k| g.pieces[k])) };
    }
    // (The pieces moved the other way, and back where their places on the planet are read from.)
    let f = &g.frame.u_eyeFrame;
    let by =
        |a: V3<f32>, b: V3<f32>, c: V3<f32>| [a.x, a.y, a.z].into_iter().zip([b.x, b.y, b.z]).zip([c.x, c.y, c.z]).map(|((a, b), c)| a * eye.at[0] + b * eye.at[1] + c * eye.at[2]);
    let mut way = [0.0; 3];
    for (w, v) in way.iter_mut().zip(by(f[0].v, f[1].v, f[2].v)) {
        *w = v;
    }
    let radius = g.world.R_;
    frame.u_lift = V3 { x: frame.u_lift.x + way[0], y: frame.u_lift.y + way[1], z: frame.u_lift.z + way[2] };
    frame.u_globe.y += eye.at[1] / radius;
    let [near, far] = eye::air_reach(frame.u_globe.y * radius, radius);
    frame.u_farAir = V4 { x: near, y: far, ..frame.u_farAir };
    let one = |k: usize| {
        let mut p = g.pieces[k];
        (0..3).for_each(|i| p[12 + i] -= way[i]);
        p
    };
    Moved { see, pieces: climbed.then(|| &*arena.list(g.pieces.len(), one)) }
}

/// What the programs of a gate's water gone through are told: nothing, till one is by it.
pub(crate) type Through = crate::through::Block;

/// What a program may wait for, given after a scene is made: the gate's block, its DHD's, the keys' symbols (`gate.rs`, `dhd.rs`).
pub(crate) const WAITED: [&str; 63] = [
    // (Each tile's own: `sprouts.rs`.)
    crate::sprouts::LIST,
    // (A world's clouds, its weather's map: `Scene::clouds_put`.)
    "clouded_", "u_cloudShapes", "weatherHeld_", "u_weather", "u_weatherColumns", "u_weatherNear", "u_weatherNearColumns", "u_weatherShowers",
    "wrn",
    "gatesOf", "dh", "u_symbols", "hzn", "sht", "u_phaseMap", "u_disc_", "fom", "blr", "u_drawn", "pff", "lyd", "u_picture", "u_plumeDeep", "trp", "u_ways", "u_clouds", "u_wall", "u_was",
    "u_halved", "u_glowFrom", "whitened", "prs", "u_tailored", "shp", "u_sunDeep", "u_glyphs", "u_nooks", OTHERS[0][0], OTHERS[0][1], OTHERS[1][0], OTHERS[1][1], OTHERS[2][0], OTHERS[2][1],
    // (The jumper's HUD's block, its lists and letters made as it is first put: `Scene::hud_put`; what is seen of its speed: `Scene::sped_put`; what it lays on the
    // land: `Scene::onland_put`.)
    "hud",
    "onland",
    // (Its caves' list, made as the first is given: `Scene::caves_put`.)
    "cavesOf",
    // (The line round what is used: `Scene::outlined_put`.)
    "outlined",
    "sped",
    "spedMarks",
    // (Its near ground's rings': `Rings::new`.)
    crate::rings::MEANT,
    // (Its hologram's block and picture, made as the HUD is first put: `Scene::holo_sized`.)
    "holo",
    "holoLand",
    "u_holo",
    // (Its displays' solids, given as the HUD is first put: `Scene::solids_put`.)
    "solidOf",
    "solidParts",
    "solidHigh",
    "u_solids",
    // (A ship's inside from above, made as the HUD is first put: `Scene::cutaway_made`.)
    "cut", "cutParts", "u_cut", "u_cutRooms", "u_cutHull",
];
/// The most other worlds' lands laid in beside this one's at once: as many as are drawn beside (`sim::near::SCENES_MOST`).
pub const BESIDE: usize = 3;
/// Other worlds' lands as their scenes drew them, each its colour and its depth, as `pass/others.wgsl` names them; which of the sky's planets each is.
const OTHERS: [[&str; 2]; BESIDE] = [["u_other", "u_otherDeep"], ["u_other1", "u_otherDeep1"], ["u_other2", "u_otherDeep2"]];
pub(crate) const BESIDES: &str = "besides";

pub(crate) fn grouped(device: &wgpu::Device, p: &Programs, from: &Source<'_>) -> Result<Groups, String> {
    let shared = |g: usize| from.group(device, "shared", &p.shared[g], made::SHARED[g]);
    let (mut own, mut turned) = (HashMap::new(), HashMap::new());
    let walls = from.pictures.map(|p| [("u_walls", &p.walls[1].0), ("u_wallsWere", &p.walls[0].0)]);
    for s in &p.slots {
        if !own.contains_key(s.base) {
            let binds = &p.binds[s.base];
            // (A program whose own block has no room yet waits for it, drawing nothing: the gate's and its DHD's, till their pieces are given; one
            // that reads what a scene drawn beside has not, never runs there.)
            if binds.iter().any(|b| WAITED.contains(&b.name) && !from.data.buffers.contains_key(b.name) && !from.data.pictures.contains_key(b.name)) {
                continue;
            }
            let lacks = |r: Res| crate::pictures::NOT_BESIDE.contains(&r) && from.pictures.is_some_and(|p| p.view(r).is_none());
            if binds.iter().any(|b| crate::list::made_by_a_pass(b.name).is_some_and(lacks)) {
                continue;
            }
            // (Nor one that reads the grass's lists, where it has none: `Scene::new_beside`.)
            if binds.iter().any(|b| crate::data::grass_lists().any(|(n, ..)| n == b.name) && !from.data.buffers.contains_key(b.name)) {
                continue;
            }
            let draw = binds.iter().any(|b| b.what == What::Draw);
            if let Some(but) = walls.as_ref().filter(|w| binds.iter().any(|b| w.iter().any(|(n, _)| *n == b.name))) {
                turned.insert(s.base, (Source { but, ..*from }.group(device, s.base, &p.own[s.base], binds)?, draw));
            }
            own.insert(s.base, (from.group(device, s.base, &p.own[s.base], binds)?, draw));
        }
    }
    Ok(Groups { shared: [shared(0)?, shared(1)?, shared(2)?], sky: None, own, turned })
}
