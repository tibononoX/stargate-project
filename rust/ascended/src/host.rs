//! The editor's window (docs/ascended-editor-plan/02-the-program.md §5): the game's card and a surface, one egui context in the gate room's
//! look, one painter (`draw::screens`). A frame: egui's layout first (it gives the view's rectangle), then the world's frame into the view's
//! pictures, lent to the painter, then the painter over the window; a lost card met. The world runs only while the window has the focus. Its
//! thread makes no world: each is made beside it (`crate::coming`), so that it answers Windows all the while.
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::Pool;
use desk::card::Card;
use desk::reports::Reports;
use desk::window::Maker;
use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, ViewportId, pos2, vec2};
use packet::screens::Shapes;
use winit::application::ApplicationHandler;
use winit::event::{DeviceEvent, ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{KeyCode, PhysicalKey};
use winit::window::{Window, WindowId};

use crate::aim::keyed;
use crate::brought::Stand;
use crate::coming::{With, viewers};
use crate::layout::Layout;
use crate::tab::{Bare, Host, Over};
use crate::view::View;
use crate::views::{Shown, Views};

mod driven;
mod grounds;

/// `--shot` is taken so many frames after the world is first shown: its land in, its edges smoothed.
const SHOT_AFTER: u32 = 600;

pub struct Opened {
    pub told: desk::told::Told,
    pub root: PathBuf,
    /// `--state`: the state file (`state::file` if none); a run for `--shot` reads it, never writes it.
    pub state: PathBuf,
    /// (Held by the worlds being made too.)
    pub pool: Arc<Pool>,
    pub reports: Arc<Reports>,
    /// `--shot`: the window's picture written there once the world has settled, then it shuts.
    pub shot: Option<PathBuf>,
    /// `--open`: that world opened in place once the first is shown (the Worlds tab's door, tried), the shot waiting for it.
    pub open: Option<world::worlds::Which>,
    /// `--size`: the window's first size, pixels (else 1600 x 960 of Windows' own points).
    pub size: Option<[u32; 2]>,
    /// Wakes the loop with the viewport a repaint was asked for (`outs::redraws`).
    pub proxy: winit::event_loop::EventLoopProxy<egui::ViewportId>,
}
impl Opened {
    /// What its worlds are made with, on the card of `s`.
    fn with<'a>(&'a self, s: &'a Screen) -> With<'a> {
        With { pool: &self.pool, card: &s.card, format: s.config.format, told: &self.told, root: &self.root }
    }
}

struct Screen {
    card: Card,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    painter: draw::screens::Screens,
}

impl Screen {
    fn new(told: &desk::told::Told, window: &Arc<Window>) -> Result<Screen, String> {
        let (card, surface) = Card::for_window(told.by, window.clone())?;
        let can = surface.get_capabilities(&card.adapter);
        // (The colours as they are to be shown: the world's picture and egui's are.)
        let format = can.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).or(can.formats.first().copied()).ok_or("the window takes no picture")?;
        let inner = window.inner_size();
        let mut config = surface.get_default_config(&card.adapter, inner.width.max(1), inner.height.max(1)).ok_or("the window is not the card's")?;
        config.format = format;
        // (Driven: its picture read back when an order asks for it.)
        if told.drive.is_some() {
            config.usage |= can.usages & wgpu::TextureUsages::COPY_SRC;
        }
        config.present_mode = wgpu::PresentMode::AutoVsync;
        surface.configure(&card.device, &config);
        let painter = draw::screens::Screens::new(&card.device, format);
        Ok(Screen { card, surface, config, painter })
    }
}

pub struct Program {
    o: Opened,
    window: Option<Arc<Window>>,
    screen: Option<Screen>,
    /// The first world while it is made; the views once it is there.
    coming: Option<Maker>,
    views: Option<Views>,
    layout: Layout,
    /// Where its window stands, kept between runs (`state::Placed`).
    placed: Option<crate::state::Placed>,
    /// Moved or sized since: read at the next frame, once Windows has said whether it is maximised (it moves it first).
    placing: bool,
    /// The tabs' windows out, and whether the editor's own window has the focus (the world runs while one of them has it).
    outs: crate::outs::Outs,
    main_focused: bool,
    ctx: egui::Context,
    events: Vec<Event>,
    modifiers: Modifiers,
    /// The pointer, in the window's pixels; the edge of our frame it would size the window by.
    at: Option<[f64; 2]>,
    edge: Option<ui::chrome::Edge>,
    shaped: desk::shaped::Shaped,
    caught: desk::caught::Caught,
    toast: Option<ui::Toast>,
    start: Instant,
    out: Shapes,
    paced: Instant,
    /// How long a frame is to take at the least, as the player's settings have it (none: no limit).
    each: Option<Duration>,
    again: Option<Instant>,
    /// Frames drawn since the view shown was, for `--shot`; which it was.
    shown: (u32, Shown),
    /// `--drive`: its orders.
    driven: Option<driven::Driving>,
    pub failed: Option<String>,
}

