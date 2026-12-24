//! Propositions (docs/ascended-editor-plan/09-the-texture-viewer.md): a kind painted by another rule than the game's, from a file of the editor's,
//! `ascended/textures/<kind>/<letter>.wgsl`, whose `painted` takes the place of the game's for that kind's two layers. Painted again as the file is saved;
//! nothing of it is in the game nor in a player's build.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::SystemTime;

use base::bytemuck::{self, Zeroable};
use base::jobs::{Asked, Need, Pool, State};
use base::num::V4;
use desk::card::Card;
use draw::alone::{Alone, Painter, SHARED, layout};
use draw::programs::Made;
use draw::scene::Scene;
use world::given::Frame;
use world::moment::LAYERS;

use super::cut::{Files, at_its_line, checked};
use super::kinds::KINDS;
use super::laid::Layers;

const ROW: u64 = wgpu::COPY_BYTES_PER_ROW_ALIGNMENT as u64;

pub struct Proposed {
    /// `A`, as its file is named.
    pub name: String,
    /// The game's kind whose two layers it is painted in.
    kind: usize,
    file: PathBuf,
    seen: Option<SystemTime>,
    reading: Option<Asked<Result<([String; 2], u8), String>>>,
    asked: Option<Alone>,
    program: Option<wgpu::RenderPipeline>,
    painted: Option<Painted>,
    /// The stone it was painted of (`kinds::STONES`), on a world where things grow or not: painted again of another.
    of: Option<(usize, bool)>,
    /// It is no kind but a sheet of what is laid on one.
    things: bool,
    /// By which of `SCALES` its colours are read of its tone, from 1 (`ascended/shaders/scale.wgsl`), as its file asks by its line; 0: as the game has them.
    scaled: u8,
    /// What is wrong with its file as it was last saved: it is shown as it last was.
    pub wrong: Option<String>,
    /// How often it was painted: what shows it is drawn again.
    pub times: u32,
}
/// What a file says for its colours to be read by a scale of its tone: hollows darker and warmer, tops paler, its stones the colour of the world's stone.
/// The others are an ice's alone (`frozen_`): one seen into; one with dust on it; a frozen lake's, seen into too.
const SCALES: [&str; 4] = ["// Its colours by the scale.", "// Its colours by the scale, seen into.", "// Its colours by the scale, dusty.", "// Its colours by the scale, in plates."];
/// Its layers, the others the game's; their means, its own two read back once they are there.
struct Painted {
    texture: wgpu::Texture,
    view: wgpu::TextureView,
    means: [V4<f32>; LAYERS],
    back: Option<Back>,
}
/// Its two means on their way: copied by the frame being made, asked for once that is sent, there.
struct Back {
    buffer: wgpu::Buffer,
    coming: Option<Arc<AtomicBool>>,
}

/// The propositions a kind has, by their files' names.
pub fn of(root: &Path, kind: usize) -> Vec<Proposed> {
    let folder = root.join("ascended/textures").join(KINDS[kind].folder);
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "wgsl")).collect();
    files.sort();
    files.into_iter().map(|f| Proposed::at(KINDS[kind].paints, f)).collect()
}
/// What is laid on a kind (`kinds::THINGS`, `fallen::FALLEN`: its file): painted as one is, in the place of the first kind's two layers, where it is read.
pub fn thing(root: &Path, file: &str) -> Proposed {
    Proposed { things: true, ..Proposed::at(0, root.join("ascended/textures/on").join(file).with_extension("wgsl")) }
}

fn read(root: &Path, file: &Path, things: bool) -> Result<([String; 2], u8), String> {
    let text = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let files = Files::read(root)?;
    let [corners, pixels, _] = if things { files.paint_things(&text)? } else { files.paint(Some(&text))? };
    checked("a proposition", &pixels)?;
    let scale = SCALES.iter().zip(1..).find(|(s, _)| text.lines().any(|l| l.trim() == **s)).map_or(0, |(_, k)| k);
    Ok(([corners.text, pixels.text], scale))
}

