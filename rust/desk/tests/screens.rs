mod common;

use common::card;
use ui::{Here, Input, MapLevel, Page, Screens, Shown};

const SIZE: [u32; 2] = [1920, 1080];
/// What is behind the screens in the picture: a dull sky.
const BEHIND: [f64; 3] = [0.25, 0.32, 0.4];

/// Today's book of World 3000 (desk's `booked`: the canon worlds and Earth), one of its addresses lit.
fn book() -> ui::book::Book {
    let mut d = desk::dialled::Dialled::new(3000, None);
    let abydos = (1..=d.machine.count()).find(|id| d.machine.world(*id).is_some_and(|w| w.name == "Chulak")).expect("Chulak");
    d.lights(Some(abydos));
    desk::booked::book_of(&d, false)
}

fn here() -> Here {
    let chart = ui::Chart { radius: 6100.0, day: 26.5, gravity: 0.93, gate: Some([31.0, 12.0]), here: Some([31.2, 12.4]), high: 1204.0, ground: None };
    // (One stands on the gate's world.)
    let env = rules::environment::seeded_planet(3000);
    let on = rules::bodies::system_bodies(&rules::system::star_system(&env, 3000), &env, 3000).gate().id.clone();
    let map = ui::Map { world: "World 3000".into(), seed: 3000, on: Some(on), body: String::new(), now: 1.765e12, chart: Some(chart), book: Some(book()), grounds: Vec::new(), seen: Some(ui::ground::Seen { you: Some([800.0, 450.0]), gate: Some([700.0, 500.0]), marks: Vec::new(), panned: true, sea: Some(212.0), ..Default::default() }), ..Default::default() };
    Here {
        world: "World 3000".into(),
        hour: Some(14.5),
        on: Some([31.2, 12.4, 1204.0]),
        hints: vec![(ui::help::Verb::Hold, "Y".into(), "Leave the seat")],
        hints_apart: false,
        map: Some(map),
        dev: Some(dev()),
        pace: Some(sim::clock::Pace::Live),
        book: None,
        places: Default::default(),
        aim: false,
        pointed: None,
        speed: None,
        camera: None,
        toast: None,
        fits: Some(MapLevel::Ground),
        compass: Some(ui::ground::Compass { heading: 30.0, to: Some(ui::ground::Pointed { bearing: 60.0, far: 4200.0, rise: 0.0, sign: ui::going::Sign::Gate }), beside: Default::default() }),
        loading: None,
        tunnel: false,
    }
}

/// Each screen drawn over a plain picture on the card, read back: its frame's teal and its letters are there, nothing outside its place is
/// touched; the pictures are left in `rust/out/screens-<name>.rgba` (1920 x 1080) to be looked at.
/// The developer's panel's figures, some.
fn dev() -> Vec<ui::DevLine> {
    use ui::DevLine::{Head, Row};
    vec![Head("FRAMES"), Row("Frames", "60 a second, longest 17.9 ms".into()), Head("WORLD"), Row("World", "3000, Gate".into()), Head("ON FOOT"), Row("Speed", "1.4 m/s, 5 km/h".into())]
}

/// A picture to draw the screens into, and a buffer it is read back by.
fn target(card: &desk::card::Card, format: wgpu::TextureFormat) -> (wgpu::Texture, wgpu::Buffer) {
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
    let read = card.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(SIZE[0] * SIZE[1] * 4),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    (texture, read)
}
/// The picture drawn, read back from the card.
fn read_back(card: &desk::card::Card, mut encoder: wgpu::CommandEncoder, (texture, read): (&wgpu::Texture, &wgpu::Buffer)) -> Vec<u8> {
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: read, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(SIZE[0] * 4), rows_per_image: None } },
        wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: 1 },
    );
    card.queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("read"));
    card.device.poll(wgpu::PollType::wait_indefinitely()).expect("drawn");
    let pixels = read.slice(..).get_mapped_range().expect("there").to_vec();
    read.unmap();
    pixels
}

