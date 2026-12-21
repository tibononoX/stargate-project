mod common;

use common::card;
use ui::{Here, Input, MapLevel, Page, Screens, Shown};

const SIZE: [u32; 2] = [1920, 1080];
/// What is behind the screens in the picture: a dull sky.
const BEHIND: [f64; 3] = [0.25, 0.32, 0.4];

fn here() -> Here {
    let system = (0..5)
        .map(|i| ui::Body {
            name: format!("Planet {}", i + 1),
            at: [0.4 * f64::from(i + 1), 0.3],
            orbit: 0.5 * f64::from(i + 1),
            here: i == 2,
            gate: i == 2,
            giant: i == 4,
            moons: i,
        })
        .collect();
    let chart = ui::Chart { radius: 6100.0, day: 26.5, gravity: 0.93, gate: Some([31.0, 12.0]), here: Some([31.2, 12.4]) };
    let map = ui::Map {
        world: "World 3000".into(),
        chart: Some(chart),
        system,
        star: "5600 K, 0.90 times the Sun's light".into(),
        galaxy: Some(ui::Galaxy { here: [21_000.0, -9_000.0], radius: 52_000.0 }),
    };
    Here {
        world: "World 3000".into(),
        hour: Some(14.5),
        on: Some([31.2, 12.4, 1204.0]),
        hints: vec![("Y".into(), "Hold to leave the seat")],
        map: Some(map),
        dev: Some(vec!["World 3000, Gate".into(), "1204.0 m up".into()]),
        book: None,
        aim: false,
        toast: None,
    }
}

/// Each screen drawn over a plain picture on the card, read back: its frame's teal and its letters are there, nothing outside its place is
/// touched; the pictures are left in `rust/out/screens-<name>.rgba` (1920 x 1080) to be looked at.
#[test]
fn every_screen_is_drawn() {
    let Some(card) = card(false) else { return };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let texture = card.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&Default::default());
    let read = card.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(SIZE[0] * SIZE[1] * 4),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut painter = draw::screens::Screens::new(&card.device, format);
    let screens = [
        ("paused", Shown::Paused),
        ("game", Shown::Options(Page::Game)),
        ("graphics", Shown::Options(Page::Graphics)),
        ("sound", Shown::Options(Page::Sound)),
        ("controls", Shown::Options(Page::Controls)),
        ("interface", Shown::Options(Page::Interface)),
        ("planet", Shown::Map(MapLevel::Planet)),
        ("system", Shown::Map(MapLevel::System)),
        ("galaxy", Shown::Map(MapLevel::Galaxy)),
        // (The address book, over the game with no menu: its key's.)
        ("book", Shown::Paused),
    ];
    let mut s = Screens::new(Default::default(), true);

    let here = here();
    let entry = |id, address: &str, route| ui::book::Entry { id, name: format!("World {id}"), address: address.into(), poo: 'g', route };
    let others = vec![entry(107, "hIjKlM", ui::book::Route::TwoWay), entry(41, "nOpQrS", ui::book::Route::OneWay)];
    let book = ui::book::Book { here: entry(3000, "AbCdEf", ui::book::Route::TwoWay), others, lit: Some(41) };
    let booked = Here { book: Some(book), aim: true, ..here.clone() };
    let mut t = 0.0;
    std::fs::create_dir_all("../out").expect("out");
    for (name, shown) in screens {
        let (shown, here) = if name == "book" { (None, &booked) } else { (Some(shown), &here) };
        s.show(shown);
        s.dev.0 = name == "paused";
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let clear = wgpu::Color { r: BEHIND[0], g: BEHIND[1], b: BEHIND[2], a: 1.0 };
        // (Its first frames lay its letters on the card; a second on, it is open.)
        for k in 0..40 {
            t += 0.03;
            let mut input = Input { size: SIZE, time: t, ..Input::default() };
            let (shapes, _) = s.frame(&mut input, here);
            let load = if k == 39 { wgpu::LoadOp::Clear(clear) } else { wgpu::LoadOp::Load };
            drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
                })],
                ..Default::default()
            }));
            painter.draw(&card.device, &card.queue, &mut encoder, &view, SIZE, shapes);
        }
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            wgpu::TexelCopyBufferInfo { buffer: &read, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIZE[0] * 4), rows_per_image: None } },
            wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: 1 },
        );
        card.queue.submit([encoder.finish()]);
        read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("read"));
        card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
        let pixels = read.slice(..).get_mapped_range().expect("there").to_vec();
        read.unmap();
        std::fs::write(format!("../out/screens-{name}.rgba"), &pixels).expect("written");
        let near = |c: [u8; 3], d: i32| pixels.chunks_exact(4).filter(|p| (0..3).all(|k| (i32::from(p[k]) - i32::from(c[k])).abs() <= d)).count();
        let (teal, cyan) = (near([0x12, 0x80, 0x9b], 6), near([0x7f, 0xe9, 0xff], 10));
        println!("{name}: {teal} px of the frame's teal, {cyan} of cyan");
        assert!(teal > 2000 && cyan > 500, "{name}: its frame and its letters");
        // (The far bottom left corner is the view's, under the vignette alone: a little darker, never covered.)
        let corner = &pixels[((SIZE[1] - 4) * SIZE[0] * 4 + 8) as usize..][..4];
        for (c, b) in corner[..3].iter().zip(BEHIND.map(|c| (c * 255.0).round() as u8)) {
            assert!(*c <= b && f32::from(*c) >= 0.35 * f32::from(b), "{name}: the view's corner, {corner:?}");
        }
    }
}