impl Proposed {
    pub fn at(kind: usize, file: PathBuf) -> Proposed {
        let name = file.file_stem().map(|n| n.to_string_lossy().to_uppercase()).unwrap_or_default();
        Proposed { name, kind, file, seen: None, reading: None, asked: None, program: None, painted: None, of: None, things: false, scaled: 0, wrong: None, times: 0 }
    }
    pub fn file(&self) -> &Path {
        &self.file
    }
    pub fn waits(&self) -> bool {
        self.reading.is_some() || self.asked.is_some() || self.painted.as_ref().is_some_and(|p| p.back.is_some())
    }
    /// Its layers, once their means are known.
    pub fn layers(&self) -> Layers<'_> {
        self.painted.as_ref().filter(|p| p.back.is_none()).map(|p| (&p.view, p.means, self.scaled))
    }

    pub fn texture(&self) -> Option<&wgpu::Texture> {
        self.painted.as_ref().map(|p| &p.texture)
    }

    /// Its file looked at, read again if it was saved (`all`: whatever it was made of was); what came of it painted. `seed`: its world's; `of`: its stone, and whether things grow there.
    pub fn beat(&mut self, (card, pool, root): (&Card, &Pool, &Path), encoder: &mut wgpu::CommandEncoder, (scene, world, seed, of): (&Scene, &Frame, u32, (usize, bool)), all: bool) -> Result<(), String> {
        let saved = std::fs::metadata(&self.file).and_then(|m| m.modified()).ok();
        if all || saved != self.seen {
            self.seen = saved;
            let (root, file, things) = (root.to_path_buf(), self.file.clone(), self.things);
            self.reading = Some(pool.ask(Need::UnderTheFeet, move |_| read(&root, &file, things)));
        }
        match self.reading.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => self.reading = None,
            Some(State::Done(Err(e))) => (self.reading, self.wrong) = (None, Some(at_its_line(e))),
            Some(State::Done(Ok(([corners, pixels], scaled)))) => {
                (self.reading, self.scaled) = (None, scaled);
                let p = Painter { name: "a proposition", corners: &corners, pixels: &pixels, own: Arc::from([]) };
                let none = layout(&card.device, "nothing", &[]);
                self.asked = Some(Alone::asked(&card.device, pool, &scene.trust, (&scene.programs.shared, &none), p));
            }
        }
        match self.asked.as_mut().map(Alone::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => (self.asked, self.wrong) = (None, Some("its compiler gave up".into())),
            Some(State::Done(Err(e))) => (self.asked, self.wrong) = (None, Some(at_its_line(e))),
            Some(State::Done(Ok(p))) => (self.asked, self.program, self.of, self.wrong) = (None, Some(p), None, None),
        }
        // (What an earlier frame copied is asked for before this one copies anew.)
        self.back();
        if let Some(program) = self.program.as_ref().filter(|_| self.of != Some(of)) {
            self.painted = Some(paint(card, encoder, (scene, world, seed), program, (self.kind, of))?);
            self.of = Some(of);
        }
        Ok(())
    }
    /// Its two means, once the card has them.
    fn back(&mut self) {
        let Some(p) = &mut self.painted else { return };
        let Some(b) = &mut p.back else { return };
        let Some(here) = &b.coming else {
            let here = Arc::<AtomicBool>::default();
            b.coming = Some(here.clone());
            b.buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| here.store(r.is_ok(), Relaxed));
            return;
        };
        if !here.load(Relaxed) {
            return;
        }
        if let Ok(data) = b.buffer.slice(..).get_mapped_range() {
            for v in 0..2 {
                p.means[2 * self.kind + v] = V4::from(core::array::from_fn(|c| f32::from(data[v * ROW as usize + c]) / 255.0));
            }
        }
        p.back = None;
        self.times += 1;
    }
}

