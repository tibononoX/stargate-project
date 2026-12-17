//! The land coloured once a pixel from high up, and the sky behind it: glLandOnce.ts and glTrial.ts `landOnce`, pass by pass.
//!
//! 1. `pack`: the land's pieces into a buffer of what its colour needs (68 bytes a pixel), depth and stencil with it.
//! 2. `classify`: the squares of four pixels that cross an edge marked.
//! 3. `relief`, 4. `colour`: the rest, once a pixel.
//! 5. `edges`: the marked squares on their own triangles, by the near land's program and the far land's.
//! 6. `copy`: the land laid into the view by its pieces, four samples a pixel. 7. `sky`: behind it, the samples made one.
//!
//! Every picture's first row is its lowest, as in WebGL, so that pixels, squares of four and derivatives are the same ones; `show` turns it over.

use std::collections::{BTreeMap, HashMap};
use std::future::Future;

use crate::Files;
use crate::camera::{Camera, air_reach};
use crate::set::{self, Bound, Given, Set, What};
use crate::tiles::{Pictures, Tiles};
use crate::times::Times;
use crate::view::View;

pub(crate) const DEPTH: wgpu::TextureFormat = wgpu::TextureFormat::Depth24PlusStencil8;
pub(crate) const COLOUR: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
/// The smallest step from one draw's numbers to the next.
const STEP: u64 = 256;

/// How the shaders are made.
#[derive(Clone, Default)]
pub struct Making {
    /// Without the checks a page must have (each index within its list, each loop ended): only for shaders that are ours.
    pub unchecked: bool,
    /// Changes the text of each, so that no compiler kept it: what a first start takes.
    pub salt: Option<u32>,
    /// One after another, not all at once: how long each takes alone.
    pub one_by_one: bool,
    /// How the land's colours are worked out where no edge crosses them (tiles.rs).
    pub tiles: By,
}

/// How the land is coloured once a pixel: by a triangle over the window, as the game does; by tiles sorted by what they need, drawn as squares; or the same
/// tiles by compute, its relief too.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum By {
    #[default]
    Window,
    Tiles,
    Compute,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub enum Pass {
    Pack,
    Classify,
    Relief,
    Colour,
    Near,
    Far,
    Copy,
    Sky,
    Air,
}
pub const PASSES: [Pass; 9] = [Pass::Air, Pass::Pack, Pass::Classify, Pass::Relief, Pass::Colour, Pass::Near, Pass::Far, Pass::Copy, Pass::Sky];

impl Pass {
    pub fn name(self) -> &'static str {
        match self {
            Pass::Pack => "pack",
            Pass::Classify => "classify",
            Pass::Relief => "relief",
            Pass::Colour => "colour",
            Pass::Near => "near",
            Pass::Far => "far",
            Pass::Copy => "copy",
            Pass::Sky => "sky",
            Pass::Air => "air",
        }
    }
    /// Its two shaders' files; its vertices' none: a triangle over the window.
    fn shaders(self) -> (Option<&'static str>, &'static str) {
        match self {
            Pass::Pack => (Some("pack.vert"), "pack.frag"),
            Pass::Classify => (None, "classify.frag"),
            Pass::Relief => (None, "relief.frag"),
            Pass::Colour => (None, "colour.frag"),
            Pass::Near => (Some("land.vert"), "near.frag"),
            Pass::Far => (Some("land.vert"), "far.frag"),
            Pass::Copy => (Some("copy.vert"), "copy.frag"),
            Pass::Sky => (Some("sky.vert"), "sky.frag"),
            Pass::Air => (None, "air.frag"),
        }
    }
    fn set(self) -> usize {
        match self {
            Pass::Sky => 1,
            Pass::Air => 2,
            _ => 0,
        }
    }
}

/// The sets of passes that share their groups: the air's on a world that has some.
const SETS: [&str; 3] = ["land", "sky", "air"];

const FULL: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
  return vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0);
}
";

/// The frame's own pictures, made as the window needs them.
struct Buffers {
    size: [u32; 2],
    g: [wgpu::TextureView; 4],
    g_all: wgpu::TextureView,
    w: wgpu::TextureView,
    n: wgpu::TextureView,
    a: wgpu::TextureView,
    depth: wgpu::TextureView,
    depth_read: wgpu::TextureView,
    marks: wgpu::TextureView,
    four: wgpu::TextureView,
    four_depth: wgpu::TextureView,
    /// The view itself, one sample a pixel.
    out: wgpu::Texture,
    out_view: wgpu::TextureView,
    bytes: u64,
}

