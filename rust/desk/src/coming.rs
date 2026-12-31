//! A world made beside its window, on a thread of its own (`Maker`: the game's, and each view's of the Ascended Editor), and the game's window
//! meanwhile (`Coming`): the player's from its first moment, moved, sized, closed as any other, its loading screen drawn at their frame rate. (The
//! owner, 2026-12-23: "During loading even tho the windows actually works fine, the window hangs visually": made by the window's own thread, which
//! then answered Windows nothing for as long as the shaders took, it was greyed after 5 s and told as not responding.)
use std::borrow::Borrow;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use web_time::Instant;

use base::jobs::Pool;
use draw::scene::Scene;
use winit::event::WindowEvent;
use winit::window::Window;
use world::worlds::Which;

use crate::card::Card;
use crate::flown::Flown;
use crate::loading::{Loading, STEPS, called};
use sim::person::holds::Figure;

use crate::open;
use crate::screened::Screened;
use crate::telemetry::Telemetry;
use crate::told::Told;
use crate::window::{Opened, Screen};

#[cfg(not(target_arch = "wasm32"))]
/// Its maker's stack, bytes: as large as the first thread's (`build.rs`), which made it before.
const STACK: usize = 8 << 20;
/// What makes it: a thread of its own.
#[cfg(not(target_arch = "wasm32"))]
type Hand = std::thread::JoinHandle<Result<(Flown, Scene), String>>;
#[cfg(not(target_arch = "wasm32"))]
fn begun(made: impl FnOnce() -> Result<(Flown, Scene), String> + Send + 'static) -> Result<Hand, String> {
    std::thread::Builder::new().name("the world's making".into()).stack_size(STACK).spawn(made).map_err(|e| e.to_string())
}
/// A page has no thread for it yet: made all at once by the page's own, held meanwhile, once its loading screen was seen.
#[cfg(target_arch = "wasm32")]
struct Hand {
    from: Instant,
    made: Box<dyn FnOnce() -> Result<(Flown, Scene), String>>,
}
#[cfg(target_arch = "wasm32")]
impl Hand {
    fn is_finished(&self) -> bool {
        self.from.elapsed() > EACH * 10
    }
    fn join(self) -> std::thread::Result<Result<(Flown, Scene), String>> {
        Ok((self.made)())
    }
}
#[cfg(target_arch = "wasm32")]
fn begun(made: impl FnOnce() -> Result<(Flown, Scene), String> + 'static) -> Result<Hand, String> {
    Ok(Hand { from: Instant::now(), made: Box::new(made) })
}
/// A frame each so long where the player sets no limit.
const EACH: Duration = Duration::from_millis(16);

/// A world being made on a thread of its own, with the scene it is drawn in, and how far it has come. Let go of before its end, it is made to its end
/// for no one, its shaders kept for the next time.
pub struct Maker {
    which: Which,
    /// The first of a new save, drawn as it is made.
    first: Option<crate::away::First>,
    /// The step it is at, how far into it (`loading::STEPS`).
    at: Arc<Mutex<(usize, f64)>>,
    thread: Hand,
}
impl Maker {
    /// A world begun for a picture so large, of that format, `who` played there; `pool` by whoever holds it, for as long as the world is made.
    pub fn new<P: Borrow<Pool> + Send + Sync + 'static>(
        pool: Arc<P>,
        card: &Card,
        (told, root): (&Told, &Path),
        (which, who): (Which, Figure),
        window: ([u32; 2], wgpu::TextureFormat),
    ) -> Result<Maker, String> {
        let at = Arc::<Mutex<(usize, f64)>>::default();
        let (card, step, by, cache) = (card.clone(), at.clone(), told.by, crate::files::cache(root));
        let from = crate::start::From { cache: Some(cache.clone()), who, ..told.from.clone() };
        let made = move || {
            let trust = open::trust(&card, by, &cache);
            let told = &mut |k, within| *step.lock().unwrap_or_else(PoisonError::into_inner) = (k, within);
            let (mut flown, scene) = Flown::new_told(&card, (*pool).borrow(), which, &from, window, trust, told)?;
            flown.others.ahead.kinds.ahead = true;
            draw::recorders::ready(&card.device);
            Ok((flown, scene))
        };
        Ok(Maker { which, first: told.from.first.clone(), at, thread: begun(made)? })
    }
    pub fn which(&self) -> Which {
        self.first.as_ref().map_or(self.which, |f| Which::gate(f.seed()))
    }
    /// How far it has come, for its loading screen.
    pub fn loading(&self) -> Loading {
        let (step, within) = *self.at.lock().unwrap_or_else(PoisonError::into_inner);
        Loading { which: self.which(), step, within }
    }
    /// Whether it is made, or could not be.
    pub fn there(&self) -> bool {
        self.thread.is_finished()
    }
    /// The world, its scene; waited for, if it is not there yet.
    pub fn taken(self) -> Result<(Flown, Scene), String> {
        self.thread.join().map_err(|_| "the world's making failed")?
    }
}