fn context(proxy: &winit::event_loop::EventLoopProxy<egui::ViewportId>) -> egui::Context {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    // (A window out is a window of ours, its pass run by us: never one of egui's drawn inside the editor's.)
    ctx.set_embed_viewports(false);
    let proxy = proxy.clone();
    ctx.set_request_repaint_callback(move |asked| {
        if asked.delay.is_zero() {
            proxy.send_event(asked.viewport_id).ok();
        }
    });
    ctx
}

impl Program {
    pub fn new(o: Opened) -> Program {
        let mut state = crate::state::read(&o.state);
        // (Driven: a window of its own size, no tab out before its owner's windows.)
        if o.told.drive.is_some() {
            (state.window, state.out) = (None, Vec::new());
        }
        let caught = desk::caught::Caught::driven(o.told.drive.is_some());
        let (ctx, whose) = (context(&o.proxy), o.told.session());
        let each = desk::screened::Screened::reading(&o.root.join(desk::screened::FILE)).frame_time().map(Duration::from_secs_f64);
        Program {
            o,
            each,
            window: None,
            screen: None,
            coming: None,
            views: None,
            layout: Layout::new(state.front, state.kept, (state.dock.as_ref(), &state.out)).set(state.settings).run_by(whose),
            placed: state.window,
            placing: false,
            outs: Default::default(),
            main_focused: true,
            ctx,
            events: Vec::new(),
            modifiers: Modifiers::NONE,
            at: None,
            edge: None,
            shaped: Default::default(),
            caught,
            toast: None,
            start: Instant::now(),
            out: Shapes::default(),
            paced: Instant::now(),
            again: None,
            shown: (0, Shown::World),
            driven: None,
            failed: None,
        }
    }

    /// The editor's window: our own frame, its size `--size`'s, else where it stood last (`state::Placed`, on the screens there are now), else
    /// 1600 x 960 points; never under 1024 x 640.
    fn attributes(&self, title: String, screens: &[([i32; 2], [u32; 2])]) -> winit::window::WindowAttributes {
        let a = Window::default_attributes().with_title(title).with_decorations(false).with_min_inner_size(winit::dpi::LogicalSize::new(1024.0, 640.0));
        match (self.o.size, self.placed.map(|p| p.on(screens))) {
            (Some([w, h]), _) => a.with_inner_size(winit::dpi::PhysicalSize::new(w, h)),
            (None, Some(p)) => {
                let a = a.with_inner_size(winit::dpi::PhysicalSize::new(p.size[0], p.size[1]));
                p.at.map_or(a.clone(), |[x, y]| a.with_position(winit::dpi::PhysicalPosition::new(x, y)))
            }
            (None, None) => a.with_inner_size(winit::dpi::LogicalSize::new(1600.0, 960.0)),
        }
    }
    /// Its window sized again: its pictures so large, where it stands read at the next frame.
    fn resized(&mut self, size: winit::dpi::PhysicalSize<u32>) {
        if let Some(s) = &mut self.screen {
            (s.config.width, s.config.height) = (size.width.max(1), size.height.max(1));
            s.surface.configure(&s.card.device, &s.config);
        }
        self.placing = true;
    }
    /// Where its window stands now, kept: its corner and its size as it is neither maximised nor minimised; whether it is maximised.
    fn place(&mut self) {
        let Some(w) = &self.window else { return };
        if w.is_minimized() == Some(true) || self.o.size.is_some() {
            return;
        }
        let whole = w.is_maximized();
        let (size, at) = (w.inner_size(), w.outer_position().ok());
        let mut p = self.placed.unwrap_or(crate::state::Placed { at: None, size: [size.width, size.height], whole });
        if !whole && size.width > 0 && size.height > 0 {
            (p.size, p.at) = ([size.width, size.height], at.map(|a| [a.x, a.y]).or(p.at));
        }
        p.whole = whole;
        self.placed = Some(p);
    }

