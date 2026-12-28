//! The Texture Viewer (docs/ascended-editor-plan/09-the-texture-viewer.md): its piece of ground is the game's own ground, the same place by the same light;
//! each of the eleven kinds is drawn; a proposition takes its kind's place, and nothing else's; stones laid on a ground lie in it. A world opened once, for all
//! of it.
#![allow(clippy::unwrap_used)]
use std::path::PathBuf;

use ascended::orbit::Aim;
use ascended::textures::cut::Files;
use ascended::textures::kinds::{FROM, ICE, KINDS, WORLDS};
use ascended::textures::laid::{Ground, Layers, begins, groups, own_of};
use ascended::textures::look::{Eye, Look};
use ascended::textures::proposed::{Proposed, of, thing};
use ascended::view::View;
use base::bytemuck;
use base::jobs::Pool;
use desk::card::Card;
use desk::told::{By, Told};
use draw::alone::layout;
use wgpu::{BufferUsages as B, TextureFormat as F, TextureUsages as U};

const SIZE: [u32; 2] = [480, 320];
const WIDE: [u32; 2] = [1920, 1080];
const WINDOW: &str = "@vertex fn corners(@builtin(vertex_index) k: u32) -> @builtin(position) vec4f { return vec4f(f32(k & 1u) * 4.0 - 1.0, f32(k >> 1u) * 4.0 - 1.0, 0.5, 1.0); }";

