//! The Texture Viewer (docs/ascended-editor-plan/09-the-texture-viewer.md; the owner, 2026-12-23: "so I can check each types properly under decent lighting
//! condition, before even thinking of implementing it in game"): a piece of ground alone in the View, a kind at a time, painted, laid, seen in depth and lit
//! by the game's own rules, today's beside propositions of the editor's. A viewer: nothing of the game is changed.
use std::path::Path;
use std::time::{Duration, Instant, SystemTime};

use base::jobs::Pool;
use desk::card::Card;
use desk::files::newest;
use egui::{Align2, Color32, Rect, Sense, pos2, vec2};
use ui::look as looks;
use world::given::Frame;
use world::worlds::Which;

pub mod asked;
pub mod cut;
pub mod faced;
pub mod fallen;
pub mod figures;
pub mod kinds;
pub mod laid;
pub mod look;
pub mod mossed;
pub mod proposed;

use kinds::KINDS;
use laid::{Ground, Layers, split};
use look::{Eye, Look};
use proposed::Proposed;

/// egui's id of its picture (after the views' own, `view::MODELS`).
pub const PICTURE: u64 = 7;
/// How often the files are looked at.
const LOOKED: Duration = Duration::from_millis(200);
/// As many side by side at the most, today's among them.
pub const MOST: usize = 4;

/// What was drawn, for it to be drawn again once any of it changes.
#[derive(Clone, PartialEq)]
struct Drawn {
    look: Look,
    size: [u32; 2],
    /// How often what is laid on it was painted, and what fell on it.
    on: [u32; 2],
    parts: Vec<(String, u32)>,
    ground: u32,
    numbers: u32,
}

pub struct Textures {
    pub look: Look,
    /// Where its eye is, on its way to where it is asked.
    eye: Eye,
    moved: Option<Instant>,
    ground: Ground,
    pub proposed: Vec<Proposed>,
    of: Option<usize>,
    /// What is laid on it, which; what fell on it.
    laid: [Option<(usize, Proposed)>; 2],
    /// Which are shown: today's; the propositions by their names, put out (new ones are shown).
    pub today: bool,
    pub out: Vec<String>,
    /// An order said how it is shown: not how it was kept.
    pub asked: bool,
    /// The numbers of the world its colours, its air and its layers are of, kept as they were when it was taken; how often they were.
    world: Option<(Which, Box<Frame>)>,
    numbers: u32,
    /// The stone that world is made of (`kinds::STONES`).
    pub stone: usize,
    /// Its time of year when they were taken, years from the middle of its summer.
    pub season: f64,
    /// It was put away since: its world's numbers are to be taken again.
    stale: bool,
    looked: Option<Instant>,
    seen: Option<SystemTime>,
    /// Its rectangle in the window, px; none while it is not shown.
    pub rect: Option<[u32; 4]>,
    picture: Option<wgpu::Texture>,
    lent: bool,
    drawn: Option<Drawn>,
    /// The figures of what is shown, by their names, worked out while they are asked for.
    pub measures: bool,
    measured: Vec<(String, figures::Measured)>,
    pub wrong: Option<String>,
}
impl Default for Textures {
    fn default() -> Textures {
        let look = Look::default();
        Textures {
            look,
            eye: look.eye,
            moved: None,
            ground: Ground::default(),
            proposed: Vec::new(),
            of: None,
            laid: [None, None],
            today: true,
            out: Vec::new(),
            asked: false,
            world: None,
            numbers: 0,
            stone: 0,
            season: 0.0,
            stale: false,
            looked: None,
            seen: None,
            rect: None,
            picture: None,
            lent: false,
            drawn: None,
            measures: false,
            measured: Vec::new(),
            wrong: None,
        }
    }
}