    fn ppp(&self) -> f32 {
        self.window.as_deref().map_or(1.0, scale) * self.layout.settings.interface
    }

    /// A lost card: another, the world made again on it, a new egui context, each tab made again from what it keeps.
    fn lost(&mut self) -> Result<(), String> {
        if self.again.is_some_and(|t| t.elapsed() < Duration::from_secs(5)) {
            return Err("the card is lost again as soon as it is had".into());
        }
        self.again = Some(Instant::now());
        let Some(window) = &self.window else { return Ok(()) };
        self.screen = None;
        let screen = Screen::new(&self.o.told, window)?;
        if self.coming.is_some() {
            self.coming = Some(self.o.with(&screen).first(first_size(&screen))?);
        }
        if let Some(vs) = &mut self.views {
            for v in vs.each() {
                v.again(&screen.card, &self.o.pool, &self.o.root, self.o.told.by, screen.config.format)?;
            }
            vs.begun_again();
            vs.textures.iter_mut().for_each(|t| t.again());
        }
        self.o.reports.card(&screen.card);
        self.outs.again(&screen.card, screen.config.format)?;
        self.screen = Some(screen);
        self.ctx = context(&self.o.proxy);
        self.layout.again();
        println!("the card was lost; another, and the world on it");
        Ok(())
    }

    /// The first world taken in once it is made: its view opened, the tabs that waited for a world with the next pass.
    fn arrived(&mut self) -> Result<(), String> {
        let (Some(s), Some(made)) = (&self.screen, self.coming.take_if(|m| m.there())) else { return Ok(()) };
        let mut v = self.o.with(s).view(made, None)?;
        v.focus(self.focused());
        self.views = Some(Views::new(v));
        Ok(())
    }
    /// Whether one of the editor's windows has the focus. (A `--shot` run keeps beating its world without: the desktop's owner may be at work in
    /// another window meanwhile.)
    fn focused(&self) -> bool {
        self.main_focused || self.outs.focused() || self.o.shot.is_some() || self.apart()
    }
    /// Whether what is shown waits for its world, its loading screen up.
    fn waits(&self) -> bool {
        self.views.as_ref().is_none_or(|vs| vs.loading().is_some())
    }

