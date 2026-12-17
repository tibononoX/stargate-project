//! The land's colours by tiles, in place of a triangle over the window (docs/WEBGPU_PLAN.md section 4, item 1): the window sorted by tiles of eight pixels
//! (sort.comp.wgsl), each kind of tile coloured by a program with only what it needs in it. Two ways: its tiles marked in the stencil, then a triangle
//! over the window for each kind (colour.tile.wgsl), which any card can; or worked out by compute, the relief too (colour.comp.wgsl, relief.comp.wgsl), which needs subgroups for the
//! derivatives of the colours' edges.

use std::collections::BTreeMap;

use crate::Files;
use crate::land::{By, COLOUR, DEPTH, Making, module, now, salted};
use crate::set::{self, Bound, Given, Set, What};
use crate::times::Times;

/// The kinds of tiles, as sort.comp.wgsl numbers them: 1, the planet's far colours or its sea in it; 2, a volcano's reach.
const KINDS: usize = 4;
/// Groups across, each kind's program started by rows of them (a card starts 65,535 in a row at most).
const ACROSS: u32 = 256;

pub struct Tiles {
    by: By,
    sort_layout: wgpu::BindGroupLayout,
    layouts: [(Bound, wgpu::BindGroupLayout); 3],
    sort: Option<wgpu::ComputePipeline>,
    relief: Option<wgpu::ComputePipeline>,
    colour: Vec<wgpu::ComputePipeline>,
    /// Each kind's: its tiles marked, then coloured.
    squares: Vec<[wgpu::RenderPipeline; 2]>,
    texts: BTreeMap<&'static str, String>,
    lists: Option<Lists>,
    counts: wgpu::Buffer,
    starts: wgpu::Buffer,
    /// How each kind's squares are drawn: so many corners, so many tiles.
    drawn: wgpu::Buffer,
    /// What all three are before a frame.
    fresh: wgpu::Buffer,
}

struct Lists {
    size: [u32; 2],
    sort: wgpu::BindGroup,
    relief: wgpu::BindGroup,
    colour: wgpu::BindGroup,
    squares: wgpu::BindGroup,
}

/// The frame's pictures the tiles read and write.
pub struct Pictures<'a> {
    pub g: &'a wgpu::TextureView,
    pub marks: &'a wgpu::TextureView,
    pub normal: &'a wgpu::TextureView,
    pub colour: &'a wgpu::TextureView,
}