#[test]
fn every_screen_is_drawn() {
    let Some(card) = card(false) else { return };
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let (texture, read) = target(&card, format);
    let view = texture.create_view(&Default::default());
    let mut painter = draw::screens::Screens::new(&card.device, format);
    let mut mapper = draw::map::Mapper::ready(&card.device, &card.queue, format);
    let ready = mapper.programs();
    let screens = [
        ("paused", Shown::Paused),
        ("game", Shown::Options(Page::Game)),
        ("graphics", Shown::Options(Page::Graphics)),
        ("sound", Shown::Options(Page::Sound)),
        ("controls", Shown::Options(Page::Controls)),
        ("interface", Shown::Options(Page::Interface)),
        ("encyclopedia", Shown::Encyclopedia),
        ("ground", Shown::Map(MapLevel::Ground)),
        ("planet", Shown::Map(MapLevel::Planet)),
        ("system", Shown::Map(MapLevel::System)),
        ("galaxy", Shown::Map(MapLevel::Galaxy)),
        // (The address book, over the game with no menu: its key's.)
        ("book", Shown::Paused),
        // (A world being opened, no menu: its loading screen over all the view, `desk::opening`.)
        ("loading", Shown::Paused),
    ];
    let mut s = Screens::new(Default::default(), true);

    let here = here();
    let booked = Here { book: Some(book()), aim: true, ..here.clone() };
    let world = world::worlds::Which::gate(3001);
    let loading = Here { loading: Some(desk::loading::shown(desk::loading::Loading { which: world, step: desk::loading::ROUND, within: 0.4 })), ..here.clone() };
    let mut t = 0.0;
    std::fs::create_dir_all("../out").expect("out");
    for (name, shown) in screens {
        let (shown, here) = match name {
            "book" => (None, &booked),
            "loading" => (None, &loading),
            _ => (Some(shown), &here),
        };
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
            if let Some(map) = &shapes.map {
                mapper.draw(&card.device, &card.queue, &mut encoder, &view, SIZE, map, &[]);
            }
            painter.draw(&card.device, &card.queue, &mut encoder, &view, SIZE, shapes);
            // (The star map's levels but the ground are space over all the view, drawn under the screens.)
            let spaced = matches!(name, "planet" | "system" | "galaxy");
            if k == 39 {
                assert_eq!(shapes.map.is_some(), spaced, "{name}: its map drawn in the game's view");
            }
        }
        let pixels = read_back(&card, encoder, (&texture, &read));
        std::fs::write(format!("../out/screens-{name}.rgba"), &pixels).expect("written");
        let near = |c: [u8; 3], d: i32| pixels.chunks_exact(4).filter(|p| (0..3).all(|k| (i32::from(p[k]) - i32::from(c[k])).abs() <= d)).count();
        let (teal, cyan) = (near([0x12, 0x80, 0x9b], 6), near([0x7f, 0xe9, 0xff], 10));
        println!("{name}: {teal} px of the frame's teal, {cyan} of cyan");
        // (The loading screen: its letters and its bar, over all the view, its corner the ground's black; none of play's over it, its compass
        // nor its hints, told as they are.)
        if name == "loading" {
            let corner = &pixels[((SIZE[1] - 4) * SIZE[0] * 4 + 8) as usize..][..3];
            assert!(cyan > 500 && corner == [0x01, 0x07, 0x0d], "{name}: {cyan} px of cyan, its corner {corner:?}");
            continue;
        }
        assert!(teal > 1200 && cyan > 500, "{name}: its frame and its letters (the pause menu's, the smallest: 1600 px)");
        // (The far bottom left corner is the view's, under the vignette alone: a little darker, never covered; behind the star map, space.)
        let corner = &pixels[((SIZE[1] - 4) * SIZE[0] * 4 + 8) as usize..][..4];
        if matches!(name, "planet" | "system" | "galaxy") {
            assert!(corner[..3].iter().all(|c| *c < 40), "{name}: space behind it, {corner:?}");
            continue;
        }
        for (c, b) in corner[..3].iter().zip(BEHIND.map(|c| (c * 255.0).round() as u8)) {
            assert!(*c <= b && f32::from(*c) >= 0.35 * f32::from(b), "{name}: the view's corner, {corner:?}");
        }
    }
    assert_eq!(mapper.programs(), ready, "every program the maps draw with is made ahead, none in the frame that opens one");
}
