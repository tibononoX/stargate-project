//! Paints proposed for a rock (docs/plant-maker-plan/23-rocks-painted-better.md, T1), seen on the Nature Viewer's stones beside the game's own: each two
//! pictures (freshly broken, worn) painted by a file of the editor's, `ascended/textures/stones/<rock>/<letter>.wgsl`, laid after the ground's own layers in
//! a copy of them, and the stones' program made with ascended/shaders/faced.wgsl in it. Made again as a file is saved. Nothing of it is in the game: once
//! none is asked for, the view has its own program and its own layers again.
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use base::bytemuck::{self, Zeroable};
use base::jobs::{Asked, Need, Pool, State};
use desk::card::Card;
use draw::alone::{Alone, Painter, SHARED, layout};
use draw::programs::{Made, Texts};
use draw::scene::Scene;
use world::given::Frame;
use world::moment::LAYERS;

use super::cut::{Files, at_its_line, checked};

/// A rock painted anew: its folder; its paints, by their files' names; which of them has a brown rind, counted from 1 (its tone says where; 0: none); how it lies
/// in layers (0: in none; ascended/shaders/faced.wgsl).
pub struct Painted {
    pub folder: &'static str,
    pub letters: &'static [&'static str],
    rind: usize,
    beds: usize,
    /// It breaks in lumps, round all over, with no flat face.
    lumps: bool,
}
/// What grows on a stone, whatever its rock: its lichens, its moss, the pictures after its paints'.
const LIFE: [&str; 2] = ["lichen/a", "moss/a"];
impl Painted {
    /// Its paints' files, then those of what grows on it.
    pub fn files(&self, root: &Path) -> Vec<PathBuf> {
        let own = self.letters.iter().map(|l| format!("{}/{l}", self.folder));
        own.chain(LIFE.map(String::from)).map(|f| root.join("ascended/textures/stones").join(f).with_extension("wgsl")).collect()
    }
}
const fn painted_as(folder: &'static str, letters: &'static [&'static str], (rind, beds): (usize, usize)) -> Painted {
    Painted { folder, letters, rind, beds, lumps: false }
}
pub const ROCKS: [Painted; 9] = [
    painted_as("granite", &["a", "b", "c"], (0, 0)),
    painted_as("basalt", &["a", "b", "c"], (3, 0)),
    painted_as("sandstone", &["a", "b"], (0, 1)),
    painted_as("limestone", &["a", "b"], (0, 2)),
    painted_as("slate", &["a", "b"], (0, 3)),
    painted_as("quartz", &["a", "b"], (0, 0)),
    Painted { lumps: true, ..painted_as("scoria", &["a", "b", "c"], (0, 0)) },
    painted_as("gneiss", &["a", "b"], (0, 4)),
    Painted { lumps: true, ..painted_as("conglomerate", &["a", "b"], (0, 0)) },
];
/// How many pictures each paint has: freshly broken, worn.
const EACH: usize = 2;
/// How often the files are looked at.
const LOOK: Duration = Duration::from_millis(250);
/// The program the stones near are drawn by.
const STONES: &str = "stones";

/// What is asked: of which rock (its place in `ROCKS`), the first of the kinds shown (the game's own paint; the next ones each by one proposed), worn or broken;
/// its world's two mosses (`mossed::moss_of`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want {
    pub rock: usize,
    pub first: usize,
    pub worn: bool,
    pub moss: [i32; 2],
}
/// What it was last read for: so asked, the files as they were, over which of the scene's layers.
type For = (Want, Option<SystemTime>, wgpu::Texture);
/// The stones' two texts; each paint's.
struct Read {
    stones: [String; 2],
    paints: Vec<[String; 2]>,
}

#[derive(Default)]
pub struct Faced {
    want: Option<(PathBuf, Want)>,
    of: Option<For>,
    looked: Option<Instant>,
    reading: Option<Asked<Result<Read, String>>>,
    asked: Vec<Alone>,
    programs: Vec<wgpu::RenderPipeline>,
    /// What the stones wear now; whether they are drawn by their own program yet (a worn stone was seen laid as a broken one till it came).
    worn: Option<Want>,
    drawn: bool,
    /// What is wrong with a file as it was last saved: the stones are shown as they last were.
    pub wrong: Option<String>,
}

