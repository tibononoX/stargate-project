//! The piece of ground drawn: the game's near ground cut for it (`cut.rs`) made into a program, and drawn once for each part of the view, by one eye and
//! one light, each with its own layers.
use std::path::Path;
use std::sync::Arc;

use base::bytemuck;
use base::jobs::{Asked, Need, Pool, State};
use base::num::V4;
use desk::card::Card;
use draw::alone::{Alone, Painter, SHARED, bind, layout};
use draw::bound::{Bind, Of, Shape, What, made};
use draw::scene::Scene;
use world::given::Frame;
use world::moment::LAYERS;

use super::cut::{Files, checked};
use super::look::Look;

/// Its two texts, and what they bind of their own.
struct Texts {
    texts: [String; 2],
    own: Arc<[Bind]>,
}
/// The layers a part is laid with, in the place of the game's: their picture, their means, whether their colours are read by a scale of their tone.
pub type Layers<'a> = Option<(&'a wgpu::TextureView, [V4<f32>; LAYERS], bool)>;

#[derive(Default)]
pub struct Ground {
    reading: Option<Asked<Result<Texts, String>>>,
    asked: Option<Alone>,
    /// What is made, then what it is drawn with.
    making: Option<(Arc<[Bind]>, wgpu::BindGroupLayout)>,
    ready: Option<(wgpu::RenderPipeline, Arc<[Bind]>, wgpu::BindGroupLayout)>,
    /// What was wrong with its text as it is on the disk: it is drawn as it last was.
    pub wrong: Option<String>,
    /// How often it was made: what is drawn with it is drawn again.
    pub times: u32,
}

/// What a text's fourth group binds, as the game's programs bind it, and the viewer's own.
pub fn own_of(name: &str, text: &make::join::Joined) -> Result<Arc<[Bind]>, String> {
    let parsed = checked(name, text)?;
    let mut own = Vec::new();
    for (_, g) in parsed.module.global_variables.iter() {
        let (Some(b), Some(name)) = (&g.binding, &g.name) else { continue };
        if b.group == 3 {
            own.push(match name.as_str() {
                "pieceTold_" => Bind { at: b.binding, name: "pieceTold_", what: What::Numbers },
                "u_things_" => Bind { at: b.binding, name: "u_things_", what: What::Picture(Shape::D2Array, Of::Broken) },
                "u_fallen_" => Bind { at: b.binding, name: "u_fallen_", what: What::Picture(Shape::D2Array, Of::Broken) },
                _ => bind(name).ok_or(format!("{name} is bound by no program of the game's"))?,
            });
        }
    }
    own.sort_by_key(|b| b.at);
    Ok(own.into())
}
fn read(root: &Path) -> Result<Texts, String> {
    let [corners, pixels] = Files::read(root)?.ground()?;
    let own = own_of("the ground", &pixels)?;
    Ok(Texts { texts: [corners.text, pixels.text], own })
}
/// Where in the numbers told draw by draw each group's begin: the first, if it reads any.
pub fn begins(binds: &[Bind]) -> &'static [u32] {
    if binds.iter().any(|b| b.what == What::Draw) { &[0] } else { &[] }
}
/// The four groups a program of these is drawn with: the scene's own, the frame's numbers and those of `numbers`, the pictures of `but` in the place of its.
pub fn groups(
    (device, scene): (&wgpu::Device, &Scene),
    (own, l): (&[Bind], &wgpu::BindGroupLayout),
    numbers: &[(&str, &wgpu::Buffer)],
    but: &[(&str, &wgpu::TextureView)],
) -> Result<Vec<wgpu::BindGroup>, String> {
    let shared = scene.programs.shared.iter().zip(SHARED);
    shared.chain([(l, own)]).map(|(l, binds)| scene.lent(device, ("a piece of ground", l, binds), numbers, but)).collect()
}

impl Ground {
    /// Read again from the disk, on a thread of the pool.
    pub fn read(&mut self, pool: &Pool, root: &Path) {
        let root = root.to_path_buf();
        self.reading = Some(pool.ask(Need::UnderTheFeet, move |_| read(&root)));
    }
    /// The card lost: made again.
    pub fn again(&mut self) {
        *self = Ground { times: self.times, ..Ground::default() };
    }
    pub fn there(&self) -> bool {
        self.ready.is_some()
    }
    pub fn waits(&self) -> bool {
        self.reading.is_some() || self.asked.is_some()
    }

