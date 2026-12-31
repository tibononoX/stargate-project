use std::collections::HashMap;

use crate::bound::{Bind, Of, Shape, What, made};
use crate::data::Data;
use crate::list::{Res, made_by_a_pass};
use crate::pictures::Pictures;

/// Which stages of a program are given it. A card promises twelve blocks a stage, and the things seen far off have thirteen: these two are read in one alone.
fn stages(b: &Bind) -> wgpu::ShaderStages {
    use wgpu::ShaderStages as At;
    match b.name {
        // (A piece of land is drawn into its list: `ground.rs`.)
        "making" => At::FRAGMENT,
        _ if b.what == What::List(true) => At::COMPUTE,
        crate::sway::LIST | crate::pressed::SOLES => At::VERTEX,
        crate::pressed::BLOCK => At::VERTEX | At::COMPUTE,
        // (Read by no corner: room for what presses down the plants seen far off.)
        "mounds_" => At::FRAGMENT | At::COMPUTE,
        "suns_" => At::FRAGMENT,
        _ => At::VERTEX_FRAGMENT | At::COMPUTE,
    }
}
pub fn layout(device: &wgpu::Device, label: &str, binds: &[Bind]) -> wgpu::BindGroupLayout {
    use wgpu::{BindingType as T, BufferBindingType as B, SamplerBindingType as S, TextureSampleType as Sample, TextureViewDimension as D};
    let block = |ty, has_dynamic_offset, size| T::Buffer { ty, has_dynamic_offset, min_binding_size: wgpu::BufferSize::new(size) };
    let entries: Vec<wgpu::BindGroupLayoutEntry> = binds
        .iter()
        .map(|b| wgpu::BindGroupLayoutEntry {
            binding: b.at,
            visibility: stages(b),
            ty: match b.what {
                What::Numbers => block(B::Uniform, false, 0),
                What::Draw => block(B::Uniform, true, size_of::<made::Draw>() as u64),
                What::List(write) => block(B::Storage { read_only: !write }, false, 0),
                What::Sampler(compares) => T::Sampler(if compares { S::Comparison } else { S::Filtering }),
                What::Picture(shape, of) => T::Texture {
                    sample_type: match of {
                        Of::Depth | Of::Samples => Sample::Depth,
                        Of::Whole => Sample::Uint,
                        Of::Broken => Sample::Float { filterable: true },
                    },
                    view_dimension: match shape {
                        Shape::D2 => D::D2,
                        Shape::D2Array => D::D2Array,
                        Shape::Cube => D::Cube,
                        Shape::CubeArray => D::CubeArray,
                        Shape::D3 => D::D3,
                    },
                    multisampled: of == Of::Samples,
                },
            },
            count: None,
        })
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
}

/// What the shaders' names are on the card: the view's own, or what a pass makes.
pub struct Source<'a> {
    pub data: &'a Data,
    pub pictures: Option<&'a Pictures>,
    pub draws: Option<&'a wgpu::Buffer>,
    /// The frame's numbers and the lattices of a piece being made, in the place of the view's.
    pub own: Option<[&'a wgpu::Buffer; 2]>,
    /// Numbers in the place of those by that name: another world's (its `world_` and its frame), its ground baked from afar; a list too (`u_where`).
    pub numbers: &'a [(&'a str, &'a wgpu::Buffer)],
    /// A picture in the place of the one by that name: what draws into one may not have it bound.
    pub but: &'a [(&'a str, &'a wgpu::TextureView)],
}