    fn draw(&mut self, events: &ActiveEventLoop) -> Result<(), String> {
        if std::mem::take(&mut self.placing) {
            self.place();
        }
        if self.screen.as_ref().is_some_and(|s| s.card.lost()) {
            self.lost()?;
        }
        self.arrived()?;
        self.synced(events)?;
        // (The interface's size, once its bar is let go: `settings`.)
        if self.layout.settings.taken(self.ctx.input(|i| i.pointer.any_down())) {
            self.window.as_ref().inspect(|w| w.request_redraw());
        }
        let interface = self.layout.settings.interface;
        let (focused, waits) = (self.focused(), self.waits());
        let (Some(window), Some(s)) = (&self.window, &mut self.screen) else { return Ok(()) };
        if let Some(vs) = &mut self.views {
            viewers(vs, &self.o.with(s), &self.o.reports);
            vs.hushed();
        }
        // (The computer's other half at work too while a loading screen is up.)
        self.o.pool.all_hands(waits);
        use wgpu::CurrentSurfaceTexture as T;
        let frame = match s.surface.get_current_texture() {
            T::Success(t) | T::Suboptimal(t) => t,
            T::Outdated | T::Lost => {
                s.surface.configure(&s.card.device, &s.config);
                return Ok(());
            }
            T::Validation => {
                s.card.lose();
                return Ok(());
            }
            _ => return Ok(()),
        };
        let size = [s.config.width, s.config.height];
        let ppp = scale(window) * interface;
        self.shaped.cut(window, ui::chrome::OFF * ppp);
        self.layout.stands.main = Stand::of(window, ppp);
        let mut raw = RawInput { screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, vec2(size[0] as f32, size[1] as f32) / ppp)), ..Default::default() };
        raw.viewport_id = ViewportId::ROOT;
        raw.viewports.entry(ViewportId::ROOT).or_default().native_pixels_per_point = Some(ppp);
        raw.time = Some(self.start.elapsed().as_secs_f64());
        raw.focused = focused;
        raw.events = std::mem::take(&mut self.events);
        let time = self.start.elapsed().as_secs_f64();
        for v in self.views.iter_mut().flat_map(Views::each) {
            v.screened.input.time = time;
        }
        let whole = window.is_maximized();
        let mut pass = Pass { views: self.views.as_mut(), coming: self.coming.as_ref(), o: &self.o, toast: &mut self.toast, ctx: &self.ctx };
        let mut asked = None;
        let mut full = self.ctx.run_ui(raw, |ui| asked = pass.laid(ui, &mut self.layout, None, whole));
        if let Some(d) = &mut self.driven {
            d.laid(&self.ctx, &full);
        }
        // (Its tabs' ends faded once they are told, or their words would be told once a band.)
        ui::look::fade(&self.ctx, &mut full.shapes);
        let prims = self.ctx.tessellate(std::mem::take(&mut full.shapes), full.pixels_per_point);
        self.out.clear();
        ui::shapes::fill(&mut self.out, &prims, &full.textures_delta, full.pixels_per_point);
        full.textures_delta.clear();
        let mut encoder = s.card.device.create_command_encoder(&Default::default());
        for v in self.views.iter_mut().flat_map(Views::each) {
            v.flown.over.light.clear_air = !self.layout.settings.haze;
            v.frame((&s.card, &self.o.pool, &self.o.reports), &mut encoder)?;
            v.lend(&mut s.painter, &s.card.device);
        }
        self.views.as_mut().map_or(Ok(()), |vs| vs.grounds((&s.card, &self.o.pool, &self.o.root), &mut encoder, &mut s.painter))?;
        let into = frame.texture.create_view(&Default::default());
        cleared(&mut encoder, &into);
        s.painter.draw(&s.card.device, &s.card.queue, &mut encoder, &into, size, &self.out);
        let shot = self.o.shot.clone().filter(|_| self.shown.0 > SHOT_AFTER);
        let picture = shot.as_ref().map(|_| offscreen(s, &mut encoder, size, &self.out));
        s.card.queue.submit([encoder.finish()]);
        self.views.iter_mut().flat_map(Views::each).for_each(View::sent);
        if let Some(d) = &mut self.driven {
            d.shown(&s.card, &frame.texture, self.views.as_ref().and_then(Views::rect), &self.layout.out);
        }
        s.card.queue.present(frame);
        window.set_cursor(desk::caught::looks(self.edge.map_or(full.platform_output.cursor_icon, ui::chrome::sizing)));
        if self.framed(asked, whole) {
            self.quit();
            events.exit();
            return Ok(());
        }
        let (Some(window), Some(s), Some(views)) = (&self.window, &mut self.screen, &mut self.views) else { return Ok(()) };
        self.caught.wanted = views.hears().is_some_and(View::catches);
        self.caught.keep(window, false);
        counted(&mut self.shown, views, (&mut self.o.open, &self.o.pool));
        // (`--shot`: some frames after the world is shown, its edges smoothed and its land in.)
        if let (Some(to), Some(p)) = (shot, picture) {
            let rgba = draw::pictures::read(&s.card.device, &s.card.queue, &p)?;
            let rgba = if s.config.format.remove_srgb_suffix() == wgpu::TextureFormat::Bgra8Unorm { bgra_to_rgba(rgba) } else { rgba };
            std::fs::write(&to, rgba).map_err(|e| format!("{}: {e}", to.display()))?;
            println!("{}: {} x {}", to.display(), size[0], size[1]);
            events.exit();
        }
        Ok(())
    }

    /// A window for each tab out, those put back shut; the one asked brought before the others.
    fn synced(&mut self, events: &ActiveEventLoop) -> Result<(), String> {
        if let (Some(w), Some(s)) = (&self.window, &self.screen) {
            self.outs.sync(events, &self.layout, w, (&s.card, s.config.format), self.o.told.drive.is_some())?;
        }
        self.layout.raise = None;
        // (`--shot`: the windows out drawn every frame too, each pictured beside the editor's.)
        if self.o.shot.is_some() {
            self.outs.redraw_all();
        }
        Ok(())
    }

    /// A window out's pass: its tab laid out in our frame, drawn on its surface by the painter.
    fn draw_out(&mut self, id: WindowId) -> Result<(), String> {
        let (Some(s), Some(w)) = (&mut self.screen, self.outs.find(id)) else { return Ok(()) };
        let raw = w.input(&s.card.device, scale(&w.window) * self.layout.settings.interface, self.start.elapsed().as_secs_f64());
        let (which, full) = (w.which, w.window.is_maximized());
        self.layout.stands.out = Stand::of(&w.window, scale(&w.window) * self.layout.settings.interface);
        let mut pass = Pass { views: self.views.as_mut(), coming: self.coming.as_ref(), o: &self.o, toast: &mut self.toast, ctx: &self.ctx };
        let mut asked = None;
        let mut out = self.ctx.run_ui(raw, |ui| asked = pass.laid(ui, &mut self.layout, Some(which), full));
        ui::look::fade(&self.ctx, &mut out.shapes);
        let prims = self.ctx.tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point);
        self.out.clear();
        ui::shapes::fill(&mut self.out, &prims, &out.textures_delta, out.pixels_per_point);
        out.textures_delta.clear();
        if let Some(to) = self.o.shot.as_ref().filter(|_| self.shown.0 + 30 > SHOT_AFTER) {
            let to = to.with_extension(format!("{}.rgba", which.name().replace(' ', "-")));
            pictured(s, &self.out, w.size(), &to)?;
        }
        if let Some(to) = self.driven.as_mut().and_then(|d| d.out(which)) {
            let p = alone(s, &self.out, w.size());
            desk::driven::of_card(&s.card, &p, &to)?;
        }
        let delay = out.viewport_output.get(&crate::layout::Out::viewport_of(which)).map_or(Duration::MAX, |v| v.repaint_delay);
        w.present((&s.card, &mut s.painter), &self.out, (out.platform_output.cursor_icon, delay));
        w.asked(asked, &mut self.layout);
        Ok(())
    }

    /// An event of a window out: drawn, or given to it; the world runs while one of the editor's windows has the focus.
    fn out_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: &WindowEvent) {
        if matches!(event, WindowEvent::RedrawRequested) {
            if let Err(e) = self.draw_out(id) {
                self.o.reports.failed(&e);
                self.failed = Some(e);
                events.exit();
            }
            return;
        }
        if let WindowEvent::ModifiersChanged(m) = event {
            let s = m.state();
            self.modifiers = ui::input::modifiers(s.alt_key(), s.control_key(), s.shift_key());
        }
        // (Driven, its owner's hands do nothing in it either.)
        if self.apart() && !desk::driven::windows_own(event) {
            return;
        }
        let interface = self.layout.settings.interface;
        let Some(w) = self.outs.find(id) else { return };
        if w.event(event, (scale(&w.window) * interface, self.modifiers), &mut self.layout) {
            w.window.request_redraw();
        }
        if matches!(event, WindowEvent::Focused(_)) {
            let on = self.focused();
            self.views.iter_mut().flat_map(Views::each).for_each(|v| v.focus(on));
        }
        // (One shut: the editor's window drops it and puts its tab back.)
        if let (WindowEvent::CloseRequested, Some(main)) = (event, &self.window) {
            main.request_redraw();
        }
    }

    /// What our frame was asked for done to the window (`whole`: it takes the whole screen); true: to shut.
    fn framed(&mut self, asked: Option<ui::chrome::Asked>, whole: bool) -> bool {
        use ui::chrome::Asked;
        let Some(window) = &self.window else { return false };
        match asked {
            // (Driven: Windows would move it by its owner's mouse.)
            Some(Asked::Drag) if self.apart() => {}
            Some(Asked::Drag) => {
                window.drag_window().ok();
                // (Windows keeps the button while the window moves: egui is told it was let go.)
                let pos = self.at.map_or(Pos2::ZERO, |[x, y]| pos2(x as f32, y as f32) / self.ppp());
                self.events.push(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: self.modifiers });
            }
            Some(Asked::Away) => window.set_minimized(true),
            Some(Asked::Full) => window.set_maximized(!whole),
            Some(Asked::Close) => return true,
            None => {}
        }
        false
    }

    fn quit(&mut self) {
        if self.o.shot.is_some() || self.apart() {
            return;
        }
        let (front, kept, dock) = (self.layout.front, self.layout.kept(), Some(self.layout.dock.kept().written()));
        self.place();
        let (out, settings, window) = (self.layout.out.clone(), self.layout.settings, self.placed);
        crate::state::write(&self.o.state, &crate::state::State { front, kept, dock, out, settings, window });
    }

    /// A window's event heard, or one made by an order.
    fn given(&mut self, events: &ActiveEventLoop, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.quit();
                return events.exit();
            }
            WindowEvent::RedrawRequested => {
                if let Err(e) = self.draw(events) {
                    self.o.reports.failed(&e);
                    self.failed = Some(e);
                    events.exit();
                }
                return;
            }
            _ => {}
        }
        let ppp = self.ppp();
        if let WindowEvent::Focused(on) = event {
            self.main_focused = on;
            let on = self.focused();
            self.views.iter_mut().flat_map(Views::each).for_each(|v| v.focus(on));
        }
        // (The view hears nothing while its loading screen is up: `Views::hears`; the editor's own, its tabs, its menus and its window, hear all of it.)
        let mut views = self.views.as_mut();
        match event {
            WindowEvent::Resized(size) => self.resized(size),
            WindowEvent::Moved(_) => self.placing = true,
            WindowEvent::Focused(_) => {}
            WindowEvent::CursorMoved { position, .. } => {
                self.at = Some([position.x, position.y]);
                self.edge = if self.o.told.drive.is_some() {
                    None
                } else {
                    sizing_edge((self.window.as_deref(), self.layout.settings.interface), self.screen.as_ref(), [position.x, position.y])
                };
                views.map(|vs| vs.pointed(self.at));
                self.events.push(Event::PointerMoved(pos2(position.x as f32 / ppp, position.y as f32 / ppp)));
            }
            WindowEvent::CursorLeft { .. } => {
                (self.at, self.edge) = (None, None);
                views.map(|vs| vs.pointed(None));
                self.events.push(Event::PointerGone);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = state == ElementState::Pressed;
                // (On our frame's edge: the window sized by it, as by Windows' own.)
                if let (Some(w), Some(e), true, MouseButton::Left) = (&self.window, self.edge, down, button) {
                    w.drag_resize_window(resize(e)).ok();
                    return;
                }
                if let Some(vs) = &mut views {
                    vs.clicked(self.at, matches!(button, MouseButton::Left | MouseButton::Right).then_some(button == MouseButton::Left), down);
                }
                let button = match button {
                    MouseButton::Right => PointerButton::Secondary,
                    MouseButton::Middle => PointerButton::Middle,
                    _ => PointerButton::Primary,
                };
                let pos = self.at.map_or(Pos2::ZERO, |[x, y]| pos2(x as f32 / ppp, y as f32 / ppp));
                self.events.push(Event::PointerButton { pos, button, pressed: down, modifiers: self.modifiers });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (unit, d) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (egui::MouseWheelUnit::Line, vec2(x, y)),
                    MouseScrollDelta::PixelDelta(p) => (egui::MouseWheelUnit::Point, vec2(p.x as f32, p.y as f32) / ppp),
                };
                if !views.is_some_and(|vs| vs.wheel(self.at, if unit == egui::MouseWheelUnit::Line { d.y } else { d.y / 40.0 })) {
                    self.events.push(Event::MouseWheel { unit, delta: d, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers: self.modifiers });
                }
            }
            WindowEvent::ModifiersChanged(m) => {
                let s = m.state();
                self.modifiers = ui::input::modifiers(s.alt_key(), s.control_key(), s.shift_key());
                self.events.push(Event::ModifiersChanged(self.modifiers));
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if let PhysicalKey::Code(code) = event.physical_key {
                    self.keyed(code, (event.state == ElementState::Pressed, event.repeat), event.text.as_deref());
                }
            }
            WindowEvent::DroppedFile(path) => {
                self.layout.dropped(&path);
            }
            _ => return,
        }
        if let Some(w) = &self.window {
            w.request_redraw();
        }
    }

    /// A key of the editor's window: the view's while it has the keys and no field types, else egui's.
    fn keyed(&mut self, code: KeyCode, held: (bool, bool), text: Option<&str>) {
        let wants_keys = self.ctx.egui_wants_keyboard_input();
        keyed(self.views.as_mut(), (&mut self.events, self.modifiers), wants_keys, (code, held, text));
    }
    /// The mouse moved, as the device counts, to the view that has it.
    fn moved(&mut self, x: f64, y: f64) {
        if let (Some(vs), true) = (&mut self.views, self.caught.on)
            && let Some(v) = vs.hears()
        {
            v.moved(x, y);
        }
    }
}