impl Tiles {
    pub fn new(device: &wgpu::Device, set: &Set, by: By) -> Tiles {
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::COMPUTE, ty, count: None };
        let list = wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: false }, has_dynamic_offset: false, min_binding_size: None };
        let whole = |view_dimension| wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Uint, view_dimension, multisampled: false };
        let sort_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("sort"),
            entries: &[
                entry(2, whole(wgpu::TextureViewDimension::D2Array)),
                entry(30, whole(wgpu::TextureViewDimension::D2)),
                entry(33, list),
                entry(34, list),
                entry(35, list),
                entry(36, list),
            ],
        });
        let layouts = ["relief.comp", "colour.comp", "colour.tile"].map(|name| {
            let bound = set.own_of(&[name]);
            let layout = set::layout(device, name, &bound);
            (bound, layout)
        });
        let buffer = |label, size, usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size, usage, mapped_at_creation: false });
        let fresh = buffer("the lists begun again", 128, wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST);
        Tiles {
            by,
            squares: Vec::new(),
            sort_layout,
            layouts,
            sort: None,
            relief: None,
            colour: Vec::new(),
            texts: BTreeMap::new(),
            lists: None,
            counts: buffer("how many tiles of each kind", 16, wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC),
            starts: buffer("how each kind is started", 12 * KINDS as u64, wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST),
            drawn: buffer("how each kind's squares are drawn", 16 * KINDS as u64, wgpu::BufferUsages::INDIRECT | wgpu::BufferUsages::COPY_DST),
            fresh,
        }
    }

    /// Its lists for a window so large.
    pub fn fit(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: [u32; 2], p: &Pictures<'_>) -> Result<(), String> {
        let tiles = size[0].div_ceil(8) * size[1].div_ceil(8);
        let list = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("the tiles"),
            size: 8 * u64::from(tiles) * KINDS as u64,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let burning = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("each tile's volcanoes"),
            size: 4 * u64::from(tiles),
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let begun: Vec<u8> = [0u32; 4].into_iter().chain((0..KINDS).flat_map(|_| [ACROSS, 0, 1])).chain((0..KINDS).flat_map(|_| [4, 0, 0, 0])).flat_map(u32::to_le_bytes).collect();
        queue.write_buffer(&self.fresh, 0, &begun);
        let view = |binding, v| wgpu::BindGroupEntry { binding, resource: wgpu::BindingResource::TextureView(v) };
        let sort = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("sort"),
            layout: &self.sort_layout,
            entries: &[
                view(2, p.g),
                view(30, p.marks),
                wgpu::BindGroupEntry { binding: 33, resource: list.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 34, resource: self.counts.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 35, resource: self.starts.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 36, resource: burning.as_entire_binding() },
            ],
        });
        let given = |what: &What| match what {
            What::Texture { name, .. } | What::Into { name, .. } => match name.as_str() {
                "u_g" => Ok(Given::View(p.g)),
                "marks" => Ok(Given::View(p.marks)),
                "u_onceN" => Ok(Given::View(p.normal)),
                "u_onceColor" => Ok(Given::View(p.colour)),
                _ => Err(format!("{name} in a tile's group")),
            },
            What::List(name) if name == "tiles" => Ok(Given::Buffer(&list)),
            What::List(name) if name == "burning" => Ok(Given::Buffer(&burning)),
            What::List(name) if name == "counts" => Ok(Given::Buffer(&self.counts)),
            _ => Err(format!("{what:?} in a tile's group")),
        };
        let [relief, colour, squares] = &self.layouts;
        self.lists = Some(Lists {
            size,
            sort,
            relief: set::group(device, "relief.comp", &relief.1, &relief.0, &given)?,
            colour: set::group(device, "colour.comp", &colour.1, &colour.0, &given)?,
            squares: set::group(device, "colour.tile", &squares.1, &squares.0, &given)?,
        });
        Ok(())
    }

    /// Its programs whose text is not the one they were made from made again. Answers which were made, and what is wrong.
    pub fn load(
        &mut self,
        device: &wgpu::Device,
        shaders: &(dyn Files + Sync),
        kind: &str,
        shared: &[wgpu::BindGroupLayout; 3],
        making: &Making,
    ) -> (Vec<&'static str>, Vec<String>) {
        let texts = || -> Result<Vec<(&'static str, String)>, String> {
            let first = shaders.text(&format!("{kind}/land.wgsl"))?;
            let of = |name: &str| shaders.text(name).map(|t| format!("{first}\n{t}"));
            let salt = |t: String| making.salt.map_or(t.clone(), |s| salted(&t, s));
            if self.by == By::Tiles {
                return Ok(vec![("sort", of("sort.comp.wgsl")?), ("squares", salt(of(&format!("{kind}/colour.tile.wgsl"))?))]);
            }
            Ok(vec![("sort", of("sort.comp.wgsl")?), ("relief", salt(of(&format!("{kind}/relief.comp.wgsl"))?)), ("colour", salt(of(&format!("{kind}/colour.comp.wgsl"))?))])
        };
        let texts = match texts() {
            Ok(t) => t,
            Err(e) => return (Vec::new(), vec![e]),
        };
        let made = |name: &'static str, text: &str, own: &wgpu::BindGroupLayout, constants: &[(&str, f64)]| -> Result<wgpu::ComputePipeline, String> {
            let module = module(device, name, text, making.unchecked)?;
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(name),
                bind_group_layouts: &[Some(&shared[0]), Some(&shared[1]), Some(&shared[2]), Some(own)],
                immediate_size: 0,
            });
            let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
            let inner = device.push_error_scope(wgpu::ErrorFilter::Internal);
            let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: Some(name),
                layout: Some(&layout),
                module: &module,
                entry_point: Some("cs"),
                compilation_options: wgpu::PipelineCompilationOptions { constants, zero_initialize_workgroup_memory: true },
                cache: None,
            });
            for e in [now(inner.pop()), now(scope.pop())] {
                if let Some(Some(e)) = e {
                    return Err(format!("{name}.comp: {e}"));
                }
            }
            Ok(pipeline)
        };
        let (mut done, mut errors) = (Vec::new(), Vec::new());
        let of_kind = |k: usize| [("KIND", k as f64), ("PLANET", (k & 1) as f64), ("FIRES", (k >> 1) as f64)];
        let square = |text: &str, k: usize| -> Result<[wgpu::RenderPipeline; 2], String> {
            let name = "colour.tile";
            let module = module(device, name, text, making.unchecked)?;
            let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(name),
                bind_group_layouts: &[Some(&shared[0]), Some(&shared[1]), Some(&shared[2]), Some(&self.layouts[2].1)],
                immediate_size: 0,
            });
            let constants = of_kind(k);
            let compilation_options = wgpu::PipelineCompilationOptions { constants: &constants, zero_initialize_workgroup_memory: true };
            let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
            let inner = device.push_error_scope(wgpu::ErrorFilter::Internal);
            let made = [true, false].map(|mark| {
                device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(name),
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module: &module,
                        entry_point: Some(if mark { "mark" } else { "vs" }),
                        compilation_options: compilation_options.clone(),
                        buffers: &[],
                    },
                    primitive: wgpu::PrimitiveState {
                        topology: if mark { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList },
                        ..Default::default()
                    },
                    depth_stencil: Some(wgpu::DepthStencilState {
                        format: DEPTH,
                        depth_write_enabled: Some(false),
                        depth_compare: Some(wgpu::CompareFunction::Always),
                        // (Its tiles' own pixels, 1 in their two lowest bits, given their kind above them: `marked`. Then all eight looked at.)
                        stencil: {
                            let face = wgpu::StencilFaceState {
                                compare: wgpu::CompareFunction::Equal,
                                pass_op: if mark { wgpu::StencilOperation::Replace } else { wgpu::StencilOperation::Keep },
                                ..Default::default()
                            };
                            wgpu::StencilState { front: face, back: face, read_mask: if mark { 3 } else { 0xff }, write_mask: if mark { 0xff } else { 0 } }
                        },
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: (!mark).then(|| wgpu::FragmentState {
                        module: &module,
                        entry_point: Some("fs"),
                        compilation_options: compilation_options.clone(),
                        targets: &[Some(wgpu::ColorTargetState { format: COLOUR, blend: None, write_mask: wgpu::ColorWrites::ALL })],
                    }),
                    multiview_mask: None,
                    cache: None,
                })
            });
            for e in [now(inner.pop()), now(scope.pop())] {
                if let Some(Some(e)) = e {
                    return Err(format!("{name}: {e}"));
                }
            }
            Ok(made)
        };
        let mut squares = None;
        for (name, text) in texts {
            if self.texts.get(name) == Some(&text) {
                continue;
            }
            if name == "squares" {
                let result: Result<Vec<_>, String> = std::thread::scope(|s| {
                    let (square, text) = (&square, &text);
                    let all: Vec<_> = (0..KINDS).map(|k| s.spawn(move || square(text, k))).collect();
                    all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("colour.tile: its compiler gave up".into()))).collect()
                });
                self.texts.insert(name, text);
                match result {
                    Ok(all) => {
                        squares = Some(all);
                        done.push(name);
                    }
                    Err(e) => errors.push(e),
                }
                continue;
            }
            let layout = match name {
                "sort" => &self.sort_layout,
                "relief" => &self.layouts[0].1,
                _ => &self.layouts[1].1,
            };
            let result: Result<Vec<_>, String> = if name == "colour" {
                std::thread::scope(|s| {
                    let (made, text) = (&made, &text);
                    let all: Vec<_> = (0..KINDS).map(|k| s.spawn(move || made(name, text, layout, &of_kind(k)))).collect();
                    all.into_iter().map(|t| t.join().unwrap_or_else(|_| Err("colour.comp: its compiler gave up".into()))).collect()
                })
            } else {
                made(name, &text, layout, &[]).map(|p| vec![p])
            };
            self.texts.insert(name, text);
            match result {
                Ok(mut all) => {
                    match name {
                        "sort" => self.sort = all.pop(),
                        "relief" => self.relief = all.pop(),
                        _ => self.colour = all,
                    }
                    done.push(name);
                }
                Err(e) => errors.push(e),
            }
        }
        if let Some(all) = squares {
            self.squares = all;
        }
        (done, errors)
    }

    pub fn ready(&self, size: [u32; 2]) -> bool {
        let there = if self.by == By::Compute { self.relief.is_some() && self.colour.len() == KINDS } else { self.squares.len() == KINDS };
        there && self.sort.is_some() && self.lists.as_ref().is_some_and(|l| l.size == size)
    }

    /// The colours of every pixel of the land that crosses no edge (by compute, its relief before them), `into` the land's colour where `marks` let it.
    pub fn draw(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        shared: &[wgpu::BindGroup; 3],
        into: Option<wgpu::RenderPassColorAttachment<'_>>,
        marks: [Option<wgpu::RenderPassDepthStencilAttachment<'_>>; 2],
        mut times: Option<&mut Times>,
    ) {
        let (Some(lists), Some(sort)) = (&self.lists, &self.sort) else { return };
        encoder.copy_buffer_to_buffer(&self.fresh, 0, &self.counts, 0, 16);
        encoder.copy_buffer_to_buffer(&self.fresh, 16, &self.starts, 0, 12 * KINDS as u64);
        let [x, y] = lists.size.map(|v| v.div_ceil(8));
        let mut pass = |name: &'static str, own: &wgpu::BindGroup, run: &dyn Fn(&mut wgpu::ComputePass<'_>)| {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor { label: Some(name), timestamp_writes: times.as_deref_mut().map(|t| t.computing(name)) });
            for (k, g) in shared.iter().enumerate() {
                pass.set_bind_group(k as u32, g, &[]);
            }
            pass.set_bind_group(3, own, &[]);
            run(&mut pass);
        };
        pass("sort", &lists.sort, &|p| {
            p.set_pipeline(sort);
            p.dispatch_workgroups(x, y, 1);
        });
        if self.by == By::Tiles {
            encoder.copy_buffer_to_buffer(&self.fresh, 64, &self.drawn, 0, 64);
            for k in 0..KINDS as u64 {
                encoder.copy_buffer_to_buffer(&self.counts, 4 * k, &self.drawn, 16 * k + 4, 4);
            }
            let [write, read] = marks;
            let colours = [into];
            for (step, name, into, marks) in [(0, "mark", &colours[..0], write), (1, "colour", &colours[..], read)] {
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some(name),
                    color_attachments: into,
                    depth_stencil_attachment: marks,
                    timestamp_writes: times.as_deref_mut().map(|t| t.drawing(name)),
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                for (k, g) in shared.iter().enumerate() {
                    pass.set_bind_group(k as u32, g, &[]);
                }
                pass.set_bind_group(3, &lists.squares, &[]);
                for (k, by) in self.squares.iter().enumerate() {
                    pass.set_pipeline(&by[step]);
                    pass.set_stencil_reference(1 | (k as u32 + 1) << 2);
                    if step == 0 {
                        pass.draw_indirect(&self.drawn, 16 * k as u64);
                    } else {
                        pass.draw(0..3, 0..1);
                    }
                }
            }
            return;
        }
        let Some(relief) = &self.relief else { return };
        pass("relief", &lists.relief, &|p| {
            p.set_pipeline(relief);
            p.dispatch_workgroups(x, y, 1);
        });
        pass("colour", &lists.colour, &|p| {
            for (k, by) in self.colour.iter().enumerate() {
                p.set_pipeline(by);
                p.dispatch_workgroups_indirect(&self.starts, 12 * k as u64);
            }
        });
    }
}