impl Buffers {
    fn new(device: &wgpu::Device, [w, h]: [u32; 2]) -> Buffers {
        let mut bytes = 0;
        let mut texture = |label: &str, format: wgpu::TextureFormat, layers: u32, samples: u32, each: u64, usage: wgpu::TextureUsages| {
            bytes += u64::from(w) * u64::from(h) * u64::from(layers) * u64::from(samples) * each;
            device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: layers },
                mip_level_count: 1,
                sample_count: samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
                texture_binding_view_dimension: None,
            })
        };
        let read = wgpu::TextureUsages::TEXTURE_BINDING;
        let whole = |t: &wgpu::Texture| t.create_view(&Default::default());
        let g = texture("what the land's colour needs", wgpu::TextureFormat::Rgba32Uint, 4, 1, 16, read);
        let depth = texture("the land's depth", DEPTH, 1, 1, 4, read);
        let out = texture("the view", COLOUR, 1, 1, 4, read | wgpu::TextureUsages::COPY_SRC);
        let w_ = texture("the land's 1/w", wgpu::TextureFormat::R32Uint, 1, 1, 4, read);
        let n = texture("the land's normal", wgpu::TextureFormat::R32Uint, 1, 1, 4, read | wgpu::TextureUsages::STORAGE_BINDING);
        let a = texture("the land's colour", COLOUR, 1, 1, 4, read | wgpu::TextureUsages::STORAGE_BINDING);
        let four = texture("the view, four samples", COLOUR, 1, 4, 4, wgpu::TextureUsages::empty());
        let four_depth = texture("the view's depth", DEPTH, 1, 4, 4, wgpu::TextureUsages::empty());
        Buffers {
            size: [w, h],
            g: std::array::from_fn(|k| {
                g.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: k as u32,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            }),
            g_all: whole(&g),
            w: whole(&w_),
            n: whole(&n),
            a: whole(&a),
            depth: whole(&depth),
            depth_read: depth.create_view(&wgpu::TextureViewDescriptor { aspect: wgpu::TextureAspect::DepthOnly, ..Default::default() }),
            marks: depth.create_view(&wgpu::TextureViewDescriptor { aspect: wgpu::TextureAspect::StencilOnly, ..Default::default() }),
            four: whole(&four),
            four_depth: whole(&four_depth),
            out_view: whole(&out),
            out,
            bytes,
        }
    }
}

struct Groups {
    layouts: [wgpu::BindGroupLayout; 3],
    bound: [wgpu::BindGroup; 3],
}

pub struct Land {
    pub view: View,
    making: Making,
    pub sets: Vec<Set>,
    groups: Vec<Groups>,
    texts: HashMap<String, String>,
    pipelines: BTreeMap<Pass, wgpu::RenderPipeline>,
    own_layouts: BTreeMap<Pass, (Bound, wgpu::BindGroupLayout)>,
    own: BTreeMap<Pass, wgpu::BindGroup>,
    draws: wgpu::Buffer,
    buffers: Buffers,
    /// The eye the view was taken by, the eye now; whether the air's picture is another's.
    first: First,
    eye: Option<(Camera, [u32; 2])>,
    climbed: bool,
    tiles: Option<Tiles>,
    show: wgpu::RenderPipeline,
    shown: wgpu::BindGroup,
    /// How long each pass took to make, ms: its text read and checked; compiled.
    pub made: BTreeMap<Pass, [f64; 2]>,
    /// And all of them, as they were last made, ms.
    pub took: f64,
}

/// What changes as the eye moves, as it was where the view was taken.
struct First {
    see: Vec<[f32; 16]>,
    lift: [f32; 3],
    /// Its axes on the planet (`u_eyeFrame`), a column each.
    frame: [[f32; 3]; 3],
    globe: [f32; 4],
    air: [f32; 4],
    radius: f32,
}

/// A future that is there at once, as the card's answers are outside a page.
pub(crate) fn now<F: Future>(f: F) -> Option<F::Output> {
    let mut f = std::pin::pin!(f);
    match f.as_mut().poll(&mut std::task::Context::from_waker(std::task::Waker::noop())) {
        std::task::Poll::Ready(v) => Some(v),
        std::task::Poll::Pending => None,
    }
}