/// The window cleared to the ground's colour: the painter lays over what is there.
pub(crate) fn cleared(encoder: &mut wgpu::CommandEncoder, into: &wgpu::TextureView) {
    let g = ui::look::GROUND;
    let clear = wgpu::Color { r: f64::from(g.r()) / 255.0, g: f64::from(g.g()) / 255.0, b: f64::from(g.b()) / 255.0, a: 1.0 };
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("ground"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: into,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: wgpu::LoadOp::Clear(clear), store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    }));
}

/// The window's picture drawn again into one that can be read back (`--shot`).
fn offscreen(s: &mut Screen, encoder: &mut wgpu::CommandEncoder, size: [u32; 2], out: &Shapes) -> wgpu::Texture {
    let t = s.card.device.create_texture(&wgpu::TextureDescriptor {
        label: Some("the window's picture"),
        size: wgpu::Extent3d { width: size[0], height: size[1], depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: s.config.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let into = t.create_view(&Default::default());
    cleared(encoder, &into);
    s.painter.draw(&s.card.device, &s.card.queue, encoder, &into, size, out);
    t
}

/// `shapes` drawn into a picture `size` px, sent to the card.
fn alone(s: &mut Screen, shapes: &Shapes, size: [u32; 2]) -> wgpu::Texture {
    let mut encoder = s.card.device.create_command_encoder(&Default::default());
    let p = offscreen(s, &mut encoder, size, shapes);
    s.card.queue.submit([encoder.finish()]);
    p
}
/// `shapes` drawn into a picture `size` px and written to `to` (`--shot`, a window out's).
fn pictured(s: &mut Screen, shapes: &Shapes, size: [u32; 2], to: &std::path::Path) -> Result<(), String> {
    let p = alone(s, shapes, size);
    let rgba = draw::pictures::read(&s.card.device, &s.card.queue, &p)?;
    let rgba = if s.config.format.remove_srgb_suffix() == wgpu::TextureFormat::Bgra8Unorm { bgra_to_rgba(rgba) } else { rgba };
    std::fs::write(to, rgba).map_err(|e| format!("{}: {e}", to.display()))?;
    println!("{}: {} x {}", to.display(), size[0], size[1]);
    Ok(())
}

/// What a pass of one of the editor's windows is laid out with: the views, or the first world while it is made.
struct Pass<'a> {
    views: Option<&'a mut Views>,
    coming: Option<&'a Maker>,
    o: &'a Opened,
    toast: &'a mut Option<ui::Toast>,
    ctx: &'a egui::Context,
}
impl Pass<'_> {
    /// The editor's window laid out, or a tab's window out (`out`), in our frame (`full`: it takes the whole screen); what the frame was asked for.
    fn laid(&mut self, ui: &mut egui::Ui, layout: &mut Layout, out: Option<crate::tabs::Which>, full: bool) -> Option<ui::chrome::Asked> {
        let (o, ctx, front) = (self.o, self.ctx, layout.front);
        let mut laid = |over: Over<'_, '_>| match out {
            Some(which) => layout.ui_out(ui, over, which, full),
            None => layout.ui(ui, over, full),
        };
        match (&mut self.views, self.coming) {
            (Some(views), _) => laid(Over::World(&mut Host { views, pool: &o.pool, toast: self.toast, keyed: true, ctx, root: &o.root, front })),
            (None, Some(m)) => laid(Over::Coming(&mut Bare { loading: m.loading(), keyed: true, ctx, front })),
            (None, None) => None,
        }
    }
}

/// The first world's scene's size before its view is laid out: about what the view gets of the window.
fn first_size(s: &Screen) -> [u32; 2] {
    [s.config.width * 3 / 4 / 8 * 8, s.config.height * 9 / 10 / 8 * 8]
}

/// The frames drawn since the view shown was, for `--shot`: counted while it is drawn, or while no view is laid out (its tab behind
/// another's). `--open`: once the first world has been shown a while, the one asked opened in place; the shot waits for it.
fn counted(shown: &mut (u32, Shown), views: &mut Views, (open, pool): (&mut Option<world::worlds::Which>, &base::jobs::Pool)) {
    if shown.1 != views.shown {
        *shown = (0, views.shown);
    }
    if views.seen().lent.is_some() || views.each().all(|v| v.rect.is_none()) {
        shown.0 += 1;
    }
    if shown.0 == SHOT_AFTER / 2
        && let Some(which) = open.take()
    {
        views.world.flown.open(which, None, pool);
    }
    // (Nor while the view shown waits for a world: its loading screen would be pictured.)
    if views.world.flown.opening().is_some() || views.loading().is_some() {
        shown.0 = shown.0.min(SHOT_AFTER / 2);
    }
}

/// The edge of our frame the pointer at `at` (pixels) would size the window by: none while it takes the whole screen.
fn sizing_edge((window, interface): (Option<&Window>, f32), s: Option<&Screen>, [x, y]: [f64; 2]) -> Option<ui::chrome::Edge> {
    let (w, s) = (window?, s?);
    if w.is_maximized() {
        return None;
    }
    let ppp = scale(w) * interface;
    ui::chrome::edge((x, y), (f64::from(s.config.width), f64::from(s.config.height)), f64::from(ui::chrome::CUT * ppp))
}

/// How many pixels a point of the editor is in `window`: Windows' own scale for the screen it is on (one at 100 %), never the window's size,
/// so that the texts, bars, menus and side tabs keep their size and a larger window gives the view the room (the owner, 2026-12-22: "should
/// be larger on a 1080p screen than a 2k one ... keep the texts and bars/menus/sidebar the same size"; the game's own, `ui::look::
/// pixels_per_point`, follows its window's size).
pub(crate) fn scale(window: &Window) -> f32 {
    (window.scale_factor() as f32).max(0.5)
}

/// Our frame's edge, as the window library names it.
pub(crate) fn resize(e: ui::chrome::Edge) -> winit::window::ResizeDirection {
    use ui::chrome::Edge as E;
    use winit::window::ResizeDirection as R;
    match e {
        E::North => R::North,
        E::South => R::South,
        E::East => R::East,
        E::West => R::West,
        E::NorthEast => R::NorthEast,
        E::NorthWest => R::NorthWest,
        E::SouthEast => R::SouthEast,
        E::SouthWest => R::SouthWest,
    }
}

fn bgra_to_rgba(mut v: Vec<u8>) -> Vec<u8> {
    for p in v.chunks_exact_mut(4) {
        p.swap(0, 2);
    }
    v
}

impl ApplicationHandler<egui::ViewportId> for Program {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let title = self.o.told.titled("Ascended Editor", "");
        let screens: Vec<_> = events.available_monitors().map(|m| ([m.position().x, m.position().y], [m.size().width, m.size().height])).collect();
        let window = events.create_window(self.aside(self.attributes(title, &screens))).map_err(|e| e.to_string()).map(Arc::new);
        let made = window.and_then(|w| {
            let s = Screen::new(&self.o.told, &w)?;
            self.driven = driven::Driving::new(&self.o.told)?;
            self.o.reports.card(&s.card);
            let coming = self.o.with(&s).first(first_size(&s))?;
            Ok((w, s, coming))
        });
        match made {
            Ok((w, s, coming)) => {
                // (Maximised once it stands where it stood: so made, Windows would leave it small, winit taking it for maximised.)
                w.set_maximized(self.o.size.is_none() && self.placed.is_some_and(|p| p.whole));
                (self.window, self.screen, self.coming) = (Some(w), Some(s), Some(coming));
            }
            Err(e) => {
                self.failed = Some(e);
                events.exit();
            }
        }
    }

    /// A repaint asked of egui: the editor's window, and the windows out it reaches (`outs::redraws`).
    fn user_event(&mut self, _: &ActiveEventLoop, asked: egui::ViewportId) {
        if let (Some(w), true) = (&self.window, asked == egui::ViewportId::ROOT) {
            w.request_redraw();
        }
        for v in crate::outs::redraws(asked, &self.layout.out) {
            if let Some(w) = self.outs.windows.iter().find(|w| crate::layout::Out::viewport_of(w.which) == v) {
                w.window.request_redraw();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.window.as_ref().is_some_and(|w| w.id() != id) {
            return self.out_event(events, id, &event);
        }
        if !self.driven(events, &event) {
            self.given(events, event);
        }
    }

    fn device_event(&mut self, _: &ActiveEventLoop, _: winit::event::DeviceId, event: DeviceEvent) {
        if let (DeviceEvent::MouseMotion { delta: (x, y) }, false) = (event, self.apart()) {
            self.moved(x, y);
        }
    }

    fn exiting(&mut self, _: &ActiveEventLoop) {
        self.quit();
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        self.outs.due();
        let Some(w) = &self.window else { return };
        // (A loading screen moves whether the window is looked at or not.)
        if !self.focused() && !self.waits() {
            events.set_control_flow(self.outs.next().map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
            return;
        }
        // (The player's frame limit, as the game keeps it.)
        if let Some(each) = self.each() {
            let (now, next) = (Instant::now(), self.paced + each);
            if now < next {
                events.set_control_flow(ControlFlow::WaitUntil(next));
                return;
            }
            self.paced = if now - next < each { next } else { now };
        }
        events.set_control_flow(ControlFlow::Poll);
        w.request_redraw();
    }
}
