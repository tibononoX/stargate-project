//! The screens over the game (`ui`): the window's events made into what they are told, where one is made into what they show, what they draw laid
//! over the frame, and the player's settings, read at the start and written when changed, put to work in the world, the scene and the window.
use std::path::PathBuf;
use std::time::Instant;

use draw::scene::Scene;
use rules::vec3::cross3;
use ui::settings::{Api, Edges, Settings};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::keyboard::PhysicalKey;
use world::moment::Reach;
use world::other_world::lat_lon_on_planet;
use world::pieces::nodes::Detail;

use crate::card::Card;
use crate::flown::Flown;

/// The settings' file, beside the program's own files (out of git).
pub const FILE: &str = "settings.json";
/// The galaxy's radius, light years (rules' `galaxy::place`).
const GALAXY: f64 = 52_000.0;
const AU: f64 = 1.495_978_707e11;

pub struct Screened {
    pub ui: ui::Screens,
    painter: Option<draw::screens::Screens>,
    pub input: ui::Input,
    file: Option<PathBuf>,
    began: Instant,
    here: ui::Here,
    /// Whether one was seated when the hints were last made.
    hinted: Option<bool>,
    /// The galaxy's seed last shown, and where its system is in the galaxy.
    galaxy: (Option<u32>, Option<[f64; 2]>),
}

