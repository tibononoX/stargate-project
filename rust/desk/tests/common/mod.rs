#![allow(dead_code)]
pub mod late;
pub mod shared;
pub mod woods;

use std::path::PathBuf;

use base::bytemuck::Zeroable;
use base::jobs::Pool;
use desk::card::Card;
use desk::open;
use desk::told::By;
use draw::bound::made::Frame;
use draw::given::Given;
use draw::programs::Trust;
use draw::scene::Scene;
use world::given::World_;

/// The least that can be drawn: a slope a hundred metres off, with nothing on it.
pub fn view() -> Given {
    let mut frame: Box<Frame> = Box::new(Frame::zeroed());
    let mut world = World_::zeroed();
    world.R_ = 6_000_000.0;
    frame.u_globe.w = 1.0;
    let (near, far) = (1.0f32, 1000.0f32);
    let (a, b) = (-(far + near) / (far - near), -2.0 * far * near / (far - near));
    let see = [1.0, 0.0, 0.0, 0.0, 0.0, 1.8, 0.0, 0.0, 0.0, 0.0, a, -1.0, 0.0, 0.0, b, 0.0];
    Given {
        frame,
        world,
        pieces: vec![[0.0, 1.0, 0.0, 0.0, 100.0, 0.0, 0.0, 0.0, 0.0, 0.0, 100.0, 0.0, 0.0, -20.0, -100.0, 0.0]],
        grid: [[0.0f32, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].concat().iter().flat_map(|v| v.to_le_bytes()).collect(),
        index: [0u16, 1, 2, 2, 1, 3].iter().flat_map(|v| v.to_le_bytes()).collect(),
        see,
        ..Given::empty([640, 360], "living")
    }
}

/// One window for all that this program's tests draw, one after the other (`desk/src/shown.rs`).
static SHOWN: std::sync::LazyLock<desk::shown::Shown> = std::sync::LazyLock::new(Default::default);
/// None where there is no such card.
pub fn card(vulkan: bool) -> Option<Card> {
    let mut card = Card::new(By { vulkan, ..By::default() }).map_err(|e| println!("{e}")).ok()?;
    println!("{}", card.name);
    card.shown = SHOWN.clone();
    Some(card)
}
pub fn scene(card: &Card, pool: &Pool) -> Scene {
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    open::opened(card, pool, view(), PLAIN, trust).expect("a scene")
}
/// The same as soon as it can draw: the ground's kinds that others stand in for not made yet (`Programs::more`), which are minutes more where no code is kept.
pub fn scene_soon(card: &Card, pool: &Pool, trust: Trust) -> Scene {
    let mut s = Scene::new(&card.device, &card.queue, pool, view(), PLAIN, trust).expect("a scene");
    open::waited(&mut s, pool).expect("its programs");
    s
}
pub const PLAIN: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// All it wants but its woods, for what looks at none of them: what stands and what is flown drawn after it, the eye used to what it sees then.
pub fn settled_but_woods(f: &mut desk::flown::Flown, (card, pool, scene): (&Card, &Pool, &mut Scene)) {
    f.bare = true;
    f.settled(card, pool, scene).expect("settled");
    f.bare = false;
    for k in 0..900 {
        f.frame(card, pool, scene, 1.0).expect("a frame");
        if k > 40 && !f.over.light.eye_settles() {
            return;
        }
    }
    panic!("the eye not used to what it sees")
}
/// How much of its sun's light comes to it out there, past the world's edge and through its air: of its red, that comes first.
/// (Its sky asked for where it is: the light's own hour is told as a frame is drawn, and none is as it climbs.)
pub fn sun_of(f: &desk::flown::Flown) -> f64 {
    let (light, up, y) = (&f.over.light, f.at.up, f.at.y);
    let mut hour = world::sky::Hour::default();
    light.sky.at(f.now(), None, &world::sky::Eye { up, frame: f.over.under.chart.frame(up), y, high: y, aloft: Some(1.0) }, &mut hour);
    light.sky.sun_out_there(&hour, 0, y)[0]
}
/// Two pictures apart over the pixels lit in either (a colour over 16 of 255 on the mean): the mean, and the most.
pub fn lit_off(was: &[u8], now: &[u8]) -> (f64, u8) {
    let lit = |p: &[u8]| p[..3].iter().map(|&c| u32::from(c)).sum::<u32>() > 3 * 16;
    let (mut sum, mut many, mut most) = (0.0, 0usize, 0u8);
    for (a, b) in was.chunks(4).zip(now.chunks(4)).filter(|(a, b)| lit(a) || lit(b)) {
        let off = (0..3).map(|c| a[c].abs_diff(b[c])).max().unwrap_or(0);
        (sum, many, most) = (sum + f64::from(off), many + 1, most.max(off));
    }
    (sum / many.max(1) as f64, most)
}