fn read(root: &Path, w: Want) -> Result<Read, String> {
    let rock = &ROCKS[w.rock];
    let (many, worn) = (rock.letters.len(), usize::from(w.worn));
    let told = [("FACED_FIRST_", w.first), ("FACED_MANY_", many), ("FACED_WORN_", worn), ("FACED_LAYER_", LAYERS), ("FACED_RIND_", rock.rind), ("FACED_BEDS_", rock.beds), ("FACED_LUMPS_", usize::from(rock.lumps))];
    let told: Vec<(&str, i32)> = told.iter().map(|(n, v)| (*n, *v as i32)).chain(["FACED_MAT_", "FACED_TUFTS_"].into_iter().zip(w.moss)).collect();
    let [corners, pixels] = Files::read(root)?.stones(&told)?;
    checked("the stones as proposed", &pixels)?;
    let paint = |file: PathBuf| {
        let text = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let [corners, pixels, _] = Files::read(root)?.paint(Some(&text))?;
        checked("a rock's paint", &pixels).map_err(|e| format!("{}: {}", file.display(), at_its_line(e)))?;
        Ok([corners.text, pixels.text])
    };
    Ok(Read { stones: [corners.text, pixels.text], paints: rock.files(root).into_iter().map(paint).collect::<Result<_, String>>()? })
}

impl Faced {
    /// What the page in front asks for; none, the game's own again.
    pub fn ask(&mut self, root: &Path, want: Option<Want>) {
        if self.want.as_ref().map(|w| w.1) != want {
            self.want = want.map(|w| (root.to_path_buf(), w));
            self.looked = None;
        }
    }
    /// The stones do not wear yet what is asked (a file that is wrong, they never will).
    pub fn waits(&self) -> bool {
        self.reading.is_some() || !self.asked.is_empty() || (self.wrong.is_none() && (self.worn != self.want.as_ref().map(|w| w.1) || (self.worn.is_some() && !self.drawn)))
    }
    /// A lost card met: made again on the new one.
    pub fn again(&mut self) {
        *self = Faced { want: self.want.take(), ..Faced::default() };
    }

    /// Each frame: what is asked read, made, painted and given to the scene; none, its own given back. `seed`: its world's.
    pub fn beat(&mut self, (card, pool): (&Card, &Pool), encoder: &mut wgpu::CommandEncoder, scene: &mut Scene, seed: u32) -> Result<(), String> {
        let Some((root, want)) = self.want.clone() else {
            if self.of.take().is_some() {
                *self = Faced::default();
                own_program(card, pool, scene);
                scene.ground_lent(&card.device, None)?;
            }
            return Ok(());
        };
        let Some(ground) = scene.painted().cloned() else { return Ok(()) };
        if self.looked.is_none_or(|t| t.elapsed() > LOOK) {
            self.looked = Some(Instant::now());
            let saved = [root.join("ascended/textures/stones"), root.join("ascended/shaders")].iter().filter_map(|d| desk::files::newest(d)).max();
            let now = (want, saved, ground.clone());
            if self.of.as_ref() != Some(&now) {
                self.of = Some(now);
                (self.asked, self.programs) = (Vec::new(), Vec::new());
                self.reading = Some(pool.ask(Need::UnderTheFeet, move |_| read(&root, want)));
            }
        }
        match self.reading.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => self.reading = None,
            Some(State::Done(Err(e))) => (self.reading, self.wrong) = (None, Some(e)),
            Some(State::Done(Ok(r))) => {
                (self.reading, self.wrong) = (None, None);
                let texts = Texts { corners: Some(r.stones[0].as_str().into()), pixels: Some(r.stones[1].as_str().into()), run: None };
                scene.programs.ask(&card.device, pool, &scene.trust, Some(&|name: &str| (name == STONES).then(|| texts.clone())));
                let none = layout(&card.device, "nothing", &[]);
                let one = |[corners, pixels]: &[String; 2]| {
                    let p = Painter { name: "a rock's paint", corners, pixels, own: [].into() };
                    Alone::asked(&card.device, pool, &scene.trust, (&scene.programs.shared, &none), p)
                };
                self.asked = r.paints.iter().map(one).collect();
            }
        }
        self.drawn = !scene.programs.waiting();
        // (In their order: the next is taken once the one before has come.)
        while let Some(a) = self.asked.first_mut() {
            match a.take() {
                State::Waiting => return Ok(()),
                State::Done(Ok(p)) => self.programs.push(p),
                State::Done(Err(e)) => return self.stopped(e),
                State::Failed => return self.stopped("its compiler gave up".into()),
            }
            self.asked.remove(0);
        }
        if self.programs.len() == ROCKS[want.rock].letters.len() + LIFE.len() {
            let to = painted(card, encoder, (scene, &ground, seed), &std::mem::take(&mut self.programs))?;
            scene.ground_lent(&card.device, Some(&to))?;
            self.worn = Some(want);
        }
        Ok(())
    }
    fn stopped(&mut self, why: String) -> Result<(), String> {
        (self.asked, self.programs, self.wrong) = (Vec::new(), Vec::new(), Some(why));
        Ok(())
    }
}

