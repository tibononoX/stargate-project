//! A world's clouds seen from high up (docs/rust-weather-plan/07): its weather's map, held here, and one pass that lays its clouds over the finished land by its
//! depth (`pass/clouds.wgsl`). Nothing of it is there, and no pass runs, till it is put (the weather's switch).
pub mod columns;
pub mod shapes;

use base::bytemuck::{self, Pod, Zeroable};
use base::jobs::Pool;
use wgpu::util::DeviceExt;
use world::weather::cells::Shower;
use world::weather::systems::Made as Weather;
use world::worlds::Placed;

use columns::Columns;

use crate::scene::Scene;
use crate::weather_map::{READ, WeatherMap};

/// Its block and its shapes, as the shaders name them.
const BLOCK: &str = "clouded_";
const SHAPES: &str = "u_cloudShapes";
/// All its blocks and lists.
const BUFFERS: [&str; 5] = [READ[0], BLOCK, columns::ASK, columns::MADE, columns::HELD];
/// How many points a face of its map has: from high up its cover is read over some 60 km, coarser than the least of these.
const SIDE: u32 = 256;

/// What its pass is told: how much of the clouds is seen (0 to 1); how thick they are, times the Earth's; how high the flat sheet they are drawn on stands, m, and how
/// much of their shade is laid; how high the tops of the low, the middle, the high and the towers stand, m; where in the shapes this world's begin, and how high the eye is, m. Of those marched
/// near: how much of them is seen, how far off they end, km; then, told here, which of a point's four rays the frame is and how often that one was sent before (each ray's own steps are moved by that: by the frame's, two of the four kept to one half of them, a chequer).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Block {
    pub much: f32,
    pub thick: f32,
    pub rests: [f32; 2],
    pub tops: [f32; 4],
    pub begins: [f32; 4],
    pub march: [f32; 4],
}

#[derive(Default)]
pub struct Clouds {
    map: Option<WeatherMap>,
    columns: Option<Columns>,
    shown: bool,
    marched: bool,
}
impl Clouds {
    pub(crate) fn drawn(&self) -> bool {
        self.shown
    }
    /// Whether any is marched through this frame.
    pub(crate) fn marched(&self) -> bool {
        self.shown && self.marched
    }
}

/// A world's, on the card, and no scene's yet: its map, its programs still to be asked for; the shapes.
pub struct Laid {
    map: WeatherMap,
    columns: Columns,
    shapes: wgpu::TextureView,
}
impl Laid {
    /// Made on this card for a scene of this trust, the shapes (`shapes::whole_of`) given: on any thread. (Some 20 ms, of the frame that went over to a world, 2026-12-31.)
    pub fn of((device, queue): (&wgpu::Device, &crate::writes::Queue), trust: &crate::programs::Trust, p: &Placed, block: &[u8]) -> Laid {
        let map = WeatherMap::laid(device, queue, trust, p, SIDE);
        let side = shapes::SIDE as u32;
        let d = wgpu::TextureDescriptor {
            label: Some(SHAPES),
            size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: side },
            mip_level_count: side.ilog2() + 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D3,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
            texture_binding_view_dimension: None,
        };
        let shapes = device.create_texture_with_data(queue, &d, wgpu::util::TextureDataOrder::MipMajor, block);
        Laid { map, columns: Columns::new(device), shapes: shapes.create_view(&Default::default()) }
    }
}