struct Bench {
    card: Card,
    pool: Pool,
    root: PathBuf,
    view: View,
    ground: Ground,
}
impl Bench {
    fn new() -> Option<Bench> {
        let (card, pool) = (Card::new(By::default()).ok()?, Pool::for_this_computer());
        let root = desk::files::root().unwrap();
        let reports = desk::reports::Reports::start(&std::env::temp_dir().join("ascended-tests"), &Told::default());
        let told = Told::of(["--world=3000", "--quiet", "--hour=12", "--now=0", "--clear"].into_iter().map(String::from)).unwrap();
        let at = Aim { at: [0.0, 0.0], high: 6.0, round: 0.0, lift: 0.2, far: 40.0 };
        let mut view = View::open(&card, &pool, (&told, &root), ([320, 200], F::Rgba8Unorm), Some(at)).expect("a view");
        view.rect = Some([0, 0, 320, 200]);
        let frames = |view: &mut View, n: usize| {
            for _ in 0..n {
                let mut encoder = card.device.create_command_encoder(&Default::default());
                view.frame((&card, &pool, &reports), &mut encoder).unwrap();
                card.queue.submit([encoder.finish()]);
                view.sent();
            }
        };
        frames(&mut view, 20);
        view.flown.settled(&card, &pool, &mut view.scene).ok();
        for _ in 0..200 {
            if view.flown.moment.frame.u_groundOn > 0.5 {
                break;
            }
            frames(&mut view, 2);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(view.flown.moment.frame.u_groundOn > 0.5, "its ground is painted");
        let from = std::time::Instant::now();
        let mut ground = Ground::default();
        ground.read(&pool, &root);
        while !ground.there() {
            ground.beat(&card, &pool, &view.scene);
            assert!(ground.wrong.is_none(), "{:?}", ground.wrong);
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        println!("its program made in {:.1} s", from.elapsed().as_secs_f64());
        Some(Bench { card, pool, root, view, ground })
    }
    fn target(&self, format: F, layers: u32) -> wgpu::Texture {
        self.card.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: SIZE[0], height: SIZE[1], depth_or_array_layers: layers },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: U::RENDER_ATTACHMENT | U::TEXTURE_BINDING | U::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }
    fn viewed(&self, look: &Look, layers: Layers<'_>) -> Vec<u8> {
        self.viewed_with(look, layers, [None, None])
    }
    /// With a sheet of things laid on it, of leaves fallen on it.
    fn viewed_with(&self, look: &Look, layers: Layers<'_>, laid: [Option<&wgpu::TextureView>; 2]) -> Vec<u8> {
        let t = self.target(F::Rgba8Unorm, 1);
        let mut encoder = self.card.device.create_command_encoder(&Default::default());
        let into = (&t.create_view(&Default::default()), SIZE);
        self.ground.draw(&self.card, &mut encoder, (&self.view.scene, &self.view.flown.moment.frame), (look, laid), into, &[layers]).unwrap();
        self.card.queue.submit([encoder.finish()]);
        self.shot(&t)
    }
    fn shot(&self, t: &wgpu::Texture) -> Vec<u8> {
        draw::pictures::read(&self.card.device, &self.card.queue, t).unwrap()
    }
    fn block(&self, bytes: &[u8]) -> wgpu::Buffer {
        let b = self.card.device.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes.len() as u64, usage: B::UNIFORM | B::STORAGE | B::COPY_DST, mapped_at_creation: false });
        self.card.queue.write_buffer(&b, 0, bytes);
        b
    }
    /// A sheet of what is laid on a ground, painted.
    fn sheet(&self, file: &str) -> Proposed {
        self.done(thing(&self.root, file))
    }
    /// It, painted.
    fn done(&self, mut p: Proposed) -> Proposed {
        let from = std::time::Instant::now();
        while p.layers().is_none() {
            let mut encoder = self.card.device.create_command_encoder(&Default::default());
            let world = (&self.view.scene, &*self.view.flown.moment.frame, self.view.flown.over.light.sky.seed, (0, true));
            p.beat((&self.card, &self.pool, &self.root), &mut encoder, world, false).unwrap();
            self.card.queue.submit([encoder.finish()]);
            self.card.device.poll(wgpu::PollType::Poll).ok();
            assert!(p.wrong.is_none(), "{:?}", p.wrong);
            assert!(from.elapsed().as_secs() < 60, "{} is painted", p.name);
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        p
    }
    /// A picture as large as a screen, to time what fills it.
    fn wide(&self) -> wgpu::TextureView {
        let t = self.card.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: WIDE[0], height: WIDE[1], depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: F::Rgba8Unorm,
            usage: U::RENDER_ATTACHMENT,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        t.create_view(&Default::default())
    }
    /// How long the card takes to draw it over that whole picture, ms: a view drawn some 0.3 s long, the least of six such runs.
    fn takes(&self, into: &wgpu::TextureView, look: &Look, laid: [Option<&wgpu::TextureView>; 2], layers: Layers<'_>) -> f64 {
        let run = |times: u32| {
            let mut encoder = self.card.device.create_command_encoder(&Default::default());
            for _ in 0..times {
                self.ground.draw(&self.card, &mut encoder, (&self.view.scene, &self.view.flown.moment.frame), (look, laid), (into, WIDE), &[layers]).unwrap();
            }
            let sent = encoder.finish();
            let from = std::time::Instant::now();
            self.card.queue.submit([sent]);
            answered(&self.card.device);
            from.elapsed().as_secs_f64() * 1000.0 / f64::from(times)
        };
        let times = (300.0 / run(1)).clamp(1.0, 20.0) as u32;
        (0..6).map(|_| run(times)).fold(f64::MAX, f64::min)
    }
    /// A program of the test's own, a picture over a window into so many targets.
    fn program(&self, text: &str, l: &wgpu::BindGroupLayout, targets: &[F]) -> wgpu::RenderPipeline {
        let d = &self.card.device;
        let module = |t: &str| d.create_shader_module(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(t.to_string().into()) });
        let shared = &self.view.scene.programs.shared;
        let layout = d.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[Some(&shared[0]), Some(&shared[1]), Some(&shared[2]), Some(l)], immediate_size: 0 });
        let targets: Vec<Option<wgpu::ColorTargetState>> = targets.iter().map(|f| Some((*f).into())).collect();
        d.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout),
            vertex: wgpu::VertexState { module: &module(WINDOW), entry_point: Some("corners"), compilation_options: Default::default(), buffers: &[] },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState { module: &module(text), entry_point: Some("pixels"), compilation_options: Default::default(), targets: &targets }),
            multiview_mask: None,
            cache: None,
        })
    }
}

