use base::bytemuck;
use packet::Stood;

use crate::bound::made;
use crate::list::{Deep, FRAME, Into, Pass, Res, When, life};
use crate::pictures::KINDS;
use crate::programs::Made;
use crate::scene::Scene;
use crate::smooth::Smooth;
use crate::times::Times;

/// What the coarsest pieces are marked by besides.
const COARSE: u32 = 0x80;
/// What the gate marks its own by: no land's mark (their lowest bit is 1), nor what else stands there (0).
const OF_THE_GATE: u32 = 2;
/// The person's own: the place behind the gate's water is laid round him, a little of it over him (`through.rs`).
pub(crate) const OF_HIM: u32 = 64;

/// Which of the land's pieces: the near ones are drawn by a program of their own where an edge crosses.
#[derive(Clone, Copy, PartialEq)]
enum Pieces {
    Fine,
    Coarse,
}

/// Who is told which pass is being drawn, for a report of a fault: nobody, unless one is given.
#[derive(Clone, Default)]
pub struct Marks(pub Option<std::sync::Arc<base::report::Black>>);
impl Marks {
    fn at(&self, pass: Option<usize>) {
        if let Some(b) = &self.0 {
            b.pass(pass);
        }
    }
}

/// How the eye sees for a frame, before it is seen a hair aside: the pieces' way, the sky's (and the sky's own pass's, over a whole world), and where it stands.
#[derive(Clone, Copy)]
pub(crate) struct Standing {
    pub see: [f32; 16],
    pub way: [f32; 12],
    pub sky: Option<[f32; 12]>,
    pub stood: Option<Stood>,
    /// The wind's clock, s.
    pub clock: f32,
    /// How much light one of the eye's units is, cd/m² (`u_adapted`).
    pub open: f32,
}
/// The paint of the walls of rock, kept from frame to frame in two pictures that take turns (`pass/walls.wgsl`): which of them is drawn into, and whether the other was at the last frame.
#[derive(Clone, Copy, Default)]
pub(crate) struct Walls {
    pub turned: bool,
    pub laid: bool,
}
/// How its edges are smoothed, and from where its last frame was drawn; what its last pass lays round what shines.
#[derive(Default)]
pub struct Aside {
    pub smooth: Smooth,
    /// The glow round what is brighter than the screen can show; none for one drawn beside.
    pub(crate) glow: Option<crate::glow::Glow>,
    pub(crate) standing: Option<Standing>,
    pub(crate) walls: Walls,
    /// Whether anything was told of a gate's water a frame ago (`through.rs`).
    pub(crate) through: bool,
    /// The sun's maps another scene had, till its own take them (`suns.rs`).
    pub(crate) suns_left: Option<crate::suns::Left>,
}