impl First {
    fn of(view: &View, set: &Set) -> Result<First, String> {
        let get = |name: &str, n: usize| -> Result<Vec<f32>, String> {
            let place = set.places.iter().find(|p| p.name == name).ok_or(format!("{name} is not in the frame"))?;
            Ok(view.frames["land"][place.at..place.at + 4 * n].chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect())
        };
        let four = |v: Vec<f32>| [v[0], v[1], v[2], v[3]];
        let (lift, frame) = (get("u_lift", 3)?, get("u_eyeFrame", 12)?);
        Ok(First {
            see: view.halves.iter().map(|h| h.see).collect(),
            lift: [lift[0], lift[1], lift[2]],
            frame: std::array::from_fn(|c| [frame[4 * c], frame[4 * c + 1], frame[4 * c + 2]]),
            globe: four(get("u_globe", 4)?),
            air: get("u_farAir", 4).map_or([0.0, 1.0, 1.0, 0.0], four),
            radius: view.radius,
        })
    }
}

/// What a set's shared groups are bound to: the view's own.
fn of_view<'a>(view: &'a View, set: &str, what: &What) -> Result<Given<'a>, String> {
    match what {
        What::Numbers(name) => {
            view.numbers.get(if name == "frame" { set } else { name }).or(view.numbers.get(&format!("{set}.{name}"))).map(Given::Buffer).ok_or(format!("{name} is not in the view"))
        }
        What::List(name) => view.numbers.get(name).map(Given::Buffer).ok_or(format!("{name} is not in the view")),
        What::Texture { name, .. } => view.pictures.get(name).map(Given::View).ok_or(format!("{name} is not in the view")),
        _ => Err("a draw's own in a shared group".into()),
    }
}

impl Land {
    /// `shaders`: the folder of every kind of world's; `files`: the view's own. `clock`: ms, the program's.
    pub fn new(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shaders: &(dyn Files + Sync),
        files: &dyn Files,
        target: wgpu::TextureFormat,
        making: Making,
        clock: &(dyn Fn() -> f64 + Sync),
    ) -> Result<Land, String> {
        let view = View::new(device, queue, files)?;
        let read = |name: &str| shaders.text(&format!("{}/{name}", view.kind));
        let mut sets = vec![Set::read(&read("land.txt")?)?, Set::read(&read("sky.txt")?)?];
        if view.frames.contains_key("air") {
            sets.push(Set::read(&read("air.txt")?)?);
        }
        let groups = |k: usize, name: &str| -> Result<Groups, String> {
            let layouts: [wgpu::BindGroupLayout; 3] = std::array::from_fn(|g| set::layout(device, name, &sets[k].shared[g]));
            let mut bound = Vec::new();
            for (layout, shared) in layouts.iter().zip(&sets[k].shared) {
                bound.push(set::group(device, name, layout, shared, &|what| of_view(&view, name, what))?);
            }
            Ok(Groups { layouts, bound: bound.try_into().map_err(|_| "three groups")? })
        };
        let groups = (0..sets.len()).map(|k| groups(k, SETS[k])).collect::<Result<Vec<_>, _>>()?;
        let first = First::of(&view, &sets[0])?;
        let draws = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("draws"),
            size: STEP * view.halves.len() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let buffers = Buffers::new(device, view.size);
        let show = showing(device, target);
        let shown = shown(device, &show, &buffers);
        let can = making.tiles == By::Tiles || making.tiles == By::Compute && device.features().contains(wgpu::Features::SUBGROUP);
        let tiles = can.then(|| Tiles::new(device, &sets[0], making.tiles));
        let mut land = Land {
            first,
            eye: None,
            climbed: false,
            tiles,
            view,
            making,
            sets,
            groups,
            texts: HashMap::new(),
            pipelines: BTreeMap::new(),
            own_layouts: BTreeMap::new(),
            own: BTreeMap::new(),
            draws,
            buffers,
            show,
            shown,
            made: BTreeMap::new(),
            took: 0.0,
        };
        for pass in land.passes() {
            let (v, f) = pass.shaders();
            let bound = land.sets[pass.set()].own_of(&[v.unwrap_or(""), f]);
            let layout = set::layout(device, pass.name(), &bound);
            land.own_layouts.insert(pass, (bound, layout));
        }
        land.bind_own(device, queue)?;
        land.seen(queue);
        let (_, errors) = land.load(device, shaders, clock);
        if errors.is_empty() { Ok(land) } else { Err(errors.join("\n")) }
    }

    /// Whether any of its pieces is near: from high up none is, and their program is not made.
    fn has_near(&self) -> bool {
        self.view.halves.iter().any(|h| h.near > 0)
    }
    fn passes(&self) -> Vec<Pass> {
        // (Coloured by tiles, not by the triangle over the window too.)
        let tiled = self.tiles.is_some();
        PASSES
            .into_iter()
            .filter(|p| match p {
                Pass::Near => self.has_near(),
                Pass::Air => self.sets.len() > 2,
                Pass::Colour => !tiled,
                Pass::Relief => !tiled || self.making.tiles != By::Compute,
                _ => true,
            })
            .collect()
    }