/// The game's near pass, uncut, over the piece written as its land is; what the piece is written by.
struct Games {
    written: (wgpu::RenderPipeline, std::sync::Arc<[draw::bound::Bind]>, wgpu::BindGroupLayout),
    drawn: (wgpu::RenderPipeline, std::sync::Arc<[draw::bound::Bind]>, wgpu::BindGroupLayout),
}
impl Games {
    fn new(b: &Bench) -> Games {
        let made = |name: &str, t: make::join::Joined, targets: &[F]| {
            let own = own_of(name, &t).unwrap();
            let l = layout(&b.card.device, name, &own);
            (b.program(&t.text, &l, targets), own, l)
        };
        let files = || Files::read(&b.root).unwrap();
        // (The game's scene is light, seen through the eye's curve by a pass after it: here at once, as the viewer has it.)
        let mut games = files().games().unwrap();
        let (light, seen) = ("  o = vec4f(dithered(c), 1.0);\n", "  o = vec4f(encoded(curved(dithered(c))), 1.0);\n");
        assert_eq!(games.text.matches(light).count(), 1, "where the game's ground gives its light");
        games.text = games.text.replace(light, seen);
        Games { written: made("written", files().written().unwrap(), &[F::Rgba32Uint; 4]), drawn: made("the game's", games, &[F::Rgba8Unorm]) }
    }
    fn picture(&self, b: &Bench, look: &Look) -> Vec<u8> {
        let (d, scene) = (&b.card.device, &b.view.scene);
        let (land, once, t) = (b.target(F::Rgba32Uint, 4), b.target(F::R32Uint, 1), b.target(F::Rgba8Unorm, 1));
        let frame = b.block(bytemuck::bytes_of(&*look.frame(&b.view.flown.moment.frame, None)));
        let told = b.block(bytemuck::cast_slice(&look.told([0.0, 0.0, SIZE[0] as f32, SIZE[1] as f32], 0)));
        // (No ring holds it, no rock lies on it, no fire burns in its tiles; its slopes once more, `once`, all zero: none.)
        let none = b.block(&[0; 65536]);
        let numbers = [("fr", &frame), ("pieceTold_", &told), ("rings", &none), ("mounds_", &none), ("burning", &none)];
        let all = land.create_view(&Default::default());
        let but = [("u_g", &all), ("u_onceN", &once.create_view(&Default::default()))];
        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
        let mut encoder = d.create_command_encoder(&Default::default());
        for ((program, own, l), into) in [(&self.written, (0..4).map(|k| (&land, k)).collect::<Vec<_>>()), (&self.drawn, vec![(&t, 0)])] {
            let views: Vec<wgpu::TextureView> = into
                .iter()
                .map(|(t, k)| t.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2), base_array_layer: *k, array_layer_count: Some(1), ..Default::default() }))
                .collect();
            let colours: Vec<_> = views.iter().map(|view| Some(wgpu::RenderPassColorAttachment { view, depth_slice: None, resolve_target: None, ops })).collect();
            // (What writes the land may not have it bound: its groups have none of it.)
            let groups = groups((d, scene), (own, l), &numbers, if views.len() == 4 { &[] } else { &but }).unwrap();
            let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: None, color_attachments: &colours, ..Default::default() });
            p.set_pipeline(program);
            for (g, group) in groups.iter().enumerate() {
                p.set_bind_group(g as u32, group, if g == 3 { begins(own) } else { &[] });
            }
            p.draw(0..3, 0..1);
        }
        b.card.queue.submit([encoder.finish()]);
        b.shot(&t)
    }
}

/// Of the points of two pictures that are ground in both: how many there are, how many are more than a step of 255 apart, how far apart the worst are.
fn apart(a: &[u8], b: &[u8]) -> (usize, usize, u8) {
    let backdrop = [158u8, 166, 173];
    let ground = |p: &[u8]| (0..3).any(|c| p[c].abs_diff(backdrop[c]) > 1);
    let each = a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(p, _)| ground(p)).map(|(p, q)| (0..3).map(|c| p[c].abs_diff(q[c])).max().unwrap_or(0));
    each.fold((0, 0, 0), |(n, off, worst), d| (n + 1, off + usize::from(d > 1), worst.max(d)))
}
/// How much a picture's brightness changes over it.
fn varied(p: &[u8]) -> f64 {
    let all: Vec<f64> = p.chunks_exact(4).map(|q| f64::from(q[1])).collect();
    let mean = all.iter().sum::<f64>() / all.len() as f64;
    (all.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / all.len() as f64).sqrt()
}