impl Scene {
    /// How its edges are smoothed: changed between two frames.
    pub fn smoothing(&mut self) -> &mut Smooth {
        &mut self.aside.smooth
    }
    /// This frame seen a hair aside from the last (`smooth`): the eye's ways told again so, the land's and the sky's alike, and its smoothing told where
    /// the last frame stood.
    /// By how much of the window's half width and height the frame to come is seen aside, its edges smoothed over several frames (none: they
    /// are not): what draws by a view of its own shifts it so (`packet::eye::shifted`).
    pub fn shaken(&self) -> [f32; 2] {
        if self.aside.standing.and_then(|s| s.stood).is_none() {
            return [0.0; 2];
        }
        self.aside.smooth.ahead(self.pictures.size, self.pictures.sizes().points())
    }
    fn aside(&mut self, queue: &crate::writes::Queue) {
        let Some(s) = self.aside.standing else { return };
        self.aside.smooth.clock = s.clock;
        self.aside.smooth.open = s.open;
        self.aside.smooth.points = self.pictures.sizes().points();
        let (by, mut block) = self.aside.smooth.step(s.stood, self.pictures.size);
        block.walls = (1.0 + self.aside.smooth.turn(9) as f32) * if self.aside.walls.laid { 1.0 } else { -1.0 };
        let (mut see, mut way) = (s.see, s.way);
        packet::eye::shifted(&mut see, &mut way, by);
        let at = core::mem::offset_of!(made::Frame, u_way) as u64;
        queue.put(&self.draws, 0, bytemuck::bytes_of(&see));
        for (name, data) in [("fr", bytemuck::bytes_of(&way)), ("smoothing", bytemuck::bytes_of(&block))] {
            if let Some(b) = self.data.buffers.get(name) {
                queue.put(b, if name == "fr" { at } else { 0 }, data);
            }
        }
        self.clouds_turned(queue);
        if let Some(b) = self.data.buffers.get("fr") {
            let grain = core::mem::offset_of!(made::Frame, u_light) as u64 + 4;
            queue.put(b, grain, bytemuck::bytes_of(&self.aside.smooth.grain()));
        }
        if let (Some(w), Some(mut sky)) = (&self.whole, s.sky) {
            packet::eye::shifted(&mut see, &mut sky, by);
            queue.put(&w.sky, at, bytemuck::bytes_of(&sky));
            // (By how much, for its stars, which stay: made/pass_sky.wgsl.)
            queue.put(&w.sky, core::mem::offset_of!(made::Frame, u_light) as u64, bytemuck::bytes_of(&by));
        }
    }
    /// Whether a pass is drawn in its next frame, onto a screen or not.
    fn passes(&self, screen: bool, k: usize) -> bool {
        let lane = if self.beside_only { 2 } else { usize::from(!screen) };
        let now = match FRAME[k].when {
            When::Climbing => self.climbed && self.given.kind != "airless",
            When::Clouded => self.clouds.drawn(),
            When::Marched => self.clouds.marched() && !self.beside_only,
            When::Dotted => self.dots_told() > 0,
            When::Watered => !self.watered.is_empty() && !self.beside_only,
            When::Hollowed => self.caves.drawn(),
            When::Smaller => self.pictures.sizes().smaller(),
            When::Always | When::Shown => match FRAME[k].name {
                "walls" => !self.trust.rock_anew,
                // (Kept for the next frame where that one goes on with it: each frame smoothed alone, nothing read it.)
                "keep" => self.aside.smooth.edges == crate::smooth::Edges::Frames,
                _ => true,
            },
        };
        self.runs[lane][k] && now && (!self.covered || FRAME[k].when == When::Shown)
    }
    /// How many far trees it sees as dots: none till they have their pictures, and with them room for what each is told (`dotted.rs`).
    fn dots_told(&self) -> u32 {
        if self.pictured.is_some() { self.trees.told() } else { 0 }
    }
    /// Whether it lacks a program its next frame is drawn with: `draw` would draw nothing of it.
    pub fn lacks(&self, screen: bool) -> bool {
        (0..FRAME.len()).any(|k| self.passes(screen, k) && !self.programs.ready(&FRAME[k]))
    }
    /// One frame, onto a screen if there is one. False: it lacks a program still, and nothing was drawn.
    pub fn draw(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, screen: Option<&wgpu::TextureView>, mut times: Option<&mut Times>) -> bool {
        if self.lacks(screen.is_some()) {
            return false;
        }
        self.aside(queue);
        let laid = FRAME.iter().position(|p| p.name == "walls").is_some_and(|k| self.passes(screen.is_some(), k));
        if let Some(waves) = &mut self.waves {
            waves.beat(encoder, (&self.programs, &self.groups), times.as_deref_mut());
        }
        // (The jumper's hologram's own picture first, if it was told: the HUD's pass lays it.)
        self.holo_drawn(encoder, times.as_deref_mut());
        self.solids_drawn(encoder, times.as_deref_mut());
        self.cutaway_drawn(encoder, times.as_deref_mut());
        for (k, pass) in FRAME.iter().enumerate() {
            if !self.passes(screen.is_some(), k) {
                continue;
            }
            self.marks.at(Some(k));
            if pass.when == When::Shown {
                self.trip_whitened(encoder);
            }
            // (The grass's tufts' numbers first, before anything is drawn of them.)
            if pass.name == "things" {
                times.iter().for_each(|t| t.laps.begin(encoder));
                self.grass.work(encoder, &self.programs, &self.groups);
                self.meadow.work(encoder, &self.programs, &self.groups);
                times.iter().for_each(|t| t.laps.lap(encoder, "the grass's numbers"));
            }
            // (What is scattered round what is brighter than the screen can show, just before the light is given to it.)
            if let Some(g) = self.aside.glow.as_ref().filter(|_| pass.name == "tone") {
                g.draw(encoder, &self.programs, &self.groups, times.as_deref_mut());
            }
            match pass.into {
                // (Nothing of the land to list: the place behind the gate's water is all there is.)
                Into::Lists(_) if self.through.alone => {}
                Into::Lists(_) => self.lists(encoder, pass, times.as_deref_mut()),
                Into::Colours { .. } => self.colours(encoder, k, pass, screen, times.as_deref_mut()),
                Into::Copied(from, to) => self.copied(encoder, from, to),
            }
            if let Some(waves) = self.waves.as_mut().filter(|_| pass.name == "beds") {
                waves.ran.from_above();
            }
            if let Some(c) = &mut self.cuts {
                c.passed(encoder);
            }
        }
        // (No screen: the tunnel's white over the view's picture, as the screen's pass lays it.)
        if screen.is_none() {
            self.trip_whitened(encoder);
        }
        self.sun_seen.copy(encoder);
        self.climbed = false;
        self.aside.walls = Walls { turned: self.aside.walls.turned != laid, laid };
        self.marks.at(None);
        if let Some(t) = times {
            t.end(encoder);
        }
        true
    }