impl Screened {
    /// The settings read from `file` (none: a run that tries or times something, which plays as the game's own defaults and writes nothing).
    pub fn new(file: Option<PathBuf>, dev: bool) -> Screened {
        let settings = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()).map_or_else(Settings::default, |w| Settings::read(&w));
        Screened {
            ui: ui::Screens::new(settings, dev),
            painter: None,
            input: ui::Input::default(),
            file,
            began: Instant::now(),
            here: ui::Here::default(),
            hinted: None,
            galaxy: (None, None),
        }
    }
    /// The settings a run starts with, before its window: whether it is to speak to the card by Vulkan.
    pub fn vulkan(file: &std::path::Path) -> bool {
        std::fs::read_to_string(file).is_ok_and(|w| Settings::read(&w).graphics.api == Api::Vulkan)
    }

    /// A window's event, as far as the screens are told it.
    pub fn event(&mut self, e: &WindowEvent) {
        let i = &mut self.input;
        match e {
            WindowEvent::CursorMoved { position, .. } => i.pointer = Some([position.x as f32, position.y as f32]),
            WindowEvent::CursorLeft { .. } => i.pointer = None,
            WindowEvent::MouseInput { state, button, .. } => i.clicks.push((usize::from(*button == MouseButton::Right), *state == ElementState::Pressed)),
            WindowEvent::MouseWheel { delta: MouseScrollDelta::LineDelta(_, y), .. } => i.wheel += y,
            WindowEvent::MouseWheel { delta: MouseScrollDelta::PixelDelta(p), .. } => i.wheel += p.y as f32 / 40.0,
            WindowEvent::KeyboardInput { event, .. } => {
                let down = event.state == ElementState::Pressed;
                if let (PhysicalKey::Code(k), false) = (event.physical_key, event.repeat)
                    && let Some(key) = crate::controls::named(k)
                {
                    i.keys.push((key, down));
                }
                if let (true, Some(t)) = (down, &event.text) {
                    i.text.extend(t.chars().filter(|c| !c.is_control()));
                }
            }
            _ => {}
        }
    }

    /// The card was lost: what was on it is made again on the next.
    pub fn lost(&mut self) {
        self.painter = None;
        self.ui.again();
    }

    /// The screens drawn over `into`, a window `size` px, as `flown` is now. Gives what they ask.
    pub fn draw(
        &mut self,
        card: &Card,
        encoder: &mut wgpu::CommandEncoder,
        into: &wgpu::TextureView,
        size: [u32; 2],
        format: wgpu::TextureFormat,
        flown: Option<&Flown>,
    ) -> ui::Asked {
        self.input.size = size;
        self.input.time = self.began.elapsed().as_secs_f64();
        let full = self.ui.shown.is_some() || self.ui.dev.0;
        if let Some(f) = flown {
            let seated = f.seated;
            if self.hinted != Some(seated) {
                self.hints(seated);
            }
            if full {
                self.here_of(f);
            }
        }
        let (shapes, asked) = self.ui.frame(&mut self.input, &self.here);
        if !shapes.none() {
            let painter = self.painter.get_or_insert_with(|| draw::screens::Screens::new(&card.device, format));
            painter.draw(&card.device, &card.queue, encoder, into, size, shapes);
        }
        if asked.changed {
            self.write();
        }
        asked
    }

    fn hints(&mut self, seated: bool) {
        let c = self.ui.settings.controls.controls();
        let key = |p: &[sim::binds::Press]| p.first().map(|p| ui::controls::bound_name(&ui::controls::Bound::Press(p.clone())));
        let b = &c.binds.buttons;
        self.here.hints = if seated {
            [(key(&b[sim::binds::LEAVE]), "Hold to leave the seat"), (key(&b[sim::binds::POWER]), "Power"), (Some(ui::controls::key_name(&c.own[1])), "Change the view")]
                .into_iter()
                .filter_map(|(k, d)| Some((k?, d)))
                .collect()
        } else {
            Vec::new()
        };
        self.hinted = Some(seated);
    }

    /// Where one is, its world, its system, its galaxy, as the screens tell them.
    fn here_of(&mut self, f: &Flown) {
        let place = f.over.place();
        let facts = &place.mapped.facts;
        let seed = facts.seed;
        let here = lat_lon_on_planet(seed, place.globe.to_map(f.at.up)).map(f64::to_degrees);
        let gate = lat_lon_on_planet(seed, place.gate.place.up).map(f64::to_degrees);
        let heavens = &f.over.light.hour.heavens;
        let in_space = f.ship.as_ref().is_some_and(|s| s.flying.aloft.is_some());
        self.here.world = match facts.which.body {
            world::other_world::Body::Gate => format!("World {seed}"),
            _ => format!("World {seed}, {}", facts.body.id),
        };
        // (The hour at the gate, and as far again as one is east of it.)
        self.here.hour = Some((heavens.hour + (here[1] - gate[1]) / 15.0).rem_euclid(24.0));
        self.here.on = (!in_space).then_some([here[0], here[1], f.high()]);
        let chart = ui::Chart {
            radius: f.over.radius() / 1000.0,
            day: facts.env.day.minutes / 60.0,
            gravity: facts.body.mass / (facts.body.radius * facts.body.radius),
            gate: Some(gate),
            here: (!in_space).then_some(here),
        };
        let s = &facts.system;
        // (Each planet where it is now, about the star, in the plane of the seat's orbit.)
        let sun = heavens.sun.map(|v| v * heavens.sun_far);
        let seat = sun.map(|v| -v);
        let near = heavens.planets.iter().map(|p| p.way.map(|v| v * p.far)).find(|p| rules::vec3::length3(cross3(*p, sun)) > 1.0).unwrap_or([0.0, 0.0, 1.0]);
        let n = unit(cross3(seat, [near[0] - sun[0], near[1] - sun[1], near[2] - sun[2]]));
        let (u, v) = (unit(seat), unit(cross3(n, unit(seat))));
        let flat = |p: [f64; 3]| [dot(p, u) / AU, dot(p, v) / AU];
        let system = s
            .planets
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let now = heavens.planets.iter().find(|n| n.index == i).map(|n| n.way.map(|w| w * n.far)).map(|w| [w[0] - sun[0], w[1] - sun[1], w[2] - sun[2]]);
                let at = now.map_or_else(|| if p.gate { flat(seat) } else { [p.distance, 0.0] }, flat);
                ui::Body {
                    name: p.name.map_or_else(|| format!("Planet {}", i + 1), Into::into),
                    at,
                    orbit: p.distance,
                    here: now.is_none() && p.gate,
                    gate: p.gate,
                    giant: p.kind.giant(),
                    moons: p.moons,
                }
            })
            .collect();
        if self.galaxy.0 != Some(seed) {
            self.galaxy = (Some(seed), rules::galaxy::Galaxy::new().place_of_seed(seed).map(|[x, _, z]| [x, z]));
        }
        let galaxy = self.galaxy.1.map(|here| ui::Galaxy { here, radius: GALAXY });
        let star = format!("{:.0} K, {:.2} times the Sun's light", s.star.temperature, s.star.luminosity);
        self.here.map = Some(ui::Map { world: self.here.world.clone(), chart: Some(chart), system, star, galaxy });
        self.here.dev = self.ui.dev.0.then(|| {
            vec![
                format!("World {seed}, {:?}", facts.which.body),
                format!(
                    "{:.1} m up; {}",
                    f.high(),
                    if f.walks {
                        "on foot"
                    } else if f.seated {
                        "in the jumper"
                    } else {
                        "flying free"
                    }
                ),
                format!("{:.3}° {:.3}°", here[0], here[1]),
                format!("Its clock: {:.0} ms", f.now()),
            ]
        });
    }

    /// The settings put to work: in the world flown, its scene, the window.
    pub fn apply(&self, flown: Option<&mut Flown>, scene: Option<&mut Scene>, window: &winit::window::Window) {
        let s = &self.ui.settings;
        let g = &s.graphics;
        if let Some(f) = flown {
            f.paced(s.game.clock.pace());
            f.widen(s.game.wide);
            f.motion = f64::from(s.game.motion);
            let c = s.controls.controls();
            (f.controls.binds, f.controls.own, f.controls.speed) = (c.binds, [c.own[0], c.own[1]], f64::from(c.look));
            f.detailed(g.land.of([
                Detail { k: 2.5, finest: 120.0, morph: 0.3 },
                Detail { k: 3.0, finest: 160.0, morph: 0.3 },
                Detail::default(),
                Detail { k: 6.0, finest: 300.0, morph: 0.3 },
            ]));
            let near = g.ground.of([200.0f32, 230.0, 270.0, 400.0]) - 35.0;
            f.over.under.reach = Reach {
                near: [near * 130.0 / 235.0, near],
                grass: g.grass.of([200.0, 500.0, 750.0, 1000.0]),
                trees: g.trees.of([3000.0, 5000.0, 6500.0, 8000.0]),
                parallax: g.ground.of([0.0, 6.0, 10.0, 15.0]),
            };
        }
        if let Some(scene) = scene {
            scene.smoothing().edges = match g.edges {
                Edges::Off => draw::smooth::Edges::Off,
                Edges::Simple => draw::smooth::Edges::Simple,
                Edges::Frames => draw::smooth::Edges::Frames,
            };
        }
        let full = window.fullscreen().is_some();
        if full != g.full_screen {
            window.set_fullscreen(g.full_screen.then_some(winit::window::Fullscreen::Borderless(None)));
        }
    }

    /// The hour where one is set to `hour`.
    pub fn hour(&self, f: &mut Flown, hour: f64) {
        if let Some(now) = self.here.hour {
            f.later((hour - now + 12.0).rem_euclid(24.0) - 12.0);
        }
    }

    /// How long a frame is to take at the least, s; none, no limit.
    pub fn frame_time(&self) -> Option<f64> {
        let l = self.ui.settings.graphics.limit;
        (l > 0).then(|| 1.0 / f64::from(l))
    }

    fn write(&self) {
        if let Some(f) = &self.file {
            let _ = std::fs::write(f, self.ui.settings.written());
        }
    }
}

/// A run that plays, not one that tries or times something: it reads the player's settings and writes them.
pub fn plays(t: &crate::told::Told) -> bool {
    t.shot.is_none() && t.time.is_none() && t.tour.is_none() && t.pops.is_none() && t.weigh.is_none() && t.sunmap.is_none() && t.lights.is_none()
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt().max(1e-30);
    a.map(|v| v / l)
}