    /// What the passes of a frame read of one another.
    fn bind_own(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) -> Result<(), String> {
        let b = &self.buffers;
        for (pass, (bound, layout)) in &self.own_layouts {
            let given = |what: &What| match what {
                What::Draw => Ok(Given::Part(&self.draws, 64)),
                What::Texture { name, .. } => Ok(Given::View(match name.as_str() {
                    "u_w" => &b.w,
                    "u_g" => &b.g_all,
                    "u_onceN" => &b.n,
                    "u_onceColor" => &b.a,
                    "u_onceDepth" => &b.depth_read,
                    _ => self.view.pictures.get(name).ok_or(format!("{name} is not in the view"))?,
                })),
                _ => Err(format!("{}: {what:?} in its own group", pass.name())),
            };
            self.own.insert(*pass, set::group(device, pass.name(), layout, bound, &given)?);
        }
        if let Some(t) = &mut self.tiles {
            t.fit(device, queue, b.size, &Pictures { g: &b.g_all, marks: &b.marks, normal: &b.n, colour: &b.a })?;
        }
        Ok(())
    }

    /// One of the frame's numbers given to the card.
    fn tell(&self, queue: &wgpu::Queue, set: usize, name: &str, values: &[f32]) {
        if let (Some(place), Some(block)) = (self.sets.get(set).and_then(|s| s.places.iter().find(|p| p.name == name)), self.view.numbers.get(SETS[set])) {
            let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
            queue.write_buffer(block, place.at as u64, &bytes);
        }
    }

    /// How high the eye was over its sea's level where the view was taken, m.
    pub fn height(&self) -> f32 {
        self.first.globe[1] * self.first.radius
    }

    /// Seen from there on: the pieces, what they are lit and coloured by as the eye's place changes it, the sky's ways (camera.rs: what is not).
    pub fn look(&mut self, queue: &wgpu::Queue, eye: &Camera) {
        let size = self.buffers.size;
        if self.eye == Some((*eye, size)) {
            return;
        }
        let was = self.eye.map(|(e, _)| e.at).unwrap_or_default();
        self.eye = Some((*eye, size));
        let tall = size[1] as f32 / size[0] as f32;
        for (half, see) in self.view.halves.iter_mut().zip(&self.first.see) {
            half.see = eye.see(see, tall);
        }
        self.seen(queue);
        self.tell(queue, 1, "u_way", &eye.way(tall));
        if eye.at == was {
            return;
        }
        // (The pieces moved the other way, and back where their places on the planet are read from.)
        let f = &self.first;
        let by: [f32; 3] = std::array::from_fn(|r| (0..3).map(|c| f.frame[c][r] * eye.at[c]).sum());
        let pieces: Vec<u8> = self.view.pieces.iter().enumerate().flat_map(|(k, v)| if (12..15).contains(&(k % 16)) { v - by[k % 16 - 12] } else { *v }.to_le_bytes()).collect();
        for half in &self.view.halves {
            queue.write_buffer(&half.pieces, 0, &pieces[..pieces.len().min(half.pieces.size() as usize)]);
        }
        self.tell(queue, 0, "u_lift", &std::array::from_fn::<f32, 3, _>(|k| f.lift[k] + by[k]));
        let globe = [f.globe[0], f.globe[1] + eye.at[1] / f.radius, f.globe[2], f.globe[3]];
        let [near, far] = air_reach(globe[1] * f.radius, f.radius);
        for set in 0..self.sets.len() {
            self.tell(queue, set, "u_globe", &globe);
        }
        self.tell(queue, 0, "u_farAir", &[near, far, f.air[2], f.air[3]]);
        self.tell(queue, 2, "u_farAir", &[near, far, 1.0 / f.air[2].max(1e-6), 1.0]);
        self.climbed = self.sets.len() > 2;
    }

    /// How each part of the depth is seen, given to the card.
    pub fn seen(&self, queue: &wgpu::Queue) {
        for (k, half) in self.view.halves.iter().enumerate() {
            let bytes: Vec<u8> = half.see.iter().flat_map(|v| v.to_le_bytes()).collect();
            queue.write_buffer(&self.draws, STEP * k as u64, &bytes);
        }
    }