impl Textures {
    /// Whether it has no numbers of its world's yet: they come with that world's ground, painted as it is drawn.
    pub fn waits_for_its_world(&self) -> bool {
        self.world.is_none()
    }
    /// Its files looked at with the next frame, whatever was looked at last.
    pub fn look_again(&mut self) {
        self.looked = None;
    }
    /// What is shown side by side, from the left.
    pub fn parts(&self) -> Vec<String> {
        self.drawn.iter().flat_map(|d| &d.parts).map(|(n, _)| if n == "Today's" { n.clone() } else { format!("Proposition {n}") }).collect()
    }
    /// The picture it was last drawn into.
    pub fn picture(&self) -> Option<&wgpu::Texture> {
        self.picture.as_ref()
    }
    /// The means of today's layers: a kind's two faces', tone, height, tilts.
    pub fn means(&self, kind: usize) -> Option<[[f32; 4]; 2]> {
        let (_, f) = self.world.as_ref()?;
        Some([0, 1].map(|v| f.u_groundMeans[2 * kind + v].array()))
    }
    /// The card lost: all it had there made again.
    pub fn again(&mut self) {
        let was = std::mem::take(self);
        (self.look, self.eye, self.today, self.out) = (was.look, was.eye, was.today, was.out);
        (self.ground.times, self.measures) = (was.ground.times, was.measures);
    }
    /// The eye where it is asked to be at once, not followed (a picture asked for).
    pub fn arrived(&mut self) {
        (self.eye, self.moved) = (self.look.eye, None);
    }
    /// Whether what is shown is all that was asked for: nothing being read, made or painted, the eye there, the picture drawn.
    pub fn settled(&self) -> bool {
        self.looked.is_some()
            && self.ground.there()
            && !self.ground.waits()
            && self.of == Some(self.look.kind)
            && self.laid.each_ref().map(|t| t.as_ref().map(|t| t.0)) == [self.look.on, self.look.fell]
            && !self.painted().any(Proposed::waits)
            && self.eye == self.look.eye
            && self.drawn.as_ref().is_some_and(|d| d.look == Look { now: self.season, ..self.look })
    }
    /// What is wrong, if anything is: with the game's text cut for it, or with a proposition's file.
    pub fn faults(&self) -> impl Iterator<Item = (&str, &str)> {
        let own = self.ground.wrong.as_deref().or(self.wrong.as_deref()).map(|w| ("The ground", w));
        own.into_iter().chain(self.painted().filter_map(|p| Some((p.name.as_str(), p.wrong.as_deref()?))))
    }
    /// The kind's propositions, what is laid on it, what fell on it.
    fn painted(&self) -> impl Iterator<Item = &Proposed> {
        self.proposed.iter().chain(self.laid.iter().flatten().map(|t| &t.1))
    }
    fn shown(&self) -> impl Iterator<Item = (&str, Layers<'_>, u32)> {
        let theirs = self.proposed.iter().filter(|p| !self.out.contains(&p.name)).filter_map(|p| Some((p.name.as_str(), Some(p.layers()?), p.times)));
        // (Today's alone where nothing else is there to be shown.)
        let none = theirs.clone().next().is_none();
        (self.today || none).then_some(("Today's", None, 0)).into_iter().chain(theirs).take(MOST)
    }

