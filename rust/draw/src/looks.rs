//! The pictures a world's stones wear (docs/plant-maker-plan/23-rocks-painted-better.md): its rocks' looks, its lichens, its mosses;
//! and its trees' and bushes' barks (docs/rust-plan/22-how-plants-look, PL5), its leaves' insides (its part 13). Each is painted once by the card from
//! its world's seed, as the ground's layers are (`paint.rs`), with its half sizes; by a program of its own (`look.granite.a`: draw/shaders/programs.txt), which no
//! frame draws with: made for those asked alone, let go once they are painted. Till all are, the stones read those before.
use base::bytemuck::{self, Zeroable};
use base::jobs::{Pool, State};
use world::given::Frame;

use crate::alone::{Alone, Painter};
use crate::bound::made;
use crate::groups::{Source, layout};
use crate::paint::FORMAT;
use crate::programs::Made;
use crate::scene::Scene;

pub const NAME: &str = "u_looks";
const SIDE: u32 = 512;
const SIZES: u32 = SIDE.ilog2() + 1;
/// Told in the place of what could not be painted: neither light nor dark, flat.
const PLAIN: wgpu::Color = wgpu::Color { r: 0.5, g: 0.5, b: 0.5, a: 0.5 };
/// The same of what grows on them: none of it, its height nothing.
const BARE: wgpu::Color = wgpu::Color { g: 0.0, ..PLAIN };

/// One picture: what paints it (`granite.a`), which of its two faces, its own seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub by: (&'static str, &'static str),
    pub face: i32,
    pub seed: u32,
}
impl Look {
    fn program(&self) -> Option<&'static crate::bound::Program> {
        let is = |name: &str| name.strip_prefix("look.").and_then(|n| n.split_once('.')).is_some_and(|n| n == self.by);
        made::PROGRAMS.iter().find(|p| is(p.name))
    }
}