    fn copied(&self, encoder: &mut wgpu::CommandEncoder, from: Res, to: Res) {
        if let (Some(from), Some(to)) = (self.pictures.view(from), self.pictures.view(to)) {
            encoder.copy_texture_to_texture(from.texture().as_image_copy(), to.texture().as_image_copy(), to.texture().size());
        }
    }
    fn lists(&self, encoder: &mut wgpu::CommandEncoder, pass: &Pass, times: Option<&mut Times>) {
        let drawn = &self.pictures.lists[&Res::Drawn];
        encoder.copy_buffer_to_buffer(&self.pictures.fresh, 0, drawn, 0, drawn.size());
        let mut p = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some(pass.name), timestamp_writes: times.map(|t| t.computing(pass.name)) });
        for (g, group) in self.groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, group, &[]);
        }
        for base in pass.programs {
            if let (Some(Made::Runs(by)), Some((own, _))) = (self.programs.get(base, None), self.groups.own.get(base)) {
                p.set_pipeline(by);
                p.set_bind_group(3, own, &[]);
                p.dispatch_workgroups(self.pictures.size[0].div_ceil(8), self.pictures.size[1].div_ceil(8), 1);
            }
        }
    }

    fn view<'a>(&'a self, r: Res, screen: Option<&'a wgpu::TextureView>) -> Option<&'a wgpu::TextureView> {
        match r {
            Res::Screen => screen,
            _ => self.pictures.view(r),
        }
    }

    fn colours(&self, encoder: &mut wgpu::CommandEncoder, k: usize, pass: &Pass, screen: Option<&wgpu::TextureView>, times: Option<&mut Times>) {
        let Into::Colours { colours, depth, one } = pass.into else { return };
        // (What nobody reads after this pass is not kept.)
        let kept = |r: Res| {
            if life(FRAME, r).is_some_and(|(_, last)| last > k) || matches!(r, Res::Screen | Res::FarAir | Res::History) { wgpu::StoreOp::Store } else { wgpu::StoreOp::Discard }
        };
        let onto = |view, new: bool, r| wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: one.and_then(|r| self.view(r, screen)),
            ops: wgpu::Operations { load: if new { wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT) } else { wgpu::LoadOp::Load }, store: kept(r) },
        };
        let mut into: [Option<wgpu::RenderPassColorAttachment<'_>>; 8] = [const { None }; 8];
        let mut n = 0;
        for (r, new) in colours {
            let layers: &[wgpu::TextureView] = match r {
                Res::Packed => &self.pictures.layers,
                Res::Walls => &self.pictures.walls[usize::from(self.aside.walls.turned)].1,
                Res::FarAir => &self.data.airs,
                Res::Dotted => &self.data.dotted,
                Res::Beds => self.waves.as_ref().map_or(&[][..], |w| std::slice::from_ref(&w.tops.beds)),
                _ => &[],
            };
            if !layers.is_empty() {
                for layer in layers {
                    into[n] = Some(onto(layer, *new, *r));
                    n += 1;
                }
            } else if let Some(view) = self.view(*r, screen) {
                into[n] = Some(onto(view, *new, *r));
                n += 1;
            }
        }
        let deep = depth
            .and_then(|(r, d)| Some(wgpu::RenderPassDepthStencilAttachment { view: self.view(r, screen)?, depth_ops: depth_ops(d, kept(r)), stencil_ops: marks_ops(d, kept(r)).filter(|_| r != Res::Topped) }));
        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some(pass.name),
            color_attachments: &into[..n],
            depth_stencil_attachment: deep,
            timestamp_writes: times.map(|t| t.drawing(pass.name)),
            occlusion_query_set: if pass.name == "through" { self.sun_seen.counting() } else { None },
            multiview_mask: None,
        });
        for (g, group) in self.groups.shared.iter().enumerate() {
            p.set_bind_group(g as u32, group, &[]);
        }
        if let Some(sky) = self.groups.sky.as_ref().filter(|_| pass.name == "sky") {
            p.set_bind_group(0, sky, &[]);
        }
        // (One drawn beside another's: only where it shows. The view is kept upside down till it is shown, `show.wgsl`: its rows from the window's
        // foot. The air's picture is no part of the window, nor is what the far trees are told.)
        if let Some([left, top, wide, tall]) = self.part.filter(|_| self.beside_only && !matches!(pass.when, When::Climbing | When::Dotted)) {
            // (Of a picture smaller than the window, what holds the same part of it.)
            let by = 1 << colours.first().and_then(|(r, _)| crate::pictures::made(*r)).map_or(0, |m| m.halved);
            let (low, [right, end]) = (self.pictures.size[1] - top - tall, [left + wide, self.pictures.size[1] - top].map(|v| v.div_ceil(by)));
            p.set_scissor_rect(left / by, low / by, right - left / by, end - low / by);
        }
        // (A layer hidden draws nothing: its pass is begun and ended all the same.)
        for base in pass.programs.iter().filter(|b| !self.hidden.hides(b) && self.through.draws(b)) {
            self.drawn(&mut p, base);
        }
    }

    /// The ships there are. (In the gate's water, the one he is in is marked as he is; past it, none of the others is seen.)
    fn ships_drawn(&self, p: &mut wgpu::RenderPass<'_>, base: &'static str) {
        for s in core::iter::once(&self.ship).chain(&self.moored).filter(|s| s.goes_with_him() || !self.through.alone) {
            p.set_stencil_reference(if self.through.aboard && s.goes_with_him() { OF_HIM } else { 0 });
            s.draw(p, base);
        }
    }
    /// The land's shape; or what of it stands behind a cave's mouth, once more (`caves.rs`).
    fn land_drawn(&self, p: &mut wgpu::RenderPass<'_>, base: &str) {
        if base == "cavePack" {
            return self.pieces(p, base, crate::caves::AGAIN, Pieces::Fine);
        }
        self.pieces(p, base, 1, Pieces::Fine);
        self.pieces(p, base, 1 | COARSE, Pieces::Coarse);
    }
    fn drawn(&self, p: &mut wgpu::RenderPass<'_>, base: &'static str) {
        match base {
            "pack" | "cavePack" => self.land_drawn(p, base),
            "bed" | "water" | "water_early" | "water_laid" => self.water_drawn(p, base),
            "coarse" if self.given.fine == self.given.all => {}
            "mark" | "colour" => {
                for kind in 0..KINDS {
                    let Some(of_tiles) = self.with(p, base, Some(kind)) else { continue };
                    p.set_stencil_reference(1 | (kind + 1) << 2);
                    if of_tiles && base == "mark" {
                        p.draw_indirect(&self.pictures.lists[&Res::Drawn], 16 * u64::from(kind));
                    } else {
                        p.draw(0..3, 0..1);
                    }
                }
            }
            "walls" | "wallsKept" if self.with(p, base, None).is_some() => {
                p.set_stencil_reference(1);
                p.draw_indirect(&self.pictures.lists[&Res::Drawn], 16 * u64::from(KINDS));
            }
            "walls" | "wallsKept" => {}
            "trees" | "trees_early" | "afar" => match self.with(p, base, None) {
                Some(_) if base == "afar" => self.trees.draw_far(p),
                Some(_) => self.trees.draw(p),
                None => {}
            },
            "stones" | "sown" | "sown_early" => {
                if self.with(p, base, None).is_some() {
                    self.things.draw(p, crate::strewn::Drawn::of(base));
                }
            }
            // (Under the plants near, once the pictures their cover is read from are made.)
            "under" if self.specks.is_some() && self.with(p, base, None).is_some() => {
                p.set_stencil_reference(1);
                self.things.draw_under(p);
            }
            "gate" | "gate_early" if self.with(p, base, None).is_some() => {
                p.set_stencil_reference(OF_THE_GATE);
                self.gate.draw(p);
            }
            "dhd" | "dhd_early" | "person" | "ship" | "ship_early" | "shipGlass" | "shipGlow" => match self.with(p, base, None) {
                Some(_) if matches!(base, "dhd" | "dhd_early") => self.dhd.draw(p),
                Some(_) if base == "person" => self.person.draw(p),
                Some(_) => self.ships_drawn(p, base),
                None => {}
            },
            "sheet" | "sheetdeep" => {
                if self.with(p, base, None).is_some() {
                    self.horizon.draw(p, base == "sheetdeep");
                }
            }
            "lay" => {
                if self.with(p, base, None).is_some() {
                    self.kawoosh.draw(p);
                }
            }
            "gateLines" if self.with(p, base, None).is_some() => {
                p.set_stencil_reference(0);
                self.gate.cut(p);
            }
            "cave" | "caveLid" | "caveHole" if self.caves.drawn() && self.with(p, base, None).is_some() => self.caves.draw(p, base),
            "cards" | "blades" => match self.with(p, base, None) {
                Some(_) if base == "cards" => self.meadow.draw(p, &self.data),
                Some(_) => self.grass.draw(p, &self.data),
                None => {}
            },
            "sownFar" | "stoneFar" => {
                if self.with(p, base, None).is_some() {
                    self.far_by(base).draw(p);
                }
            }
            "dots" | "dotted" => match self.with(p, base, None) {
                Some(_) if base == "dotted" => self.trees.tell_dots(p),
                Some(_) => p.draw(0..4, 0..self.dots_told()),
                None => {}
            },
            "sunseen" if self.sun_seen.counting().is_some() && self.with(p, base, None).is_some() => self.sun_seen.draw(p),
            "over" if !self.northern => {}
            "rays" if !self.sun_laid => {}
            "onland" if !self.onland.drawn() => {}
            "outlined" if !self.outlined.drawn() => {}
            "sped" if self.sped.drawn() && self.with(p, base, None).is_some() => self.sped.draw(p),
            "hud" if self.hud.drawn() && self.with(p, base, None).is_some() => self.hud.draw(p),
            "sunseen" | "sped" | "hud" | "gate" | "gate_early" | "gateLines" | "under" | "cave" | "caveLid" | "caveHole" => {}
            _ => {
                if self.with(p, base, None).is_some() {
                    p.set_stencil_reference(match base {
                        "classify" => 2,
                        "coarse" => COARSE,
                        "beyond" | "beyondHim" => OF_HIM,
                        _ => 1,
                    });
                    p.draw(0..if matches!(base, "sky" | "others" | "over" | "clouds" | "cloudCast" | "cloudMarch" | "cloudKept" | "imprint") { 4 } else { 3 }, 0..1);
                }
            }
        }
    }

    /// The things far off a program draws, by their pictures.
    fn far_by(&self, base: &str) -> &crate::specks::Tiles {
        match base {
            "sownFar" => &self.sown_far,
            _ => &self.stone_far,
        }
    }
    /// Its program and its own group set.
    pub(crate) fn with(&self, p: &mut wgpu::RenderPass<'_>, base: &str, tile: Option<u32>) -> Option<bool> {
        let Some(Made::Draws(by)) = self.programs.get(base, tile) else { return None };
        let turned = self.groups.turned.get(base).filter(|_| self.aside.walls.turned);
        let (own, draw) = turned.or(self.groups.own.get(base))?;
        p.set_pipeline(by);
        p.set_bind_group(3, own, if *draw { &[0] } else { &[] });
        Some(tile.is_some())
    }

    fn pieces(&self, p: &mut wgpu::RenderPass<'_>, base: &str, mark: u32, which: Pieces) {
        let these = match which {
            Pieces::Fine => 0..self.given.fine,
            Pieces::Coarse => self.given.fine..self.given.all,
        };
        let [w, h] = self.pictures.size;
        if these.is_empty() || self.with(p, base, None).is_none() {
            return;
        }
        p.set_stencil_reference(mark);
        p.set_viewport(0.0, 0.0, w as f32, h as f32, 0.0, 1.0);
        p.set_vertex_buffer(0, self.data.grid.slice(..));
        p.set_vertex_buffer(1, self.data.pieces.slice(..));
        p.set_index_buffer(self.data.index.slice(..), wgpu::IndexFormat::Uint16);
        p.draw_indexed(0..(self.given.index.len() / 2) as u32, 0, these.clone());
        if self.given.hung {
            p.set_index_buffer(self.data.walls.slice(..), wgpu::IndexFormat::Uint16);
            p.draw_indexed(0..(self.data.walls.size() / 2) as u32, 0, these);
        }
    }
}

