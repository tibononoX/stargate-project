//! A world drawn whole: its land, its sky, its light, all by what each moment tells.
use base::bytemuck;
use rules::galaxy::{GalaxySky, STAR_CELLS};
use rules::light::air::TABLE;
use world::moment::{Back, Moment, Over};
use world::sky::PLANETS;
use world::sky::given::AIR_TEXELS;

use crate::aurora::Aurora;
use crate::bound::made;
use crate::data::Data;
use crate::groups::Source;
use crate::paint::Paint;
use crate::scene::{Scene, Standing, grouped};
use crate::shade::Shade;
use crate::tables::Tables;

/// What else a world drawn whole has on the card: its air's tables, the other planets' airs, its sky's own numbers.
pub(crate) struct Whole {
    tables: Tables,
    airs: wgpu::Texture,
    pub(crate) sky: wgpu::Buffer,
    paint: Paint,
    shade: Shade,
    aurora: Aurora,
}
impl Whole {
    pub(crate) fn sized(&mut self, device: &wgpu::Device, data: &mut Data, window: [u32; 2]) {
        self.aurora = Aurora::new(device, data, window);
    }
}

impl Scene {
    /// A world drawn whole: its land, its sky, its light, all by what each moment tells (`told`).
    pub fn over(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, o: &Over) -> Result<(), String> {
        use wgpu::TextureFormat as F;
        let [wide, high] = TABLE;
        let mut put = |name: &str, t: &wgpu::Texture| self.data.pictures.insert(name.into(), t.create_view(&Default::default()));
        put("u_through", &picture(device, queue, "u_through", [wide as u32, high as u32], F::Rgba32Float, bytemuck::cast_slice(&o.light.through)));
        let airs = picture(device, queue, "u_planetAirs", [AIR_TEXELS as u32, PLANETS as u32], F::Rgba32Float, bytemuck::bytes_of(&Moment::default().airs));
        put("u_planetAirs", &airs);
        let sky = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("the sky's"),
            size: size_of::<made::Frame>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let tables = Tables::new(device, &self.programs, &mut self.data, o.light.sky.air.top)?;
        let paint = Paint::new(device, queue, &self.programs, &mut self.data, o.light.sky.seed)?;
        let shade = Shade::new(device, &self.programs, &mut self.data)?;
        let aurora = Aurora::new(device, &mut self.data, self.pictures.size);
        self.live(device, queue, o.place())?;
        self.whole = Some(Whole { tables, airs, sky, paint, shade, aurora });
        self.sky_group(device)
    }
    /// Its stars, which come after it.
    pub fn stars(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, g: &GalaxySky) -> Result<(), String> {
        let wide = 6 * STAR_CELLS as u32;
        let t = picture(device, queue, "u_starCells", [wide, g.picture.len() as u32 / 4 / wide], wgpu::TextureFormat::Rgba8Unorm, &g.picture);
        self.data.pictures.insert("u_starCells".into(), t.create_view(&Default::default()));
        self.group(device)
    }
    fn group(&mut self, device: &wgpu::Device) -> Result<(), String> {
        self.groups = grouped(device, &self.programs, &Source { data: &self.data, pictures: Some(&self.pictures), draws: Some(&self.draws), own: None, but: None })?;
        self.sky_group(device)
    }
    pub(crate) fn sky_group(&mut self, device: &wgpu::Device) -> Result<(), String> {
        if let (Some(w), Some(lattices)) = (&self.whole, self.data.buffers.get("lattices")) {
            self.groups.sky = Some(Source::of_a_piece(&self.data, &w.sky, lattices).group(device, "the sky's", &self.programs.shared[0], made::SHARED[0])?);
        }
        Ok(())
    }
    /// What a moment tells. False: its programs are not there yet.
    pub fn told(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, m: &Moment, shade: &world::pieces::shade::Shade) -> bool {
        let Some(w) = &mut self.whole else { return false };
        for (name, data) in [("fr", bytemuck::bytes_of(&*m.frame)), ("lattices", bytemuck::bytes_of(&m.lattices))] {
            if let Some(b) = self.data.buffers.get(name) {
                queue.write_buffer(b, 0, data);
            }
        }
        queue.write_buffer(&w.sky, 0, bytemuck::bytes_of(&*m.sky));
        self.aside.standing = Some(Standing { see: m.see, way: bytemuck::cast(m.frame.u_way), sky: Some(bytemuck::cast(m.sky.u_way)), stood: Some(m.stood) });
        queue.write_buffer(&self.draws, 0, bytemuck::bytes_of(&m.see));
        write(queue, &w.airs, bytemuck::bytes_of(&m.airs));
        self.climbed |= m.frame.u_farAir.w > 0.5;
        if shade.draws && !w.shade.draw(queue, encoder, &self.programs, &self.groups.shared, &self.data, shade) {
            return false;
        }
        let lights = m.frame.u_auroraOn;
        self.northern = lights.x > 0.0 && lights.y > 0.0;
        if lights.x > 0.0 && !w.aurora.draw(encoder, &self.programs, &self.groups) {
            return false;
        }
        if let Some((none, _)) = self.groups.own.get("paint") {
            w.paint.draw(encoder, &self.programs, &self.groups.shared, none);
        }
        w.tables.draw(queue, encoder, &self.programs, &self.groups, m)
    }
    /// Once the frame is the card's: what it is to send back asked for; what has come since, taken.
    pub fn sent(&mut self, back: &mut Back) {
        if let Some(w) = &mut self.whole {
            w.tables.sent();
            w.tables.back(back);
            w.paint.sent();
            if let Some(means) = w.paint.back() {
                back.ground = Some(means);
            }
        }
    }
    /// Its ground's textures, once it is a world drawn whole.
    pub fn painted(&self) -> Option<&wgpu::Texture> {
        self.whole.as_ref().map(|w| w.paint.texture())
    }
}

fn picture(device: &wgpu::Device, queue: &wgpu::Queue, name: &str, [width, height]: [u32; 2], format: wgpu::TextureFormat, data: &[u8]) -> wgpu::Texture {
    let t = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(name),
        size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    write(queue, &t, data);
    t
}
fn write(queue: &wgpu::Queue, t: &wgpu::Texture, data: &[u8]) {
    let each = t.format().block_copy_size(None).unwrap_or(4);
    queue.write_texture(t.as_image_copy(), data, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(t.width() * each), rows_per_image: None }, t.size());
}