    pub fn size(&self) -> [u32; 2] {
        self.buffers.size
    }
    pub fn resize(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, size: [u32; 2]) -> Result<(), String> {
        if size != self.buffers.size && size[0] > 0 && size[1] > 0 {
            self.buffers = Buffers::new(device, size);
            self.shown = shown(device, &self.show, &self.buffers);
            self.bind_own(device, queue)?;
        }
        Ok(())
    }
    /// What the view's data and the frame's pictures take on the card, bytes.
    pub fn bytes(&self) -> [u64; 2] {
        [self.view.bytes, self.buffers.bytes]
    }
    /// The view as it was last drawn, its first row the lowest.
    pub fn picture(&self) -> &wgpu::Texture {
        &self.buffers.out
    }

    /// The passes whose text is not the one they were made from made again, each on a thread of its own; those that fail left as they were, with what is
    /// wrong. Answers which were made.
    pub fn load(&mut self, device: &wgpu::Device, shaders: &(dyn Files + Sync), clock: &(dyn Fn() -> f64 + Sync)) -> (Vec<&'static str>, Vec<String>) {
        let began = clock();
        let mut errors = Vec::new();
        let mut todo = Vec::new();
        for pass in self.passes() {
            let (v, f) = pass.shaders();
            let all = || -> Result<(String, String), String> {
                let read = |name: &str| shaders.text(&format!("{}/{name}.wgsl", self.view.kind));
                let shared = read(SETS[pass.set()])?;
                let vertex = match v {
                    Some(v) => format!("{shared}\n{}", read(v)?),
                    None => FULL.to_string(),
                };
                let mut fragment = format!("{shared}\n{}", read(f)?);
                if let Some(salt) = self.making.salt {
                    fragment = salted(&fragment, salt);
                }
                Ok((vertex, fragment))
            };
            match all() {
                Ok((vertex, fragment)) => {
                    let key = format!("{vertex}\n{fragment}");
                    if self.texts.get(pass.name()) != Some(&key) {
                        todo.push((pass, vertex, fragment));
                        self.texts.insert(pass.name().into(), key);
                    }
                }
                Err(e) => errors.push(e),
            }
        }
        let this = &*self;
        // (A page's WebAssembly has no threads unless it is built for them.)
        let made: Vec<_> = if this.making.one_by_one || cfg!(target_arch = "wasm32") {
            todo.iter().map(|(pass, v, f)| (*pass, this.pipeline(device, *pass, v, f, clock))).collect()
        } else {
            std::thread::scope(|s| {
                let all: Vec<_> = todo.iter().map(|(pass, v, f)| (*pass, s.spawn(move || this.pipeline(device, *pass, v, f, clock)))).collect();
                all.into_iter().map(|(pass, t)| (pass, t.join().unwrap_or_else(|_| Err(format!("{}: its compiler gave up", pass.name()))))).collect()
            })
        };
        let mut done = Vec::new();
        for (pass, result) in made {
            match result {
                Ok((pipeline, took)) => {
                    self.pipelines.insert(pass, pipeline);
                    self.made.insert(pass, took);
                    done.push(pass.name());
                }
                Err(e) => errors.push(e),
            }
        }
        if let Some(t) = &mut self.tiles {
            let (more, wrong) = t.load(device, shaders, &self.view.kind, &self.groups[0].layouts, &self.making);
            done.extend(more);
            errors.extend(wrong);
        }
        self.took = clock() - began;
        (done, errors)
    }