    /// What was read made, what was made taken in.
    pub fn beat(&mut self, card: &Card, pool: &Pool, scene: &Scene) {
        match self.reading.as_mut().map(Asked::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => self.reading = None,
            Some(State::Done(Err(e))) => (self.reading, self.wrong) = (None, Some(e)),
            Some(State::Done(Ok(t))) => {
                let l = layout(&card.device, "a piece of ground", &t.own);
                let [corners, pixels] = &t.texts;
                let p = Painter { name: "a piece of ground", corners, pixels, own: t.own.clone() };
                self.asked = Some(Alone::asked(&card.device, pool, &scene.trust, (&scene.programs.shared, &l), p));
                (self.reading, self.making) = (None, Some((t.own, l)));
            }
        }
        match self.asked.as_mut().map(Alone::take) {
            None | Some(State::Waiting) => {}
            Some(State::Failed) => (self.asked, self.wrong) = (None, Some("its compiler gave up".into())),
            Some(State::Done(Err(e))) => (self.asked, self.wrong) = (None, Some(e)),
            Some(State::Done(Ok(p))) => {
                self.asked = None;
                self.times += 1;
                if let Some((own, l)) = self.making.take() {
                    (self.ready, self.wrong) = (Some((p, own, l)), None);
                }
            }
        }
    }

    /// Drawn into a picture, a part for each of `parts` side by side; `world`: the numbers of the world whose colours, air and layers it has, its scene's;
    /// `things`: what is laid on it, what fell on it, painted (none yet: nothing is).
    pub fn draw(
        &self,
        card: &Card,
        encoder: &mut wgpu::CommandEncoder,
        (scene, world): (&Scene, &Frame),
        (look, [things, fallen]): (&Look, [Option<&wgpu::TextureView>; 2]),
        (into, size): (&wgpu::TextureView, [u32; 2]),
        parts: &[Layers<'_>],
    ) -> Result<(), String> {
        use wgpu::BufferUsages as B;
        let Some((program, own, l)) = &self.ready else { return Ok(()) };
        let told = |label, bytes: &[u8]| {
            let b = card.device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: bytes.len() as u64, usage: B::UNIFORM | B::COPY_DST, mapped_at_creation: false });
            card.queue.write_buffer(&b, 0, bytes);
            b
        };
        let look = Look { on: look.on.filter(|_| things.is_some()), fell: look.fell.filter(|_| fallen.is_some()), ..*look };
        let any = scene.painted().ok_or("its world's ground is not painted yet")?.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
        let mounds = told("no rocks", &vec![0; size_of::<made::Mounds_>()]);
        for (k, (layers, [x, wide])) in parts.iter().zip(split(size[0], parts.len())).enumerate() {
            let part = [x as f32, 0.0, wide as f32, size[1] as f32];
            let frame = told("a piece's numbers", bytemuck::bytes_of(&*look.frame(world, layers.as_ref().map(|l| l.1))));
            let block = told("a piece's place", bytemuck::cast_slice(&look.told(part, layers.as_ref().is_some_and(|l| l.2))));
            let numbers = [("fr", &frame), ("pieceTold_", &block), ("mounds_", &mounds)];
            let but: Vec<(&str, &wgpu::TextureView)> = layers.iter().map(|l| ("u_ground", l.0)).chain([("u_things_", things.unwrap_or(&any)), ("u_fallen_", fallen.unwrap_or(&any))]).collect();
            let groups = groups((&card.device, scene), (own, l), &numbers, &but)?;
            let ops = wgpu::Operations { load: if k == 0 { wgpu::LoadOp::Clear(wgpu::Color::BLACK) } else { wgpu::LoadOp::Load }, store: wgpu::StoreOp::Store };
            let colours = [Some(wgpu::RenderPassColorAttachment { view: into, depth_slice: None, resolve_target: None, ops })];
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a piece of ground"), color_attachments: &colours, ..Default::default() });
            p.set_viewport(part[0], part[1], part[2], part[3], 0.0, 1.0);
            p.set_scissor_rect(x, 0, wide, size[1]);
            p.set_pipeline(program);
            for (g, group) in groups.iter().enumerate() {
                p.set_bind_group(g as u32, group, if g == 3 { begins(own) } else { &[] });
            }
            p.draw(0..3, 0..1);
        }
        Ok(())
    }
}

/// So many parts side by side over a width: where each begins, how wide it is; two points between them.
pub fn split(wide: u32, parts: usize) -> Vec<[u32; 2]> {
    let n = parts.max(1) as u32;
    let edge = |k: u32| k * (wide + 2) / n;
    (0..n).map(|k| [edge(k), (edge(k + 1) - edge(k)).saturating_sub(2).max(1)]).collect()
}

#[cfg(test)]
mod tests {
    use super::split;

    #[test]
    fn the_parts_fill_the_view() {
        assert_eq!(split(800, 1), [[0, 800]]);
        let three = split(1000, 3);
        assert_eq!((three[0][0], three[2][0] + three[2][1]), (0, 1000));
        assert!(three.windows(2).all(|w| w[0][0] + w[0][1] + 2 == w[1][0]), "{three:?}");
    }
}
