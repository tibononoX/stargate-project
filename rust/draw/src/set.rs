//! What a set of passes is bound to, read from `land.txt` or `sky.txt` beside its shaders (rust/tools/makeShaders.mjs), and the layouts made of it.
//! Four groups, by how often they change: 0 the frame and the world, 1 the land's data, 2 the air and the light, 3 the pass's and the draw's own.

use std::collections::BTreeMap;

/// One thing bound.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    /// A block of numbers, by its name: `frame`, or one of the game's own.
    Numbers(String),
    /// Where the pieces are drawn from, told anew for each draw.
    Draw,
    /// A list of numbers.
    List(String),
    /// A texture: its name, its shape and what it holds, whether it is read between its pixels.
    Texture {
        name: String,
        shape: wgpu::TextureViewDimension,
        of: wgpu::TextureSampleType,
    },
    /// A picture a compute pass writes into.
    Into {
        name: String,
        format: wgpu::TextureFormat,
    },
    Sampler {
        near: [wgpu::FilterMode; 2],
        mip: wgpu::FilterMode,
        round: [wgpu::AddressMode; 2],
        shadow: bool,
        smooth: bool,
        aniso: u16,
    },
}

/// Where one of the frame's numbers lies in its block.
#[derive(Clone, Debug)]
pub struct Place {
    pub name: String,
    pub of: String,
    pub count: usize,
    pub at: usize,
}

pub type Bound = BTreeMap<u32, What>;

#[derive(Default)]
pub struct Set {
    /// Its frame's block, bytes, and what lies where in it.
    pub bytes: usize,
    pub places: Vec<Place>,
    /// Groups 0 to 2, the same for every pass.
    pub shared: [Bound; 3],
    /// Group 3, by pass ("colour.frag").
    pub own: BTreeMap<String, Bound>,
}

impl Set {
    pub fn read(text: &str) -> Result<Set, String> {
        let mut set = Set::default();
        let mut pass: Option<String> = None;
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            let number = |k: usize| w.get(k).and_then(|v| v.parse::<usize>().ok()).ok_or(format!("a number: {line}"));
            match w.first() {
                Some(&"block") => set.bytes = number(1)?,
                Some(&"at") => set.places.push(Place { name: w[1].into(), of: w[2].into(), count: number(3)?, at: number(4)? }),
                Some(&"pass") => {
                    pass = Some(w[1].into());
                    set.own.insert(w[1].into(), Bound::new());
                }
                Some(&"bind") => {
                    let (group, binding) = (number(1)?, number(2)? as u32);
                    let what = what(&w[3..]).ok_or(format!("what is bound: {line}"))?;
                    let into = match &pass {
                        Some(p) if group == 3 => set.own.get_mut(p).unwrap(),
                        _ => set.shared.get_mut(group).ok_or(format!("a group: {line}"))?,
                    };
                    into.insert(binding, what);
                }
                _ => {}
            }
        }
        Ok(set)
    }

    /// What a pass binds as its own, both its shaders'.
    pub fn own_of(&self, shaders: &[&str]) -> Bound {
        shaders.iter().filter_map(|s| self.own.get(*s)).flatten().map(|(k, v)| (*k, v.clone())).collect()
    }
}

fn what(w: &[&str]) -> Option<What> {
    Some(match w[0] {
        "uniform" => What::Numbers(w[1].into()),
        "draw" => What::Draw,
        "list" => What::List(w[1].into()),
        "into" => What::Into { name: w[1].into(), format: if w[2] == "r32uint" { wgpu::TextureFormat::R32Uint } else { wgpu::TextureFormat::Rgba8Unorm } },
        "texture" => {
            let shape = match w[2] {
                "cube" => wgpu::TextureViewDimension::Cube,
                "2d_array" => wgpu::TextureViewDimension::D2Array,
                _ => wgpu::TextureViewDimension::D2,
            };
            let smooth = *w.last()? == "smooth";
            let of = match (w[2], w[3]) {
                ("depth_2d", _) => wgpu::TextureSampleType::Depth,
                (_, "u32") => wgpu::TextureSampleType::Uint,
                _ => wgpu::TextureSampleType::Float { filterable: smooth },
            };
            What::Texture { name: w[1].into(), shape, of }
        }
        "sampler" => {
            let filter = |s: &str| if s == "nearest" { wgpu::FilterMode::Nearest } else { wgpu::FilterMode::Linear };
            let round = |s: &str| match s {
                "repeat" => wgpu::AddressMode::Repeat,
                "mirror" => wgpu::AddressMode::MirrorRepeat,
                _ => wgpu::AddressMode::ClampToEdge,
            };
            let smooth = w[1] == "smooth";
            let n = w.len();
            // (From its end: how it is read when smaller is one word, or two with its levels. None told: a picture that is not there.)
            let (aniso, shadow) = (w[n - 1].parse().ok()?, w[n - 2] == "shadow");
            let told = &w[2..n - 2];
            let (small, mip, big, s, t) = match told {
                [small, big, s, t] => (*small, "nearest", *big, *s, *t),
                [small, mip, big, s, t] => (*small, *mip, *big, *s, *t),
                _ => ("linear", "nearest", "linear", "clamp", "clamp"),
            };
            What::Sampler { near: [filter(small), filter(big)], mip: filter(mip), round: [round(s), round(t)], shadow, smooth, aniso }
        }
        _ => return None,
    })
}

