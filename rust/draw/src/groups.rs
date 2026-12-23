use std::collections::HashMap;

use crate::bound::{Bind, Of, Shape, What, made};
use crate::data::Data;
use crate::list::{Res, made_by_a_pass};
use crate::pictures::Pictures;

pub fn layout(device: &wgpu::Device, label: &str, binds: &[Bind]) -> wgpu::BindGroupLayout {
    use wgpu::{BindingType as T, BufferBindingType as B, SamplerBindingType as S, ShaderStages as At, TextureSampleType as Sample, TextureViewDimension as D};
    let block = |ty, has_dynamic_offset, size| T::Buffer { ty, has_dynamic_offset, min_binding_size: wgpu::BufferSize::new(size) };
    let entries: Vec<wgpu::BindGroupLayoutEntry> = binds
        .iter()
        .map(|b| wgpu::BindGroupLayoutEntry {
            binding: b.at,
            visibility: if b.what == What::List(true) { At::COMPUTE } else { At::VERTEX_FRAGMENT | At::COMPUTE },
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
                Some(r) if r != Res::FarAir => self.pictures?.view(r),
                _ => self.data.pictures.get(name),
            },
        }
    }

    pub fn group(&self, device: &wgpu::Device, label: &str, layout: &wgpu::BindGroupLayout, binds: &[Bind]) -> Result<wgpu::BindGroup, String> {
        let missing = |b: &Bind| format!("{label}: {} is not there", b.name);
        let entries = binds
            .iter()
            .map(|b| {
                let resource = match b.what {
                    What::Numbers => self.numbers(b.name).ok_or(missing(b))?.as_entire_binding(),
                    What::Draw => wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                        buffer: self.draws.ok_or(missing(b))?,
                        offset: 0,
                        size: wgpu::BufferSize::new(size_of::<made::Draw>() as u64),
                    }),
                    What::List(_) => {
                        made_by_a_pass(b.name).map_or_else(|| self.numbers(b.name), |r| self.pictures.and_then(|p| p.lists.get(&r))).ok_or(missing(b))?.as_entire_binding()
                    }
                    What::Sampler(_) => wgpu::BindingResource::Sampler(self.data.samplers.get(b.name).ok_or(missing(b))?),
                    What::Picture(..) => wgpu::BindingResource::TextureView(self.view(b.name).ok_or(missing(b))?),
                };
                Ok(wgpu::BindGroupEntry { binding: b.at, resource })
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(label), layout, entries: &entries }))
    }
}

/// The groups bound: the three that all share, and each program's own, with whether it holds a draw's block.
pub struct Groups {
    pub shared: [wgpu::BindGroup; 3],
    /// The sky's pass's own numbers, where it is not told the land's.
    pub sky: Option<wgpu::BindGroup>,
    pub own: HashMap<&'static str, (wgpu::BindGroup, bool)>,
}
