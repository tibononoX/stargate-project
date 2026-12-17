#![allow(dead_code)]
use std::path::PathBuf;

use base::bytemuck::Zeroable;
use base::jobs::Pool;
use desk::card::Card;
use desk::files::Folder;
use desk::open;
use desk::told::By;
use draw::bound::made::{Frame, Gate_, Mounds_, Torch_};
use draw::given::{Format, Given, Half, Picture};
use draw::scene::Scene;
use world::given::{Lattices, World_};

/// A view of today's game if one is written out here, else the least that can be drawn: a slope a hundred metres off, with nothing on it.
pub fn view() -> Given {
    Given::read(&Folder(PathBuf::from("../worlds/1km/card"))).map(|g| Given { size: [640, 360], ..g }).unwrap_or_else(|_| plain())
}

fn plain() -> Given {
    let mut frame: Box<Frame> = Box::new(Frame::zeroed());
    let mut world = World_::zeroed();
    world.R_ = 6_000_000.0;
    frame.u_globe.w = 1.0;
    let (near, far) = (1.0f32, 1000.0f32);
    let (a, b) = (-(far + near) / (far - near), -2.0 * far * near / (far - near));
    let see = [1.0, 0.0, 0.0, 0.0, 0.0, 1.8, 0.0, 0.0, 0.0, 0.0, a, -1.0, 0.0, 0.0, b, 0.0];
    let named = |name: &str| {
        let air = name == "u_farAirs";
        let format = if air { Format::Colour(wgpu::TextureFormat::Rgba16Float, 8) } else { Format::Colour(PLAIN, 4) };
        Picture { name: name.into(), format, size: if air { [96, 2560, 1] } else { [4, 4, 2] }, levels: Vec::new() }
    };
    let binds = draw::bound::made::SHARED.iter().copied().flatten().chain(draw::bound::made::PROGRAMS.iter().flat_map(|p| p.own));
    let pictures = binds.filter(|b| matches!(b.what, draw::bound::What::Picture(..))).map(|b| named(b.name));
    Given {
        size: [640, 360],
        kind: "living".into(),
        frame,
        world,
        gate: Gate_::zeroed(),
        torch: Torch_::zeroed(),
        mounds: Box::new(Mounds_::zeroed()),
        lattices: Lattices::zeroed(),
        lists: ["u_slopes", "u_atlas", "u_where"].map(|n| (n.to_string(), vec![0; 4096])).into(),
        pictures: pictures.collect(),
        pieces: vec![[0.0, 1.0, 0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 0.0, 0.0, 100.0, 0.0, 0.0, -20.0, -100.0, 0.0]],
        grid: [[0.0f32, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].concat().iter().flat_map(|v| v.to_le_bytes()).collect(),
        index: [0u16, 1, 2, 2, 1, 3].iter().flat_map(|v| v.to_le_bytes()).collect(),
        halves: vec![Half { range: [0.0, 1.0], near: 1, all: 1, see }],
    }
}

/// None where there is no such card.
pub fn card(vulkan: bool) -> Option<Card> {
    let card = Card::new(By { vulkan, ..By::default() }).map_err(|e| println!("{e}")).ok()?;
    println!("{}", card.name);
    Some(card)
}
pub fn scene(card: &Card, pool: &Pool) -> Scene {
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    open::opened(card, pool, view(), PLAIN, trust).expect("a scene")
}
pub const PLAIN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;