impl<'a> Source<'a> {
    pub fn of_a_piece(data: &'a Data, frame: &'a wgpu::Buffer, lattices: &'a wgpu::Buffer) -> Source<'a> {
        Source { data, pictures: None, draws: None, own: Some([frame, lattices]), numbers: &[], but: &[] }
    }
    fn numbers(&self, name: &str) -> Option<&wgpu::Buffer> {
        if let Some((_, b)) = self.numbers.iter().find(|b| b.0 == name) {
            return Some(b);
        }
        match (self.own, name) {
            (Some([frame, _]), "fr") => Some(frame),
            (Some([_, lattices]), "lattices") => Some(lattices),
            _ => self.data.buffers.get(name),
        }
    }
    fn view(&self, name: &str) -> Option<&wgpu::TextureView> {
        match name {
            _ if self.but.iter().any(|b| b.0 == name) => self.but.iter().find(|b| b.0 == name).map(|b| b.1),
            "marks" => Some(&self.pictures?.marks),
            "u_onceDepth" => Some(&self.pictures?.deep),
            _ => match made_by_a_pass(name) {
                Some(r) if !matches!(r, Res::FarAir | Res::Dotted | Res::Beds) => self.pictures?.view(r),
                _ => self.data.pictures.get(name),
            },
        }
    }

    /// A group of them. (Its entries laid out here and what is missing told only when it is: a tree pictured as one plays asks for none of our memory.)
    pub fn group(&self, device: &wgpu::Device, label: &str, layout: &wgpu::BindGroupLayout, binds: &[Bind]) -> Result<wgpu::BindGroup, String> {
        let made = |entries: &[wgpu::BindGroupEntry<'_>]| device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(label), layout, entries });
        let Some(first) = binds.first() else { return Ok(made(&[])) };
        if binds.len() > BOUND {
            return Ok(made(&binds.iter().map(|b| self.entry(label, b)).collect::<Result<Vec<_>, _>>()?));
        }
        let first = self.entry(label, first)?;
        let mut entries: [wgpu::BindGroupEntry<'_>; BOUND] = core::array::from_fn(|_| first.clone());
        for (e, b) in entries.iter_mut().zip(binds).skip(1) {
            *e = self.entry(label, b)?;
        }
        Ok(made(&entries[..binds.len()]))
    }
    fn entry(&self, label: &str, b: &Bind) -> Result<wgpu::BindGroupEntry<'_>, String> {
        let list = || match made_by_a_pass(b.name) {
            Some(r) => self.pictures.and_then(|p| p.lists.get(&r)),
            None => self.numbers(b.name),
        };
        let resource = match b.what {
            What::Numbers => self.numbers(b.name).map(wgpu::Buffer::as_entire_binding),
            What::Draw => self.draws.map(|buffer| wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer, offset: 0, size: wgpu::BufferSize::new(size_of::<made::Draw>() as u64) })),
            What::List(_) => list().map(wgpu::Buffer::as_entire_binding),
            What::Sampler(_) => self.data.samplers.get(b.name).map(wgpu::BindingResource::Sampler),
            What::Picture(..) => self.view(b.name).map(wgpu::BindingResource::TextureView),
        };
        resource.map(|resource| wgpu::BindGroupEntry { binding: b.at, resource }).ok_or_else(|| format!("{label}: {} is not there", b.name))
    }
}
/// What a group holds on the card, thing by thing, by which it is known whether one made again would be another.
#[derive(Clone, PartialEq)]
pub struct Holds(Vec<(Bind, Thing)>);
#[derive(Clone, PartialEq)]
enum Thing {
    Numbers(wgpu::Buffer),
    Picture(wgpu::TextureView),
    /// (A sampler: a scene's never change.)
    Other,
}
impl Source<'_> {
    /// What a group of these would hold, but the block `but`, its draw's own.
    pub fn holds(&self, binds: &[Bind], but: &str) -> Holds {
        let list = |b: &Bind| match made_by_a_pass(b.name) {
            Some(r) if matches!(b.what, What::List(_)) => self.pictures.and_then(|p| p.lists.get(&r)),
            _ => self.numbers(b.name),
        };
        let thing = |b: &Bind| match b.what {
            What::Numbers | What::List(_) => list(b).cloned().map(Thing::Numbers),
            What::Draw => self.draws.cloned().map(Thing::Numbers),
            What::Picture(..) => self.view(b.name).cloned().map(Thing::Picture),
            What::Sampler(_) => None,
        };
        Holds(binds.iter().filter(|b| b.name != but).map(|b| (*b, thing(b).unwrap_or(Thing::Other))).collect())
    }
}
/// The most bound in a group whose entries are laid out in place.
const BOUND: usize = 48;

/// The groups bound: the three that all share, and each program's own, with whether it holds a draw's block.
pub struct Groups {
    pub shared: [wgpu::BindGroup; 3],
    /// The sky's pass's own numbers, where it is not told the land's.
    pub sky: Option<wgpu::BindGroup>,
    pub own: HashMap<&'static str, (wgpu::BindGroup, bool)>,
    /// The same of those that read the walls' paint, its two pictures in one another's place: every other frame's (`Aside::walls`).
    pub turned: HashMap<&'static str, (wgpu::BindGroup, bool)>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use wgpu::ShaderStages as At;

    /// No program has more blocks in a stage than a card promises (one that had stopped the game as it opened, 2026-12-25); and what is given to one stage
    /// alone is read in that one alone.
    #[test]
    fn a_program_has_room_for_its_blocks() {
        let most = crate::limits(&wgpu::Limits::default()).max_uniform_buffers_per_shader_stage;
        let shared: Vec<&Bind> = made::SHARED.iter().copied().flatten().collect();
        for p in made::PROGRAMS {
            for (stage, text) in [(At::VERTEX, p.corners), (At::FRAGMENT, p.pixels), (At::COMPUTE, p.run)] {
                let Some(text) = text else { continue };
                let given = shared.iter().copied().chain(p.own).filter(|b| matches!(b.what, What::Numbers | What::Draw) && stages(b).contains(stage)).count();
                assert!(given <= most as usize, "{}: {given} blocks in {stage:?}, of {most}", p.name);
                for b in shared.iter().copied().chain(p.own).filter(|b| !stages(b).contains(stage)) {
                    let reads = text.lines().any(|l| !l.contains("var<") && l.split(|c: char| !(c.is_alphanumeric() || c == '_')).any(|w| w == b.name));
                    assert!(!reads, "{}: {} is read in {stage:?}, where it is not given", p.name, b.name);
                }
            }
        }
    }
}