    /// A frame of it, if it is shown: what its files changed read again, its picture drawn once something of it is another. What could not be is said.
    pub fn frame(&mut self, with: (&Card, &Pool, &Path), world: &crate::view::View, encoder: &mut wgpu::CommandEncoder) {
        self.wrong = self.framed(with, world, encoder).err();
    }
    fn framed(&mut self, (card, pool, root): (&Card, &Pool, &Path), world: &crate::view::View, encoder: &mut wgpu::CommandEncoder) -> Result<(), String> {
        let Some([_, _, wide, high]) = self.rect.filter(|r| r[2] > 1 && r[3] > 1) else {
            // (Shown again later: its world's light as it is then.)
            self.stale = true;
            return Ok(());
        };
        let which = world.flown.which();
        let numbers = &world.flown.moment.frame;
        let another = self.world.as_ref().is_none_or(|(w, _)| *w != which);
        if another || self.stale {
            // (Its ground's layers painted, their means known.)
            if numbers.u_groundOn < 0.5 || world.scene.painted().is_none() {
                self.world = None;
                return Ok(());
            }
            self.world = Some((which, numbers.clone()));
            self.season = world.flown.over.light.hour.season;
            (self.numbers, self.stale) = (self.numbers + 1, false);
            if another {
                (self.of, self.laid) = (None, [None, None]);
            }
        }
        let Some((_, numbers)) = &self.world else { return Ok(()) };
        let mut all = false;
        let looks = self.looked.is_none_or(|l| l.elapsed() > LOOKED);
        if looks {
            self.looked = Some(Instant::now());
            let now = ["draw/shaders", "world/rules", "ascended/shaders"].iter().filter_map(|d| newest(&root.join(d))).max();
            if self.seen != now || !(self.ground.there() || self.ground.waits() || self.ground.wrong.is_some()) {
                self.seen = now;
                self.ground.read(pool, root);
                all = true;
            }
        }
        self.ground.beat(card, pool, &world.scene);
        if looks || self.of != Some(self.look.kind) {
            let mut now = proposed::of(root, self.look.kind);
            // (Those there already kept as they are: their files are looked at by themselves.)
            if self.of == Some(self.look.kind) {
                for n in &mut now {
                    if let Some(k) = self.proposed.iter().position(|p| p.name == n.name) {
                        *n = self.proposed.swap_remove(k);
                    }
                }
            }
            (self.proposed, self.of) = (now, Some(self.look.kind));
        }
        for (laid, asked, files) in [(0, self.look.on, &kinds::THINGS[..]), (1, self.look.fell, &fallen::FALLEN[..])] {
            if self.laid[laid].as_ref().map(|t| t.0) != asked {
                self.laid[laid] = asked.map(|k| (k, proposed::thing(root, files[k].1)));
            }
        }
        let seed = world.flown.over.light.sky.seed;
        let mapped = &world.flown.over.place().mapped;
        let (facts, grows) = (&mapped.facts, mapped.map.kit.no_plants < 0.5);
        self.stone = kinds::stone(&facts.env, facts.seed);
        let stone = self.look.stone.unwrap_or(self.stone);
        for p in self.proposed.iter_mut().chain(self.laid.iter_mut().flatten().map(|t| &mut t.1)) {
            p.beat((card, pool, root), encoder, (&world.scene, numbers, seed, (stone, grows)), all)?;
        }
        let since = self.moved.map_or(1.0 / 60.0, |m| m.elapsed().as_secs_f64()).min(0.1);
        self.eye = self.eye.towards(self.look.eye, since);
        self.moved = (self.eye != self.look.eye).then(Instant::now);
        let look = Look { eye: self.eye, now: self.season, ..self.look };
        let shown: Vec<_> = self.shown().collect();
        let on = self.laid.each_ref().map(|t| t.as_ref().map_or(0, |t| t.1.times));
        let now = Drawn { look, size: [wide, high], on, parts: shown.iter().map(|s| (s.0.to_string(), s.2)).collect(), ground: self.ground.times, numbers: self.numbers };
        if !self.ground.there() {
            return Ok(());
        }
        if self.drawn.as_ref() == Some(&now) {
            return self.measure(card, pool, &world.scene);
        }
        let layers: Vec<Layers<'_>> = shown.iter().map(|s| s.1).collect();
        let same = self.picture.clone().filter(|p| [p.width(), p.height()] == now.size);
        let another = same.is_none();
        let picture = same.unwrap_or_else(|| sized(card, now.size));
        let seasoned = look.season.map(|k| fallen::seasoned(&world.flown.over.light.sky, numbers, k));
        let laid = self.laid.each_ref().map(|t| t.as_ref().and_then(|t| t.1.layers()).map(|l| l.0));
        self.ground.draw(card, encoder, (&world.scene, seasoned.as_deref().unwrap_or(numbers)), (&look, laid), (&picture.create_view(&Default::default()), now.size), &layers)?;
        (self.picture, self.drawn) = (Some(picture), Some(now));
        self.lent &= !another;
        Ok(())
    }
    /// The figures of what is shown, one a frame, once its picture is drawn.
    fn measure(&mut self, card: &Card, pool: &Pool, scene: &draw::scene::Scene) -> Result<(), String> {
        let (Some(d), Some((_, numbers)), true) = (&self.drawn, &self.world, self.measures) else { return Ok(()) };
        self.measured.retain(|m| d.parts.iter().any(|p| p.0 == m.0));
        for (name, times) in &d.parts {
            let k = self.measured.iter().position(|m| m.0 == *name).unwrap_or_else(|| {
                self.measured.push((name.clone(), figures::Measured::default()));
                self.measured.len() - 1
            });
            let p = self.proposed.iter().find(|p| p.name == *name);
            let (layers, texture) = p.map_or((None, scene.painted()), |p| (p.layers(), p.texture()));
            let of = (self.look.kind, *times, self.ground.times.wrapping_mul(1 << 16).wrapping_add(self.numbers));
            if !self.measured[k].1.beat((card, pool), (&self.ground, scene, numbers), layers, texture, of)? {
                break;
            }
        }
        Ok(())
    }
    /// Those there are, in the order they are shown.
    pub fn figures(&self) -> Vec<Option<figures::Figures>> {
        let of = |n: &String| self.measured.iter().find(|m| m.0 == *n).and_then(|m| m.1.figures);
        self.drawn.iter().flat_map(|d| &d.parts).map(|(n, _)| of(n)).collect()
    }
    /// Its picture lent to the painter, once it is another.
    pub fn lend(&mut self, painter: &mut draw::screens::Screens, device: &wgpu::Device) {
        if !self.lent && self.picture.is_some() {
            painter.lend(device, PICTURE, self.picture.as_ref(), false);
            self.lent = true;
        }
    }