/// Run with room enough for a world's numbers: a test's own thread has 2 MB, too few.
fn deep(run: fn()) {
    std::thread::Builder::new().stack_size(8 << 20).spawn(run).expect("a thread").join().expect("passed");
}

#[test]
fn it_is_the_games_own_ground() {
    // (A ground's program is deep to compile, deeper than a test's own thread has room for since one sees into its ice.)
    deep(own_ground);
}
fn own_ground() {
    let Some(mut b) = Bench::new() else { return };
    let to = std::env::var("TEXTURES_SHOTS").ok().map(PathBuf::from);
    let keep = |name: &str, p: &[u8]| {
        if let Some(to) = &to {
            std::fs::write(to.join(format!("{name}.rgba")), p).unwrap();
        }
    };
    // As climates lay it, by the world's own light, flat and on a slope: the game's near pass over the same place, uncut.
    let games = Games::new(&b);
    let mut worst = 0.0f64;
    for (name, climate) in [("a mild land", [18.0, 6.0, 0.7]), ("a desert", [32.0, 8.0, 0.08]), ("a cold one", [6.0, 14.0, 0.3]), ("a wet wood", [16.0, 4.0, 2.4]), ("ice", [-14.0, 10.0, 0.4])] {
        for shape in [0, 1] {
            let mut look = Look { climate: Some(climate), light: WORLDS, shape, eye: Eye::from(3.0, 40.0), ..Look::default() };
            // (The eye over the piece's middle: the game tells places from under it.)
            let [x, _, z] = look.eye.stands();
            look.eye.at = [-x, -z];
            let (ours, theirs) = (b.viewed(&look, None), games.picture(&b, &look));
            let (n, off, most) = apart(&ours, &theirs);
            let share = off as f64 / n.max(1) as f64;
            println!("{name}, {}: {n} points, {:.3} % more than a step apart, {most} at the most; it varies by {:.1}", ["flat", "a slope"][shape], share * 100.0, varied(&ours));
            keep(&format!("{name}-{shape}-ours"), &ours);
            keep(&format!("{name}-{shape}-theirs"), &theirs);
            assert!(n > 100_000, "{name}: it fills the picture");
            worst = worst.max(share);
        }
    }
    assert!(worst < 0.002, "the game's own ground to a step of 255: {:.3} % are more than one apart", worst * 100.0);

    // (What there is to choose from of the lands' soils, to look at.)
    if to.is_some() {
        let all = ascended::textures::kinds::lands();
        let tones = world::moment::gate_foot::tones_of(&b.view.flown.moment.frame);
        all.iter().enumerate().for_each(|(c, n)| println!("{n}: plants {:.2?}, soil {:.2?}", tones[c * 3], tones[c * 3 + 2]));
        for (kind, lands) in [(1, vec![2, 3, 4, 6, 7, 20, 21]), (7, vec![3, 4, 8, 20, 22]), (10, vec![8, 25, 26, 27]), (8, vec![6, 10, 13])] {
            for c in lands {
                let p = b.viewed(&Look { kind, land: Some(c), ..Look::default() }, None);
                keep(&format!("{}-{c}", KINDS[kind].folder), &p);
            }
        }
    }

    // Each kind, by the good light: something is to be seen of it, no two the same.
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for (k, kind) in KINDS.iter().enumerate() {
        let p = b.viewed(&Look { kind: k, ..Look::default() }, None);
        println!("{}: it varies by {:.1}", kind.name, varied(&p));
        keep(kind.folder, &p);
        assert!(varied(&p) > 0.8, "{}: nothing to be seen of it", kind.name);
        // (Ice is the game's snow yet.)
        assert!(k == ICE || seen.iter().all(|s| apart(s, &p).1 > 10_000), "{} is another's", kind.name);
        seen.push(p);
    }
    propositions(&mut b);
    laid_on(&b, &seen);
    fallen_on(&b, &seen);
    lichens(&b);
}