    fn pipeline(&self, device: &wgpu::Device, pass: Pass, vertex: &str, fragment: &str, clock: &(dyn Fn() -> f64 + Sync)) -> Result<(wgpu::RenderPipeline, [f64; 2]), String> {
        let name = pass.name();
        let from = clock();
        let (v, f) = (module(device, name, vertex, self.making.unchecked)?, module(device, name, fragment, self.making.unchecked)?);
        let read = clock();
        let groups = &self.groups[pass.set()];
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some(name),
            bind_group_layouts: &[Some(&groups.layouts[0]), Some(&groups.layouts[1]), Some(&groups.layouts[2]), Some(&self.own_layouts[&pass].1)],
            immediate_size: 0,
        });
        let pieces = matches!(pass, Pass::Pack | Pass::Near | Pass::Far | Pass::Copy);
        let buffers = [
            Some(wgpu::VertexBufferLayout { array_stride: 8, step_mode: wgpu::VertexStepMode::Vertex, attributes: &wgpu::vertex_attr_array![0 => Float32x2] }),
            Some(wgpu::VertexBufferLayout {
                array_stride: 64,
                step_mode: wgpu::VertexStepMode::Instance,
                attributes: &wgpu::vertex_attr_array![1 => Float32x4, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4],
            }),
        ];
        let stencil = |compare, pass_op, write_mask| {
            let face = wgpu::StencilFaceState { compare, fail_op: wgpu::StencilOperation::Keep, depth_fail_op: wgpu::StencilOperation::Keep, pass_op };
            wgpu::StencilState { front: face, back: face, read_mask: 0xff, write_mask }
        };
        use wgpu::{CompareFunction as C, StencilOperation as S};
        // (The edges a hair nearer than the buffer's depth, so that its own nearest passes and nothing behind it.)
        let (write, compare, stencil, bias) = match pass {
            Pass::Pack => (true, C::LessEqual, stencil(C::Always, S::Replace, 0xff), [0, 0]),
            Pass::Classify => (false, C::Always, stencil(C::Always, S::Replace, 0xff), [0, 0]),
            Pass::Relief | Pass::Colour => (false, C::Always, stencil(C::Equal, S::Keep, 0), [0, 0]),
            Pass::Near | Pass::Far => (false, C::LessEqual, stencil(C::Equal, S::Keep, 0), [-2, -1]),
            Pass::Copy | Pass::Sky | Pass::Air => (true, C::LessEqual, wgpu::StencilState::default(), [0, 0]),
        };
        let one = |format| Some(wgpu::ColorTargetState { format, blend: None, write_mask: wgpu::ColorWrites::ALL });
        let targets: Vec<Option<wgpu::ColorTargetState>> = match pass {
            Pass::Pack => [wgpu::TextureFormat::Rgba32Uint; 4].into_iter().chain([wgpu::TextureFormat::R32Uint]).map(one).collect(),
            Pass::Classify => vec![],
            Pass::Relief => vec![one(wgpu::TextureFormat::R32Uint)],
            Pass::Air => vec![one(wgpu::TextureFormat::Rgba16Float)],
            _ => vec![one(COLOUR)],
        };
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let inner = device.push_error_scope(wgpu::ErrorFilter::Internal);
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(name),
            layout: Some(&layout),
            vertex: wgpu::VertexState { module: &v, entry_point: Some("vs"), compilation_options: Default::default(), buffers: if pieces { &buffers } else { &[] } },
            primitive: wgpu::PrimitiveState {
                topology: if pass == Pass::Sky { wgpu::PrimitiveTopology::TriangleStrip } else { wgpu::PrimitiveTopology::TriangleList },
                ..Default::default()
            },
            depth_stencil: (pass != Pass::Air).then(|| wgpu::DepthStencilState {
                format: DEPTH,
                depth_write_enabled: Some(write),
                depth_compare: Some(compare),
                stencil,
                bias: wgpu::DepthBiasState { constant: bias[0], slope_scale: bias[1] as f32, clamp: 0.0 },
            }),
            multisample: wgpu::MultisampleState { count: if matches!(pass, Pass::Copy | Pass::Sky) { 4 } else { 1 }, ..Default::default() },
            fragment: Some(wgpu::FragmentState { module: &f, entry_point: Some("fs"), compilation_options: Default::default(), targets: &targets }),
            multiview_mask: None,
            cache: None,
        });
        for e in [now(inner.pop()), now(scope.pop())] {
            if let Some(Some(e)) = e {
                return Err(format!("{name}: {e}"));
            }
        }
        Ok((pipeline, [read - from, clock() - read]))
    }

    /// The land's pieces by one program, in each part of the depth; `near`: the near ones alone, the far ones alone, or all.
    fn pieces(&self, pass: &mut wgpu::RenderPass<'_>, by: Pass, near: Option<bool>) {
        pass.set_pipeline(&self.pipelines[&by]);
        for (k, half) in self.view.halves.iter().enumerate() {
            let [w, h] = self.buffers.size;
            pass.set_viewport(0.0, 0.0, w as f32, h as f32, half.range[0], half.range[1]);
            pass.set_bind_group(3, &self.own[&by], &[(STEP * k as u64) as u32]);
            pass.set_vertex_buffer(0, self.view.grid.slice(..));
            pass.set_vertex_buffer(1, half.pieces.slice(..));
            pass.set_index_buffer(self.view.index.slice(..), wgpu::IndexFormat::Uint16);
            let (first, parts, last) = (half.first, half.first + half.near, half.first + half.all);
            pass.draw_indexed(
                0..self.view.corners,
                0,
                match near {
                    Some(true) => first..parts,
                    Some(false) => parts..last,
                    None => first..last,
                },
            );
        }
    }

    /// One frame, into `target` if it is to be shown.
    pub fn draw(&mut self, encoder: &mut wgpu::CommandEncoder, target: Option<&wgpu::TextureView>, mut times: Option<&mut Times>) {
        if std::mem::take(&mut self.climbed) {
            let air = &self.view.pictures["u_farAirs"];
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("air"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: air, depth_slice: None, resolve_target: None, ops: Default::default() })],
                timestamp_writes: times.as_deref_mut().map(|t| t.drawing("air")),
                ..Default::default()
            });
            for (k, g) in self.groups[2].bound.iter().enumerate() {
                pass.set_bind_group(k as u32, g, &[]);
            }
            pass.set_pipeline(&self.pipelines[&Pass::Air]);
            pass.set_bind_group(3, &self.own[&Pass::Air], &[]);
            pass.draw(0..3, 0..1);
        }
        let b = &self.buffers;
        let clear = wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT);
        let keep = wgpu::StoreOp::Store;
        fn onto(view: &wgpu::TextureView, load: wgpu::LoadOp<wgpu::Color>) -> Option<wgpu::RenderPassColorAttachment<'_>> {
            Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })
        }
        // (The land's depth read only, its stencil written or not.)
        let marks = |write: bool| {
            Some(wgpu::RenderPassDepthStencilAttachment {
                view: &b.depth,
                depth_ops: None,
                stencil_ops: write.then_some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store }),
            })
        };
        fn shared(pass: &mut wgpu::RenderPass<'_>, groups: &Groups) {
            for (k, g) in groups.bound.iter().enumerate() {
                pass.set_bind_group(k as u32, g, &[]);
            }
        }
        macro_rules! pass {
            ($name:expr, $colours:expr, $depth:expr) => {{
                let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some($name),
                    color_attachments: $colours,
                    depth_stencil_attachment: $depth,
                    timestamp_writes: times.as_deref_mut().map(|t| t.drawing($name)),
                    occlusion_query_set: None,
                    multiview_mask: None,
                });
                shared(&mut pass, &self.groups[0]);
                pass
            }};
        }
        {
            let into: Vec<_> = b.g.iter().chain([&b.w]).map(|v| onto(v, clear)).collect();
            let depth = Some(wgpu::RenderPassDepthStencilAttachment {
                view: &b.depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: keep }),
                stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store: keep }),
            });
            let mut pass = pass!("pack", &into, depth);
            pass.set_stencil_reference(1);
            self.pieces(&mut pass, Pass::Pack, None);
        }
        let tiles = self.tiles.as_ref().filter(|t| t.ready(b.size));
        for (by, into, mark) in [(Pass::Classify, None, 2), (Pass::Relief, Some(&b.n), 1), (Pass::Colour, Some(&b.a), 1)] {
            if by == Pass::Colour && tiles.is_some() || by == Pass::Relief && self.making.tiles == By::Compute && tiles.is_some() {
                continue;
            }
            let into: Vec<_> = into.map(|v| onto(v, clear)).into_iter().collect();
            let mut pass = pass!(by.name(), &into, marks(by == Pass::Classify));
            pass.set_stencil_reference(mark);
            pass.set_pipeline(&self.pipelines[&by]);
            pass.set_bind_group(3, &self.own[&by], &[]);
            pass.draw(0..3, 0..1);
        }
        if let Some(t) = tiles {
            t.draw(encoder, &self.groups[0].bound, onto(&b.a, clear), [marks(true), marks(false)], times.as_deref_mut());
        }
        {
            let mut pass = pass!("edges", &[onto(&b.a, wgpu::LoadOp::Load)], marks(false));
            pass.set_stencil_reference(2);
            if self.has_near() {
                self.pieces(&mut pass, Pass::Near, Some(true));
            }
            self.pieces(&mut pass, Pass::Far, Some(false));
        }
        {
            let depth = Some(wgpu::RenderPassDepthStencilAttachment {
                view: &b.four_depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: keep }),
                stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store: wgpu::StoreOp::Discard }),
            });
            let mut pass = pass!("copy", &[onto(&b.four, clear)], depth);
            self.pieces(&mut pass, Pass::Copy, None);
        }
        {
            let mut colour = onto(&b.four, wgpu::LoadOp::Load).unwrap();
            colour.resolve_target = Some(&b.out_view);
            let depth = Some(wgpu::RenderPassDepthStencilAttachment {
                view: &b.four_depth,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Discard }),
                stencil_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0), store: wgpu::StoreOp::Discard }),
            });
            let mut pass = pass!("sky", &[Some(colour)], depth);
            shared(&mut pass, &self.groups[1]);
            pass.set_pipeline(&self.pipelines[&Pass::Sky]);
            pass.set_bind_group(3, &self.own[&Pass::Sky], &[]);
            pass.draw(0..4, 0..1);
        }
        if let Some(target) = target {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: Some("show"), color_attachments: &[onto(target, clear)], ..Default::default() });
            pass.set_pipeline(&self.show);
            pass.set_bind_group(0, &self.shown, &[]);
            pass.draw(0..3, 0..1);
        }
        if let Some(t) = times {
            t.end(encoder);
        }
    }
}