    /// In the View: its picture, each part's name over it; the mouse turns it, slides it, brings it nearer.
    pub fn ui(&mut self, ui: &mut egui::Ui, r: Rect) {
        let ppp = ui.ctx().pixels_per_point();
        let px = |v: f32| (v * ppp).round().max(0.0) as u32;
        self.rect = Some([px(r.left()), px(r.top()), px(r.width()), px(r.height())]);
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, looks::GROUND);
        if self.lent && self.drawn.is_some() {
            p.image(egui::TextureId::User(PICTURE), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            let u = looks::UNIT;
            let names = self.parts();
            for (name, [x, _]) in names.iter().zip(split(px(r.width()), names.len())) {
                let words = if names.len() == 1 { format!("{}, {}", KINDS[self.look.kind].name, name.to_lowercase()) } else { name.clone() };
                // (At its foot: the world's seed is drawn over its top right corner.)
                let at = r.left_bottom() + vec2(x as f32 / ppp + u, -u);
                p.text(at + vec2(1.0, 1.0), Align2::LEFT_BOTTOM, &words, looks::titled(0.8), Color32::from_black_alpha(170));
                p.text(at, Align2::LEFT_BOTTOM, &words, looks::titled(0.8), looks::TEXT);
            }
        } else {
            let says = if self.ground.wrong.is_some() || self.wrong.is_some() { "IT COULD NOT BE MADE" } else { "MAKING THE GROUND…" };
            p.text(r.center(), Align2::CENTER_CENTER, says, looks::titled(0.9), looks::SECOND);
        }
        let held = ui.interact(r, ui.scope_id().with("a piece of ground"), Sense::click_and_drag());
        let by = held.drag_delta();
        let turns = f64::from(ppp);
        if held.dragged_by(egui::PointerButton::Primary) {
            self.look.eye.turned([f64::from(by.x) * turns, f64::from(by.y) * turns]);
        }
        if held.dragged_by(egui::PointerButton::Secondary) {
            self.look.eye.slid([f64::from(by.x / r.height()), f64::from(by.y / r.height())]);
        }
        let wheel = if held.hovered() { ui.input(|i| f64::from(i.smooth_scroll_delta.y)) } else { 0.0 };
        if wheel != 0.0 {
            self.look.eye.nearer((-0.002 * wheel).exp());
        }
    }
}

fn sized(card: &Card, [width, height]: [u32; 2]) -> wgpu::Texture {
    use wgpu::TextureUsages as U;
    card.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("a piece of ground"),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: draw::pictures::COLOUR,
        usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    })
}