/// A worn rock has its lichens where things grow, none on a lifeless world.
fn lichens(b: &Bench) {
    let mut p = Proposed::at(3, b.root.join("ascended/textures/rock/b.wgsl"));
    let [living, lifeless] = [true, false].map(|grows| {
        let from = std::time::Instant::now();
        loop {
            let mut encoder = b.card.device.create_command_encoder(&Default::default());
            let world = (&b.view.scene, &*b.view.flown.moment.frame, b.view.flown.over.light.sky.seed, (0, grows));
            p.beat((&b.card, &b.pool, &b.root), &mut encoder, world, false).unwrap();
            b.card.queue.submit([encoder.finish()]);
            b.card.device.poll(wgpu::PollType::Poll).ok();
            assert!(p.wrong.is_none() && from.elapsed().as_secs() < 60, "{:?}", p.wrong);
            if p.layers().is_some() && !p.waits() {
                break b.viewed(&Look { kind: 3, ..Look::default() }, p.layers());
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    });
    let (n, off, _) = apart(&living, &lifeless);
    println!("a worn rock on a lifeless world: {off} of {n} points another");
    assert!(20 * off > n, "its lichens are still there");
}

/// None laid on it, a ground is the game's; laid on it they are seen, on any kind; the deeper it lies over them the fewer, at last none.
fn laid_on(b: &Bench, today: &[Vec<u8>]) {
    let stones = b.sheet("stones");
    let on = |kind: usize, much: [f64; 2], deep_in: f64| b.viewed_with(&Look { kind, on: Some(0), much, deep_in, ..Look::default() }, None, [stones.layers().map(|l| l.0), None]);
    for kind in [1, 3, 5, 6] {
        assert_eq!(apart(&today[kind], &on(kind, [0.0; 2], 0.0)).1, 0, "{}: none laid", KINDS[kind].name);
        let under = on(kind, [0.6; 2], 0.3);
        let seen = [0.0, 0.01, 0.03].map(|deep| apart(&under, &on(kind, [0.6; 2], deep)).1);
        println!("{}: points the stones change, the ground 0, 1 and 3 cm deeper over them: {seen:?}", KINDS[kind].name);
        assert!(seen[0] > 2000 && seen[1] < seen[0] && 4 * seen[2] < seen[0], "{}: {seen:?}", KINDS[kind].name);
    }
}

/// Under no wood none lie; under one autumn's are many, spring's fewer, of another colour than winter's; needles are not leaves.
fn fallen_on(b: &Bench, today: &[Vec<u8>]) {
    let sheets = [b.sheet("leaves"), b.sheet("needles")];
    let on = |fell: usize, season: usize, under: f64| {
        let look = Look { kind: 1, fell: Some(fell), season: Some(season), under, ..Look::default() };
        b.viewed_with(&look, None, [None, sheets[fell].layers().map(|l| l.0)])
    };
    assert_eq!(apart(&today[1], &on(0, 1, 0.0)).1, 0, "under no wood");
    let [summer, autumn, winter, spring] = [0, 1, 2, 3].map(|s| on(0, s, 1.0));
    let many = [&summer, &autumn, &winter, &spring].map(|p| apart(&today[1], p).1);
    println!("points fallen leaves change, summer to spring: {many:?}");
    assert!(many[1] > 3 * many[0] && many[1] > many[3] && many[3] > many[0], "{many:?}");
    assert!(apart(&autumn, &winter).1 > 20_000, "winter's are brown");
    assert!(apart(&autumn, &on(1, 1, 1.0)).1 > 20_000, "needles are not leaves");
}

/// One that paints what the game paints is as light and as high as the game's; another is not, its kind alone changed; one that is wrong says its line, what was painted kept.
fn propositions(b: &mut Bench) {
    let sand = 6;
    let file = std::env::temp_dir().join(format!("ascended-proposition-{}", std::process::id())).join("a.wgsl");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let mut p = Proposed::at(sand, file.clone());
    let painted = |b: &Bench, p: &mut Proposed, text: &str| {
        std::fs::write(&file, text).unwrap();
        let from = std::time::Instant::now();
        for k in 0.. {
            let mut encoder = b.card.device.create_command_encoder(&Default::default());
            let world = (&b.view.scene, &*b.view.flown.moment.frame, b.view.flown.over.light.sky.seed, (0, true));
            p.beat((&b.card, &b.pool, &b.root), &mut encoder, world, k == 0).unwrap();
            b.card.queue.submit([encoder.finish()]);
            b.card.device.poll(wgpu::PollType::Poll).ok();
            if k > 0 && !p.waits() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            assert!(from.elapsed().as_secs() < 60, "it is painted");
        }
        println!("a proposition saved, read, made and painted: {:.2} s", from.elapsed().as_secs_f64());
    };
    painted(b, &mut p, "//! uses: ground/sand_faces\nfn painted(uv: vec2f) -> vec2f { return sandFace_(fr.u_paint_material, uv); }\n");
    assert_eq!(p.wrong, None);
    // (By its layers' means: seen, the game's own sand lies in its three looks, a proposition alone.)
    let (own, its) = (b.view.flown.moment.frame.u_groundMeans, p.layers().expect("painted").1);
    let off = (0..2).flat_map(|v| own[2 * sand + v].array().into_iter().zip(its[2 * sand + v].array())).fold(0.0, |m: f32, (a, b)| m.max((a - b).abs()));
    println!("the game's rule as a proposition: its means {off:.4} off at the most");
    assert!(off < 0.005);
    let look = |kind| Look { kind, ..Look::default() };
    let was = [sand, 3].map(|k| b.viewed(&look(k), p.layers()));
    painted(b, &mut p, "fn painted(uv: vec2f) -> vec2f {\n  let w = 0.5 + 0.5 * sin(6.2831853 * 40.0 * uv.x);\n  return vec2f(w, w);\n}\n");
    let another = b.viewed(&look(sand), p.layers());
    assert!(apart(&was[0], &another).1 > 50_000, "it is another sand");
    assert!(apart(&was[1], &b.viewed(&look(3), p.layers())).1 < 200, "the rock is as it was");
    painted(b, &mut p, "fn painted(uv: vec2f) -> vec2f {\n  return uvv;\n}\n");
    let wrong = p.wrong.clone().unwrap_or_default();
    println!("a wrong one: {wrong}");
    assert_eq!(wrong, "line 2: no definition in scope for identifier: `uvv`");
    assert!(p.layers().is_some(), "as it last was");
    std::fs::remove_dir_all(file.parent().unwrap()).ok();
}

/// Waits until the card has done what it was sent. A batch it works at for two seconds is taken for a hang by Windows, which starts the card again: what waits for it without end then
/// never comes back (2026-12-24: twelve minutes, every other session's turns held).
fn answered(d: &wgpu::Device) {
    let limit = std::time::Duration::from_secs(20);
    d.poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(limit) }).expect("the card answers: send it less at once");
}