/// The stones' program as it was built, asked for again.
fn own_program(card: &Card, pool: &Pool, scene: &mut Scene) {
    let built = scene.programs.slots.iter().find(|s| s.program.name == STONES).map(|s| s.program);
    let texts = built.map(|p| Texts { corners: p.corners.map(Into::into), pixels: p.pixels.map(Into::into), run: None });
    scene.programs.ask(&card.device, pool, &scene.trust, Some(&|name: &str| texts.clone().filter(|_| name == STONES)));
}

/// The ground's layers copied, each paint's pictures painted after them by its own program, their half sizes by the game's.
fn painted(card: &Card, encoder: &mut wgpu::CommandEncoder, (scene, from, seed): (&Scene, &wgpu::Texture, u32), paints: &[wgpu::RenderPipeline]) -> Result<wgpu::Texture, String> {
    use wgpu::{BufferUsages as B, TextureUsages as U, TextureViewDimension as D};
    let Some(Made::Draws(halve)) = scene.programs.get("halve", None) else { return Err("the game's half sizes are not made yet".into()) };
    let (sizes, size) = (from.mip_level_count(), from.size());
    let to = card.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("the ground's layers, then a rock's"),
        size: wgpu::Extent3d { depth_or_array_layers: size.depth_or_array_layers + (EACH * paints.len()) as u32, ..size },
        mip_level_count: sizes,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: from.format(),
        usage: U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    for mip_level in 0..sizes {
        let all = |texture| wgpu::TexelCopyTextureInfo { texture, mip_level, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All };
        let side = (size.width >> mip_level).max(1);
        encoder.copy_texture_to_texture(all(from), all(&to), wgpu::Extent3d { width: side, height: side, ..size });
    }
    let none = card.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout(&card.device, "nothing", &[]), entries: &[] });
    for (k, program) in (0..EACH * paints.len()).map(|k| (k, &paints[k / EACH])) {
        let mut frame = Box::new(Frame::zeroed());
        // (The game's half sizes read the layer of a kind's number and its face's: these stand after the ground's kinds.)
        let layer = size.depth_or_array_layers as usize + k;
        (frame.u_paint_seed, frame.u_paint_material, frame.u_paint_variant) = (seed.wrapping_add((k / EACH) as u32), (layer / 2) as i32, (layer % 2) as i32);
        let told = card.device.create_buffer(&wgpu::BufferDescriptor { label: Some("a rock's paint's"), size: size_of::<Frame>() as u64, usage: B::UNIFORM | B::COPY_DST, mapped_at_creation: false });
        card.queue.write_buffer(&told, 0, bytemuck::bytes_of(&*frame));
        let shared = scene.programs.shared.iter().zip(SHARED).map(|(l, binds)| scene.lent(&card.device, ("a rock's paint's", l, binds), &[("fr", &told)], &[]));
        let shared: Vec<wgpu::BindGroup> = shared.collect::<Result<_, _>>()?;
        let one = |mip, dimension, base_array_layer, array_layer_count| {
            to.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dimension), base_mip_level: mip, mip_level_count: Some(1), base_array_layer, array_layer_count, ..Default::default() })
        };
        for mip in 0..sizes {
            let into = one(mip, D::D2, layer as u32, Some(1));
            let own = if mip == 0 { none.clone() } else { halved(card, scene, &one(mip - 1, D::D2Array, 0, None))? };
            let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
            let colours = [Some(wgpu::RenderPassColorAttachment { view: &into, depth_slice: None, resolve_target: None, ops })];
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a rock's paint"), color_attachments: &colours, ..Default::default() });
            p.set_pipeline(if mip == 0 { program } else { halve });
            for (g, group) in shared.iter().chain([&own]).enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            p.draw(0..3, 0..1);
        }
    }
    Ok(to)
}
/// What a half size is read from: the size before it.
fn halved(card: &Card, scene: &Scene, finer: &wgpu::TextureView) -> Result<wgpu::BindGroup, String> {
    scene.lent(&card.device, ("a rock's half size", &scene.programs.own["halve"], &scene.programs.binds["halve"]), &[], &[("u_ground", finer)])
}