impl Scene {
    /// Its world's, made on this card: its map's programs asked for.
    pub fn clouds_put(&mut self, (device, pool): (&wgpu::Device, &Pool), Laid { mut map, columns, shapes }: Laid) -> Result<(), String> {
        map.begun(pool);
        self.data.pictures.insert(SHAPES.into(), shapes);
        for (name, view) in READ[1..6].iter().zip(&map.views) {
            self.data.pictures.insert((*name).into(), view.clone());
        }
        self.data.buffers.insert(READ[0].into(), map.told.clone());
        let usage = wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST;
        self.data.buffers.insert(BLOCK.into(), device.create_buffer(&wgpu::BufferDescriptor { label: Some(BLOCK), size: size_of::<Block>() as u64, usage, mapped_at_creation: false }));
        self.data.pictures.insert(columns::PICTURE.into(), columns.view().clone());
        for (name, b) in columns.buffers() {
            self.data.buffers.insert(name.into(), b.clone());
        }
        self.clouds = Clouds { map: Some(map), columns: Some(columns), shown: false, marched: false };
        self.regroup(device)
    }
    /// Those of the scene that drew this world till now, as they are, if it had any: none of it made again.
    pub fn clouds_from(&mut self, device: &wgpu::Device, was: &mut Scene) -> Result<(), String> {
        if was.clouds.map.is_none() {
            return Ok(());
        }
        self.clouds = std::mem::take(&mut was.clouds);
        for name in READ[1..6].iter().chain([&SHAPES, &columns::PICTURE]) {
            self.data.pictures.extend(was.data.pictures.get(*name).map(|v| ((*name).into(), v.clone())));
        }
        for name in BUFFERS {
            self.data.buffers.extend(was.data.buffers.get(name).map(|b| (name.into(), b.clone())));
        }
        self.regroup(device)
    }
    pub fn clouds_has(&self) -> bool {
        self.clouds.map.is_some()
    }
    /// Which of their four rays this frame sends, told as it is drawn: a still is many frames of one moment, and told with the moment each sent the same.
    pub(crate) fn clouds_turned(&self, queue: &crate::writes::Queue) {
        if let Some(b) = self.data.buffers.get(BLOCK).filter(|_| self.clouds.marched()) {
            let at = core::mem::offset_of!(Block, march) + size_of::<[f32; 2]>();
            queue.put(b, at as u64, bytemuck::bytes_of(&self.aside.smooth.ray_of_four()));
        }
    }
    /// Whether the next frame draws them.
    pub fn clouds_drawn(&self) -> bool {
        self.clouds.drawn()
    }
    /// Whether the columns of those near are all there: till then none is marched.
    pub fn clouds_near(&self) -> bool {
        self.clouds.columns.as_ref().is_some_and(Columns::whole)
    }
    /// Whether its map is still to be made finer round the eye.
    pub fn clouds_late(&self) -> bool {
        self.clouds.map.as_ref().is_some_and(WeatherMap::late)
    }
    /// What of its map and of its passes is not there.
    pub fn clouds_wait(&self) -> String {
        let passes: Vec<&str> = crate::list::FRAME.iter().filter(|p| matches!(p.when, crate::list::When::Clouded | crate::list::When::Marched) && !self.programs.ready(p)).map(|p| p.name).collect();
        format!("{}; passes not ready: {passes:?}", self.clouds.map.as_ref().map_or("none".into(), WeatherMap::waits_for))
    }
    /// What was wrong with its map's programs, if anything.
    pub fn clouds_failed(&self) -> Option<&str> {
        self.clouds.map.as_ref().and_then(|m| m.failed())
    }
    /// All of it gone, its memory with it.
    pub fn clouds_gone(&mut self, device: &wgpu::Device) -> Result<(), String> {
        self.clouds = Clouds::default();
        for name in READ[1..6].iter().chain([&SHAPES, &columns::PICTURE]) {
            self.data.pictures.remove(*name);
        }
        for name in BUFFERS {
            self.data.buffers.remove(name);
        }
        self.regroup(device)
    }
    /// A beat: its map's share of it, `hours` since the epoch, the eye the way `eye` in its map's frame, the showers round it and how much of them is seen, the wind aloft there, km/h, then this frame's block. Whether its map is whole; its clouds
    /// are drawn once it is.
    pub fn clouds_told(&mut self, queue: &crate::writes::Queue, encoder: &mut wgpu::CommandEncoder, of: (&Weather, &Placed), at: (f64, [f64; 3]), (showers, aloft, block): ((&[Shower], f32), [f64; 3], &Block)) -> bool {
        let ready = crate::list::FRAME.iter().filter(|p| matches!(p.when, crate::list::When::Clouded | crate::list::When::Marched)).all(|p| self.programs.ready(p));
        let Some(map) = &mut self.clouds.map else { return false };
        map.rained(queue, encoder, showers.0, at, showers.1);
        map.beat(queue, encoder, of, at, 1);
        let whole = map.whole() && ready;
        self.clouds.marched = block.march[0] > 0.0;
        self.clouds.shown = whole && (block.much > 0.0 || block.rests[1] > 0.0);
        // (Their numbers first: the columns are cut by them too.)
        if let Some(b) = self.data.buffers.get(BLOCK).filter(|_| whole) {
            queue.put(b, 0, bytemuck::bytes_of(block));
        }
        // (Those near worked out before any is seen, as one comes down to them.)
        if let Some(columns) = self.clouds.columns.as_mut().filter(|_| whole && block.march[1] > 0.0) {
            columns.beat(queue, encoder, (&self.programs, &self.groups), (at.0, at.1, of.1.mapped.map.radius_km), (showers.1, aloft));
        }
        whole
    }
}