/// A program asked for, then there; none: it could not be made.
enum Its {
    Asked(Alone),
    Here(Option<wgpu::RenderPipeline>),
}
/// Those asked, a layer each, being painted.
pub(crate) struct Painting {
    all: Vec<Look>,
    into: wgpu::Texture,
    /// What each is painted by, one for all of one name.
    programs: Vec<((&'static str, &'static str), Its)>,
    none: wgpu::BindGroup,
    painted: usize,
}
/// The picture they are painted in, nothing in it yet, made on any thread that has the card: so many layers.
pub struct Room(wgpu::Texture);
impl Room {
    pub fn of(device: &wgpu::Device, layers: usize) -> Room {
        Room(device.create_texture(&wgpu::TextureDescriptor {
            label: Some(NAME),
            size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: layers.max(2) as u32 },
            mip_level_count: SIZES,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        }))
    }
}
impl Scene {
    /// The pictures its world's stones wear from now on, in their layers' order, in that room: painted some at a time (`looks_painted`).
    pub fn looks_asked(&mut self, device: &wgpu::Device, pool: &Pool, all: Vec<Look>, Room(into): Room) {
        self.looks = None;
        if all.is_empty() {
            return;
        }
        let nothing = layout(device, "nothing", &[]);
        let none = device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("nothing"), layout: &nothing, entries: &[] });
        let mut programs: Vec<((&str, &str), Its)> = Vec::new();
        for l in &all {
            if programs.iter().any(|p| p.0 == l.by) {
                continue;
            }
            let its = l.program().map_or(Its::Here(None), |p| {
                let (corners, pixels) = (p.corners.unwrap_or_default(), p.pixels.unwrap_or_default());
                Its::Asked(Alone::asked(device, pool, &self.trust, (&self.programs.shared, &nothing), Painter { name: p.name, corners, pixels, own: [].into() }))
            });
            programs.push((l.by, its));
        }
        self.looks = Some(Painting { all, into, programs, none, painted: 0 });
    }
    /// Some more of those asked painted, `most` at the most, as their programs come; once the last is, they are what the stones read. True: none is left.
    pub fn looks_painted(&mut self, (device, queue): (&wgpu::Device, &crate::writes::Queue), most: usize) -> Result<bool, String> {
        let Some(mut p) = self.looks.take() else { return Ok(true) };
        let (halve, lattices) = (self.programs.get("halve", None).cloned(), self.data.buffers.get("lattices").cloned());
        let (Some(Made::Draws(halve)), Some(lattices)) = (halve, lattices) else {
            self.looks = Some(p);
            return Ok(false);
        };
        let (mut encoder, first) = (device.create_command_encoder(&Default::default()), p.painted);
        for _ in 0..most {
            let Some(look) = p.all.get(p.painted).copied() else { break };
            let Some((_, its)) = p.programs.iter_mut().find(|(by, _)| *by == look.by) else { break };
            let program = match its {
                Its::Here(program) => program.clone(),
                Its::Asked(a) => match a.take() {
                    State::Waiting => break,
                    State::Failed => None,
                    State::Done(Ok(program)) => Some(program),
                    State::Done(Err(e)) => {
                        eprintln!("look {:?}: {e}", look.by);
                        None
                    }
                },
            };
            *its = Its::Here(program.clone());
            self.look_painted((device, queue), &mut encoder, (&p, program.as_ref(), &halve, &lattices), look, p.painted as u32)?;
            p.painted += 1;
        }
        if p.painted > first {
            queue.later(encoder.finish());
        }
        if p.painted < p.all.len() {
            self.looks = Some(p);
            return Ok(false);
        }
        let whole = wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() };
        self.data.pictures.insert(NAME.into(), p.into.create_view(&whole));
        if let Some(s) = &mut self.specks {
            s.painted_with(device, &self.data, &self.programs)?;
        }
        self.regroup(device)?;
        Ok(true)
    }
    /// One painted into its layer by its program (none: plain), then its half sizes.
    fn look_painted(
        &self,
        (device, queue): (&wgpu::Device, &crate::writes::Queue),
        encoder: &mut wgpu::CommandEncoder,
        (p, program, halve, lattices): (&Painting, Option<&wgpu::RenderPipeline>, &wgpu::RenderPipeline, &wgpu::Buffer),
        look: Look,
        layer: u32,
    ) -> Result<(), String> {
        use wgpu::{BufferUsages as B, TextureViewDimension as D};
        let told = |seed: u32, material: i32, variant: i32| {
            let mut frame = Box::new(Frame::zeroed());
            (frame.u_paint_seed, frame.u_paint_material, frame.u_paint_variant) = (seed, material, variant);
            let b = device.create_buffer(&wgpu::BufferDescriptor { label: Some("a look's"), size: size_of::<Frame>() as u64, usage: B::UNIFORM | B::COPY_DST, mapped_at_creation: false });
            queue.put(&b, 0, bytemuck::bytes_of(&*frame));
            Source::of_a_piece(&self.data, &b, lattices).group(device, "a look's", &self.programs.shared[0], made::SHARED[0])
        };
        // (What makes the half sizes finds its layer by a kind's number and its face's: pass/halve.wgsl.)
        let (its, halves) = (told(look.seed, 0, look.face)?, told(0, (layer / 2) as i32, (layer % 2) as i32)?);
        let view = |size: u32, dimension: D, first: u32, many: Option<u32>| {
            let of = wgpu::TextureViewDescriptor { dimension: Some(dimension), base_mip_level: size, mip_level_count: Some(1), base_array_layer: first, array_layer_count: many, ..Default::default() };
            p.into.create_view(&of)
        };
        for size in 0..SIZES {
            let into = view(size, D::D2, layer, Some(1));
            let own = if size == 0 {
                p.none.clone()
            } else {
                let finer = view(size - 1, D::D2Array, 0, None);
                self.lent(device, ("a look's half size", &self.programs.own["halve"], &self.programs.binds["halve"]), &[], &[(crate::paint::NAME, &finer)])?
            };
            let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(if ["lichen", "moss"].contains(&look.by.0) { BARE } else { PLAIN }), store: wgpu::StoreOp::Store };
            let colours = [Some(wgpu::RenderPassColorAttachment { view: &into, depth_slice: None, resolve_target: None, ops })];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("a look"), color_attachments: &colours, ..Default::default() });
            let Some(by) = program.map(|program| if size == 0 { program } else { halve }) else { continue };
            pass.set_pipeline(by);
            for (g, group) in [if size == 0 { &its } else { &halves }, &self.groups.shared[1], &self.groups.shared[2], &own].into_iter().enumerate() {
                pass.set_bind_group(g as u32, group, &[]);
            }
            pass.draw(0..3, 0..1);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each look is a program that binds nothing of its own, and none of a frame's: it is made for those who wear it.
    #[test]
    fn a_look_is_a_program_of_no_frame() {
        let all: Vec<&crate::bound::Program> = made::PROGRAMS.iter().filter(|p| p.name.starts_with("look.")).collect();
        assert_eq!(all.len(), 40, "the nine rocks' twenty-one, the ice's two, their lichens, their moss, the five barks, the five leaves, a cave's five");
        for p in all {
            let (rock, letter) = p.name["look.".len()..].split_once('.').expect("its rock and its letter");
            assert!(p.own.is_empty() && p.pixels.is_some(), "{}", p.name);
            assert_eq!(Look { by: (rock, letter), face: 0, seed: 1 }.program().map(|f| f.name), Some(p.name));
        }
        assert!(crate::list::FRAME.iter().all(|p| !p.programs.contains(&"look")));
        assert!(Look { by: ("chalk", "a"), face: 0, seed: 1 }.program().is_none());
    }
}