/// A shader read and checked, or what is wrong with it.
pub(crate) fn module(device: &wgpu::Device, name: &str, text: &str, unchecked: bool) -> Result<wgpu::ShaderModule, String> {
    let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
    let descriptor = wgpu::ShaderModuleDescriptor { label: Some(name), source: wgpu::ShaderSource::Wgsl(text.into()) };
    let made = if unchecked {
        // SAFETY: the shaders are our own files, and read only what they are given within its bounds, as the checked ones showed.
        unsafe { device.create_shader_module_trusted(descriptor, wgpu::ShaderRuntimeChecks::unchecked()) }
    } else {
        device.create_shader_module(descriptor)
    };
    match now(scope.pop()) {
        Some(Some(e)) => {
            let told: Vec<String> = now(made.get_compilation_info()).map(|i| i.messages).unwrap_or_default().iter().map(|m| said(m, text)).collect();
            Err(format!("{name}: {}", if told.is_empty() { e.to_string() } else { told.join("\n") }))
        }
        _ => Ok(made),
    }
}

/// What is wrong with a shader, and the line it is in.
fn said(m: &wgpu::CompilationMessage, text: &str) -> String {
    let line = m.location.map(|l| format!("\n  line {}: {}", l.line_number, text.lines().nth(l.line_number as usize - 1).unwrap_or("").trim())).unwrap_or_default();
    format!("{}{line}", m.message)
}