/// What a program writes of the picture: its fourth channel, how fast what sways goes and what goes with the jumper (`swift.wgsl`), is the swaying
/// programs', the jumper's, the person's and the land's, which clears what was said; every other leaves it as it is.
pub fn kept_swift(base: &str, colours: &[(Res, bool)], mut targets: Vec<Option<wgpu::ColorTargetState>>) -> Vec<Option<wgpu::ColorTargetState>> {
    if colours.iter().any(|(r, _)| *r == Res::Colour) && !matches!(base, "colour" | "trees" | "sown" | "ship" | "person") {
        targets.iter_mut().flatten().for_each(|t| t.write_mask &= wgpu::ColorWrites::COLOR);
    }
    targets
}

fn depth_ops(d: Deep, store: wgpu::StoreOp) -> Option<wgpu::Operations<f32>> {
    match d {
        Deep::New => Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store }),
        Deep::On => Some(wgpu::Operations { load: wgpu::LoadOp::Load, store }),
        Deep::Marks | Deep::Read => None,
    }
}
fn marks_ops(d: Deep, store: wgpu::StoreOp) -> Option<wgpu::Operations<u32>> {
    match d {
        Deep::New => Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store }),
        Deep::On | Deep::Marks => Some(wgpu::Operations { load: wgpu::LoadOp::Load, store }),
        Deep::Read => None,
    }
}
