//! The frame tiles pictured with no window: `cargo run -p frames --example shot -- [--size=1600x1000] [--video=<file>] [--resources=<folder>]
//! <step>...`, the runner's own frame round them, drawn on the card and written by ffmpeg. Steps, one after the other: `wait=<seconds>`,
//! `move=x,y`, `click=x,y`, `ctrl=x,y`, `shift=x,y`, `double=x,y` (pixels of the picture), `wheel=x,y,lines`, `key=<name>`, `ctrl-key=<name>`,
//! `type=<words>`, `shot=<file.png>`. None of the owner's settings read or written.
#[path = "../src/chrome.rs"]
#[allow(dead_code)]
mod chrome;

use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use egui::{Event, Modifiers, PointerButton, Pos2, pos2, vec2};
use frames::FrameTiles;
use frames::probe::Tools;

struct Shots {
    device: wgpu::Device,
    queue: draw::writes::Queue,
    screens: draw::screens::Screens,
    size: [u32; 2],
    out: packet::screens::Shapes,
    ctx: egui::Context,
    tiles: FrameTiles,
    start: Instant,
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

impl Shots {
    fn new(size: [u32; 2], video: Option<PathBuf>, resources: Option<PathBuf>) -> Shots {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).expect("a card");
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).expect("the card");
        let screens = draw::screens::Screens::new(&device, FORMAT);
        let ctx = egui::Context::default();
        ui::look::set(&ctx);
        let mut tiles = FrameTiles::kept_in(&ctx, Tools::default(), video, None);
        if let Some(r) = resources {
            tiles.set_resources(r);
        }
        Shots { device, queue: queue.into(), screens, size, out: Default::default(), ctx, tiles, start: Instant::now() }
    }

    fn ppp(&self) -> f32 {
        ui::look::pixels_per_point(self.size)
    }

    /// A frame with these events; written to `to`, if any.
    fn frame(&mut self, events: Vec<Event>, to: Option<&str>) {
        let ppp = self.ppp();
        let mut raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(self.size[0] as f32, self.size[1] as f32) / ppp)),
            time: Some(self.start.elapsed().as_secs_f64()),
            focused: true,
            events,
            ..Default::default()
        };
        raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        let tiles = &mut self.tiles;
        let mut full = self.ctx.run_ui(raw, |ui| {
            let _ = chrome::window(ui, false, |ui| tiles.ui(ui, true));
        });
        ui::look::fade(&self.ctx, &mut full.shapes);
        let prims = self.ctx.tessellate(std::mem::take(&mut full.shapes), full.pixels_per_point);
        self.out.clear();
        ui::shapes::fill(&mut self.out, &prims, &full.textures_delta, full.pixels_per_point);
        full.textures_delta.clear();
        self.drawn(to);
    }

    fn drawn(&mut self, to: Option<&str>) {
        let [width, height] = self.size;
        let whole = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: whole,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let into = texture.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        self.screens.draw(&self.device, &self.queue, &mut encoder, &into, self.size, &self.out);
        let Some(to) = to else {
            self.queue.submit([encoder.finish()]);
            return;
        };
        // (A row read back lies on 256 bytes.)
        let row = (width * 4).div_ceil(256) * 256;
        let read = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &read, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } },
            whole,
        );
        self.queue.submit([encoder.finish()]);
        read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("read"));
        self.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        let pixels: Vec<u8> = read.slice(..).get_mapped_range().expect("there").chunks(row as usize).flat_map(|r| r[..width as usize * 4].to_vec()).collect();
        let mut ffmpeg = Command::new("ffmpeg")
            .args(["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgb0", "-s", &format!("{width}x{height}"), "-i", "-", "-pix_fmt", "rgb24", to])
            .stdin(Stdio::piped())
            .spawn()
            .expect("ffmpeg");
        ffmpeg.stdin.take().expect("its door").write_all(&pixels).expect("written");
        ffmpeg.wait().expect("made");
        println!("{to}");
    }

    fn wait(&mut self, seconds: f32) {
        let until = Instant::now() + Duration::from_secs_f32(seconds);
        while Instant::now() < until {
            self.frame(Vec::new(), None);
            std::thread::sleep(Duration::from_millis(15));
        }
    }

    fn click(&mut self, at: Pos2, modifiers: Modifiers, n: usize) {
        self.frame(vec![Event::PointerMoved(at)], None);
        for _ in 0..n {
            for pressed in [true, false] {
                self.frame(vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers }], None);
            }
        }
        // (Two clicks one after the other aren't a double one.)
        self.wait(0.4);
    }

    fn step(&mut self, what: &str, with: &str) {
        let n: Vec<f32> = with.split(',').filter_map(|n| n.parse().ok()).collect();
        let at = pos2(n.first().copied().unwrap_or(0.0), n.get(1).copied().unwrap_or(0.0)) / self.ppp();
        let key = |modifiers| {
            let key = ui::input::key_of(with).expect("a key's name");
            [true, false].map(|pressed| Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers }).to_vec()
        };
        match what {
            "wait" => self.wait(n[0]),
            "move" => self.frame(vec![Event::PointerMoved(at)], None),
            "click" => self.click(at, Modifiers::NONE, 1),
            "ctrl" => self.click(at, Modifiers::CTRL, 1),
            "shift" => self.click(at, Modifiers::SHIFT, 1),
            "double" => self.click(at, Modifiers::NONE, 2),
            "wheel" => {
                let wheel = Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Line,
                    delta: vec2(0.0, n[2]),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Wheel,
                    modifiers: Modifiers::NONE,
                };
                self.frame(vec![Event::PointerMoved(at), wheel], None);
            }
            "key" => self.frame(key(Modifiers::NONE), None),
            "ctrl-key" => self.frame(key(Modifiers::CTRL), None),
            "type" => self.frame(vec![Event::Text(with.into())], None),
            "shot" => self.frame(Vec::new(), Some(with)),
            _ => panic!("Not a step: {what}={with}"),
        }
    }
}

fn main() {
    let (mut size, mut video, mut resources, mut steps) = ([1600, 1000], None, None, Vec::new());
    for a in std::env::args().skip(1) {
        let (what, with) = a.split_once('=').expect("<step>=<value>");
        match what {
            "--size" => {
                let n: Vec<u32> = with.split('x').filter_map(|n| n.parse().ok()).collect();
                size = [n[0], n[1]];
            }
            "--video" => video = Some(PathBuf::from(with)),
            "--resources" => resources = Some(PathBuf::from(with)),
            _ => steps.push((what.to_string(), with.to_string())),
        }
    }
    let mut shots = Shots::new(size, video, resources);
    for (what, with) in steps {
        shots.step(&what, &with);
    }
    shots.tiles.close();
}