/// The game's layers copied, this kind's two painted over by its own program, their half sizes by the game's.
fn paint(card: &Card, encoder: &mut wgpu::CommandEncoder, (scene, world, seed): (&Scene, &Frame, u32), program: &wgpu::RenderPipeline, (kind, (stone, grows)): (usize, (usize, bool))) -> Result<Painted, String> {
    use wgpu::{BufferUsages as B, TextureUsages as U, TextureViewDimension as D};
    let from = scene.painted().ok_or("its world's ground is not painted yet")?;
    let Some(Made::Draws(halve)) = scene.programs.get("halve", None) else { return Err("the game's half sizes are not made yet".into()) };
    let sizes = from.mip_level_count();
    let to = card.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("a proposition's layers"),
        size: from.size(),
        mip_level_count: sizes,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: from.format(),
        usage: U::TEXTURE_BINDING | U::RENDER_ATTACHMENT | U::COPY_SRC | U::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    for size in 0..sizes {
        let all = |t| wgpu::TexelCopyTextureInfo { texture: t, mip_level: size, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All };
        let side = (from.width() >> size).max(1);
        encoder.copy_texture_to_texture(all(from), all(&to), wgpu::Extent3d { width: side, height: side, depth_or_array_layers: from.depth_or_array_layers() });
    }
    let buffer = |size, usage| card.device.create_buffer(&wgpu::BufferDescriptor { label: Some("a proposition's"), size, usage, mapped_at_creation: false });
    let means = buffer(2 * ROW, B::MAP_READ | B::COPY_DST);
    let none = card.device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &layout(&card.device, "nothing", &[]), entries: &[] });
    for v in 0..2u32 {
        let layer = 2 * kind as u32 + v;
        let mut frame = Box::new(Frame::zeroed());
        (frame.u_paint_seed, frame.u_paint_material, frame.u_paint_variant, frame.u_paint_rock) = (seed, kind as i32, v as i32, stone as i32);
        frame.u_paint_life = f32::from(u8::from(grows));
        let told = buffer(size_of::<Frame>() as u64, B::UNIFORM | B::COPY_DST);
        card.queue.write_buffer(&told, 0, bytemuck::bytes_of(&*frame));
        let shared: Vec<wgpu::BindGroup> = scene
            .programs
            .shared
            .iter()
            .zip(SHARED)
            .map(|(l, binds)| scene.lent(&card.device, ("a proposition's shared", l, binds), &[("fr", &told)], &[]))
            .collect::<Result<_, _>>()?;
        for size in 0..sizes {
            let one = |mip, dimension, (layer, layers)| {
                to.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dimension), base_mip_level: mip, mip_level_count: Some(1), base_array_layer: layer, array_layer_count: layers, ..Default::default() })
            };
            let into = one(size, D::D2, (layer, Some(1)));
            let own = if size == 0 {
                none.clone()
            } else {
                let finer = one(size - 1, D::D2Array, (0, None));
                scene.lent(&card.device, ("a proposition's size", &scene.programs.own["halve"], &scene.programs.binds["halve"]), &[], &[("u_ground", &finer)])?
            };
            let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
            let colours = [Some(wgpu::RenderPassColorAttachment { view: &into, depth_slice: None, resolve_target: None, ops })];
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a proposition"), color_attachments: &colours, ..Default::default() });
            p.set_pipeline(if size == 0 { program } else { halve });
            for (g, group) in shared.iter().chain([&own]).enumerate() {
                p.set_bind_group(g as u32, group, &[]);
            }
            p.draw(0..3, 0..1);
        }
        let last = wgpu::TexelCopyTextureInfo { mip_level: sizes - 1, origin: wgpu::Origin3d { x: 0, y: 0, z: layer }, ..to.as_image_copy() };
        let at = wgpu::TexelCopyBufferLayout { offset: u64::from(v) * ROW, bytes_per_row: Some(ROW as u32), rows_per_image: None };
        encoder.copy_texture_to_buffer(last, wgpu::TexelCopyBufferInfo { buffer: &means, layout: at }, wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 });
    }
    let view = to.create_view(&wgpu::TextureViewDescriptor { dimension: Some(D::D2Array), ..Default::default() });
    Ok(Painted { texture: to, view, means: world.u_groundMeans, back: Some(Back { buffer: means, coming: None }) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kind's files, by their letters; none where it has no folder.
    #[test]
    fn a_kinds_propositions_are_its_files() {
        let root = std::env::temp_dir().join(format!("ascended textures {}", std::process::id()));
        let sand = root.join("ascended/textures/sand");
        std::fs::create_dir_all(&sand).unwrap_or_else(|e| panic!("{e}"));
        for f in ["b.wgsl", "a.wgsl", "notes.txt"] {
            std::fs::write(sand.join(f), "").unwrap_or_else(|e| panic!("{e}"));
        }
        let names = |k| of(&root, k).iter().map(|p| p.name.clone()).collect::<Vec<_>>();
        assert_eq!((names(6), names(3)), (vec!["A".to_string(), "B".into()], vec![]));
        std::fs::remove_dir_all(&root).ok();
    }
}