/// What stones laid on it, and an autumn's leaves, take of a frame, the ground worked out anew at every point of a view of 1920 by 1080: a view drawn some 0.3 s long, the least of six such
/// runs. The game's rings, painted once, would not pay it again each frame. A timing: by hand, alone on the machine.
#[test]
#[ignore = "a timing"]
fn what_stones_on_a_ground_cost() {
    deep(stones_cost);
}
fn stones_cost() {
    let Some(b) = Bench::new() else { return };
    let (stones, leaves) = (b.sheet("stones"), b.sheet("leaves"));
    let into = b.wide();
    for (from, far, down) in &FROM[..3] {
        let all = [("earth", 1, None, None), ("earth, stones", 1, Some(0), None), ("earth, leaves", 1, None, Some(0)), ("earth, both", 1, Some(0), Some(0)), ("sand", 6, None, None), ("sand, stones and their tails", 6, Some(0), None)];
        for (name, kind, on, fell) in all {
            let much = [if on.is_some() { 0.5 } else { 0.0 }; 2];
            let look = Look { kind, on, much, fell, season: Some(1), under: 1.0, eye: Eye::from(*far, *down), ..Look::default() };
            println!("{from}, {name}: {:.3} ms", b.takes(&into, &look, [stones.layers().map(|l| l.0), leaves.layers().map(|l| l.0)], None));
        }
    }
}