/// What there is before a world: the window, its card, its screens; the run's log, begun with them: who gives up while it loads is told of too.
pub(crate) type Begun = (Arc<Window>, Screen, Screened, Telemetry);

pub(crate) struct Coming {
    pub window: Arc<Window>,
    pub screen: Screen,
    pub screened: Screened,
    telemetry: Telemetry,
    maker: Maker,
    /// When its next frame is to be drawn.
    next: Instant,
}
impl Coming {
    /// A world begun, for this window as large as it is.
    pub fn new((window, screen, screened, telemetry): Begun, o: &Arc<Opened>, which: Which) -> Result<Coming, String> {
        let size = [screen.config.width, screen.config.height];
        let maker = Maker::new(o.clone(), &screen.card, (&o.told, &o.root), (which, screened.ui.settings.game.person.figure()), (size, screen.config.format))?;
        Ok(Coming { window, screen, screened, telemetry, maker, next: Instant::now() })
    }
    /// Whether it is made, or could not be.
    pub fn there(&self) -> bool {
        self.maker.there()
    }
    /// What it was made for; the world, its scene.
    pub fn taken(mut self) -> Result<(Begun, (Flown, Scene)), String> {
        let short = |e| if self.screen.card.short() { crate::window::NONE_LEFT.into() } else { e };
        let made = self.maker.taken().map_err(short).inspect_err(|e| self.telemetry.stopped(e))?;
        Ok(((self.window, self.screen, self.screened, self.telemetry), made))
    }
    /// Its window shut before it is there: how far it had come.
    pub fn left(&mut self) {
        let l = self.maker.loading();
        self.telemetry.said(&format!("shut while it opened {}: {}, {:.0} %", called(l.which), STEPS[l.step.min(STEPS.len() - 1)], l.within * 100.0));
        self.telemetry.ends("its window shut");
    }
    /// When the next frame is to be drawn: now, and its window asked for it, or that time.
    pub fn waits(&mut self) -> Option<Instant> {
        let now = Instant::now();
        if now < self.next {
            return Some(self.next);
        }
        self.next = now + self.screened.frame_time().map_or(EACH, Duration::from_secs_f64);
        self.window.request_redraw();
        None
    }
    pub fn sized(&mut self, wide: u32, tall: u32) {
        self.screen.sized(wide, tall);
    }
    /// A frame of its loading screen.
    pub fn frame(&mut self) {
        loading_frame(&self.screen, &mut self.screened, self.maker.loading());
    }
}

/// Whether it is the window's own affair, not the game's: all that is heard till a world is loaded, the last of its land, trees and light with it (the
/// owner, 2026-12-23: "make sure the game cannot be interacted with WHILE loading").
pub(crate) fn windows_own(e: &WindowEvent) -> bool {
    matches!(e, WindowEvent::CloseRequested | WindowEvent::Resized(_) | WindowEvent::Focused(_) | WindowEvent::RedrawRequested)
}

/// A frame of the loading screen alone, on black, before there is a world to draw.
fn loading_frame(s: &Screen, screened: &mut Screened, l: Loading) {
    let Some(frame) = s.frame() else { return };
    let into = frame.texture().create_view(&Default::default());
    let mut encoder = s.card.device.create_command_encoder(&Default::default());
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("loading"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &into,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    }));
    screened.loading(Some(l));
    let _ = screened.draw(&s.card, &mut encoder, &into, [s.config.width, s.config.height], s.config.format, None, (Vec::new(), &[]));
    s.card.queue.send(encoder.finish());
    frame.shown(&s.card.queue);
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::event::{DeviceId, ElementState, MouseButton, MouseScrollDelta, TouchPhase};

    #[test]
    fn a_world_being_loaded_takes_nothing_from_the_player() {
        let device_id = DeviceId::dummy();
        let own = [WindowEvent::CloseRequested, WindowEvent::Resized([800, 600].into()), WindowEvent::Focused(false), WindowEvent::RedrawRequested];
        assert!(own.iter().all(windows_own), "sized, closed and drawn as ever");
        let play = [
            WindowEvent::MouseInput { device_id, state: ElementState::Pressed, button: MouseButton::Left },
            WindowEvent::MouseWheel { device_id, delta: MouseScrollDelta::LineDelta(0.0, 1.0), phase: TouchPhase::Moved },
            WindowEvent::CursorMoved { device_id, position: [10.0, 10.0].into() },
        ];
        assert!(!play.iter().any(windows_own));
    }
}