/// The layout of one group.
pub fn layout(device: &wgpu::Device, label: &str, bound: &Bound) -> wgpu::BindGroupLayout {
    let entries: Vec<wgpu::BindGroupLayoutEntry> = bound
        .iter()
        .map(|(&binding, what)| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: if matches!(what, What::Into { .. }) { wgpu::ShaderStages::COMPUTE } else { wgpu::ShaderStages::VERTEX_FRAGMENT | wgpu::ShaderStages::COMPUTE },
            ty: match what {
                What::Numbers(_) => wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
                What::Draw => wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: true, min_binding_size: wgpu::BufferSize::new(64) },
                What::List(_) => wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: true }, has_dynamic_offset: false, min_binding_size: None },
                What::Into { format, .. } => {
                    wgpu::BindingType::StorageTexture { access: wgpu::StorageTextureAccess::WriteOnly, format: *format, view_dimension: wgpu::TextureViewDimension::D2 }
                }
                What::Texture { shape, of, .. } => wgpu::BindingType::Texture { sample_type: *of, view_dimension: *shape, multisampled: false },
                What::Sampler { shadow: true, .. } => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                What::Sampler { smooth: true, .. } => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                What::Sampler { .. } => wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering),
            },
            count: None,
        })
        .collect();
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some(label), entries: &entries })
}

/// What a group's textures and lists are, when it is bound.
pub enum Given<'a> {
    Buffer(&'a wgpu::Buffer),
    /// One draw's numbers out of a list of them.
    Part(&'a wgpu::Buffer, u64),
    View(&'a wgpu::TextureView),
}

pub fn group<'a>(
    device: &wgpu::Device,
    label: &str,
    layout: &wgpu::BindGroupLayout,
    bound: &Bound,
    given: &dyn Fn(&What) -> Result<Given<'a>, String>,
) -> Result<wgpu::BindGroup, String> {
    let samplers: BTreeMap<u32, wgpu::Sampler> = bound
        .iter()
        .filter_map(|(&k, w)| match w {
            What::Sampler { near, mip, round, shadow, smooth, aniso } => Some((
                k,
                device.create_sampler(&wgpu::SamplerDescriptor {
                    address_mode_u: round[0],
                    address_mode_v: round[1],
                    min_filter: if *smooth { near[0] } else { wgpu::FilterMode::Nearest },
                    mag_filter: if *smooth { near[1] } else { wgpu::FilterMode::Nearest },
                    mipmap_filter: match mip {
                        wgpu::FilterMode::Linear if *smooth => wgpu::MipmapFilterMode::Linear,
                        _ => wgpu::MipmapFilterMode::Nearest,
                    },
                    compare: shadow.then_some(wgpu::CompareFunction::LessEqual),
                    anisotropy_clamp: *aniso,
                    ..Default::default()
                }),
            )),
            _ => None,
        })
        .collect();
    let mut entries = Vec::new();
    for (&binding, what) in bound {
        let resource = match what {
            What::Sampler { .. } => wgpu::BindingResource::Sampler(&samplers[&binding]),
            _ => match given(what)? {
                Given::Buffer(b) => b.as_entire_binding(),
                Given::Part(buffer, size) => wgpu::BindingResource::Buffer(wgpu::BufferBinding { buffer, offset: 0, size: wgpu::BufferSize::new(size) }),
                Given::View(v) => wgpu::BindingResource::TextureView(v),
            },
        };
        entries.push(wgpu::BindGroupEntry { binding, resource });
    }
    Ok(device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some(label), layout, entries: &entries }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_is_bound_where() {
        let set = Set::read("block 32\nat u_land vec3 1 16\nbind 0 0 uniform frame\nbind 1 3 texture u_tiles 2d_array f32 smooth\nbind 2 20 sampler smooth linear linear linear repeat clamp plain 8\npass colour.frag\nbind 3 2 texture u_g 2d_array u32 plain\npass far.frag\n").unwrap();
        assert_eq!((set.bytes, set.places[0].at), (32, 16));
        assert_eq!(set.shared[0][&0], What::Numbers("frame".into()));
        assert!(matches!(&set.shared[1][&3], What::Texture { shape: wgpu::TextureViewDimension::D2Array, of: wgpu::TextureSampleType::Float { filterable: true }, .. }));
        assert!(matches!(
            &set.shared[2][&20],
            What::Sampler { mip: wgpu::FilterMode::Linear, round: [wgpu::AddressMode::Repeat, wgpu::AddressMode::ClampToEdge], aniso: 8, shadow: false, .. }
        ));
        assert!(matches!(&set.own["colour.frag"][&2], What::Texture { of: wgpu::TextureSampleType::Uint, .. }));
        assert!(set.own_of(&["land.vert", "far.frag"]).is_empty());
    }

    #[test]
    fn says_what_it_cannot_read() {
        assert!(Set::read("bind 0 0 nothing").is_err());
        assert!(Set::read("block many").is_err());
    }
}