/// The same of each ice, beside today's: clear ice and a lake's plates are looked into, worked out anew at every point of every frame in the game too (rust-plan/20, part 15).
#[test]
#[ignore = "a timing"]
fn what_ice_costs() {
    deep(ice_costs);
}
fn ice_costs() {
    let Some(b) = Bench::new() else { return };
    let into = b.wide();
    let ices: Vec<Proposed> = of(&b.root, ICE).into_iter().map(|p| b.done(p)).collect();
    for (from, far, down) in &FROM[..3] {
        let look = Look { kind: ICE, eye: Eye::from(*far, *down), ..Look::default() };
        let today = b.takes(&into, &look, [None, None], None);
        let each: Vec<String> = ices.iter().map(|p| format!("{} {:+.2}", p.name, b.takes(&into, &look, [None, None], p.layers()) - today)).collect();
        println!("{from}: today's {today:.2} ms; {}", each.join(", "));
    }
}

/// What each proposition takes the card to paint, beside the game's own rule for its kind: a layer painted 40 times over, the least of six such runs; and
/// how long its program takes to make, whose first time alone counts (the card keeps it after). A timing: by hand, alone on the machine.
#[test]
#[ignore = "a timing"]
fn what_a_layer_costs_to_paint() {
    deep(layers_cost);
}
fn layers_cost() {
    const TIMES: u32 = 40;
    let Some(b) = Bench::new() else { return };
    let (d, scene) = (&b.card.device, &b.view.scene);
    let side = scene.painted().unwrap().width();
    let into = d.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: F::Rgba8Unorm,
        usage: U::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let (into, nothing) = (into.create_view(&Default::default()), layout(d, "nothing", &[]));
    let none = d.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &nothing, entries: &[] });
    println!("a layer of {side} by {side} points");
    for kind in &KINDS {
        let mut files: Vec<PathBuf> = std::fs::read_dir(b.root.join("ascended/textures").join(kind.folder)).into_iter().flatten().flatten().map(|e| e.path()).collect();
        files.sort();
        let rules: Vec<Option<PathBuf>> = if files.is_empty() { vec![] } else { [None].into_iter().chain(files.into_iter().map(Some)).collect() };
        for rule in rules {
            let text = rule.as_ref().map(|f| std::fs::read_to_string(f).unwrap());
            let [_, pixels, _] = Files::read(&b.root).unwrap().paint(text.as_deref()).unwrap();
            let from = std::time::Instant::now();
            let program = b.program(&pixels.text, &nothing, &[F::Rgba8Unorm]);
            let made = from.elapsed().as_secs_f64();
            let least = [0, 1].map(|v| {
                let mut frame = Look::default().frame(&b.view.flown.moment.frame, None);
                (frame.u_paint_seed, frame.u_paint_material, frame.u_paint_variant) = (b.view.flown.over.light.sky.seed, kind.paints as i32, v);
                let told = b.block(bytemuck::bytes_of(&*frame));
                let shared: Vec<wgpu::BindGroup> =
                    scene.programs.shared.iter().zip(draw::alone::SHARED).map(|(l, binds)| scene.lent(d, ("a layer's", l, binds), &[("fr", &told)], &[]).unwrap()).collect();
                let run = || {
                    let mut encoder = d.create_command_encoder(&Default::default());
                    for _ in 0..TIMES {
                        let ops = wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store };
                        let colours = [Some(wgpu::RenderPassColorAttachment { view: &into, depth_slice: None, resolve_target: None, ops })];
                        let mut p = encoder.begin_render_pass(&wgpu::RenderPassDescriptor { label: None, color_attachments: &colours, ..Default::default() });
                        p.set_pipeline(&program);
                        shared.iter().chain([&none]).enumerate().for_each(|(g, group)| p.set_bind_group(g as u32, group, &[]));
                        p.draw(0..3, 0..1);
                    }
                    let sent = encoder.finish();
                    let from = std::time::Instant::now();
                    b.card.queue.submit([sent]);
                    answered(d);
                    from.elapsed().as_secs_f64() * 1000.0 / f64::from(TIMES)
                };
                (0..6).map(|_| run()).fold(f64::MAX, f64::min)
            });
            let name = rule.map_or("today's".into(), |f| f.file_stem().unwrap().to_string_lossy().to_uppercase());
            println!("{}, {name}: {:.3} ms its first face, {:.3} its second; its program made in {made:.2} s", kind.name, least[0], least[1]);
        }
    }
}