/// A shader's text changed in what it answers, by less than can be seen: no compiler, ours or the card's, has kept it.
pub(crate) fn salted(text: &str, salt: u32) -> String {
    let n = salt % 1_000_000 + 7;
    text.replace("  return o;\n}", &format!("  return o + {:.12};\n}}", f64::from(n) * 1e-12))
        .replace("textureStore(into, p, o);", &format!("textureStore(into, p, o + {:.12});", f64::from(n) * 1e-12))
        .replace("return Out(o);", &if text.contains("o: vec4f") { format!("return Out(o + {:.12});", f64::from(n) * 1e-12) } else { "return Out(o);".into() })
        .replace("fn wAt(p: vec2i) -> f32 {", &format!("fn wAt(p: vec2i) -> f32 {{\n  if (p.x == -{n}) {{ return 0.5; }}"))
        .replace("fn fromG() {", &format!("fn fromG() {{\n  if (gl_FragCoord.x < -{n}.0) {{ return; }}"))
        .replace("fn slopesAt(slot: i32, t: vec2f) -> vec4f {", &format!("fn slopesAt(slot: i32, t: vec2f) -> vec4f {{\n  if (t.x < -{n}.0) {{ return vec4f(0.0); }}"))
}

fn showing(device: &wgpu::Device, target: wgpu::TextureFormat) -> wgpu::RenderPipeline {
    // (The view's colours are as they are to be shown: a target that would brighten them is given what it brightens back to them.)
    let back = if target.remove_srgb_suffix() != target { "select(c / 12.92, pow((c + 0.055) / 1.055, vec3f(2.4)), c > vec3f(0.04045))" } else { "c" };
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("show"),
        source: wgpu::ShaderSource::Wgsl(
            format!(
                "{FULL}
@group(0) @binding(0) var view: texture_2d<f32>;
@fragment fn fs(@builtin(position) at: vec4f) -> @location(0) vec4f {{
  let size = vec2i(textureDimensions(view));
  let c = textureLoad(view, vec2i(i32(at.x), size.y - 1 - i32(at.y)), 0).rgb;
  return vec4f({back}, 1.0);
}}"
            )
            .into(),
        ),
    });
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("show"),
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: None, compilation_options: Default::default(), buffers: &[] },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState { module: &module, entry_point: None, compilation_options: Default::default(), targets: &[Some(target.into())] }),
        multiview_mask: None,
        cache: None,
    })
}
fn shown(device: &wgpu::Device, show: &wgpu::RenderPipeline, b: &Buffers) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("show"),
        layout: &show.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&b.out_view) }],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_salted_shader_is_another() {
        let text = "var<private> o: vec4f;\nfn fromG() {\n}\nreturn Out(o);";
        assert_ne!(salted(text, 1), text);
        assert_ne!(salted(text, 1), salted(text, 2));
    }
}
