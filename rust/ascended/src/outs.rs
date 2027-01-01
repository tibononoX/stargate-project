//! The windows out (A3, step 4; docs/ascended-editor-plan/02-the-program.md §7): a tab taken out of the dock into a window of its own, in our
//! frame, kept above the editor's window and shut with it; put back in the dock as it shuts. One egui context for all (so a tab moved keeps
//! its state and its pictures): each window is one of egui's viewports, declared in the editor's pass, its own pass run here, one after
//! another on one thread. One painter, one scale (the editor's window's), a surface each, made of the card's instance. Every window is drawn
//! at any repaint asked: a thread's ask, with no pass running, is the editor's window's (egui's `request_repaint`).
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, ViewportId, pos2, vec2};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::PhysicalKey;
use winit::window::{Window, WindowId};

use crate::layout::{Layout, Out};
use crate::tabs::Which;
use desk::card::Card;

/// A window out: its tab, its window and its surface, egui's input for its next pass, the pointer and the edge of our frame under it, its
/// focus, when it asked to be drawn again.
pub struct Win {
    pub which: Which,
    pub window: Arc<Window>,
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    events: Vec<Event>,
    at: Option<[f64; 2]>,
    edge: Option<ui::chrome::Edge>,
    shaped: desk::shaped::Shaped,
    pub focused: bool,
    next: Option<Instant>,
    /// Given orders, not used by hand: never moved nor sized by them, its fields typed in all the same; its owner's hand on its frame.
    driven: bool,
    hand: crate::by_hand::ByHand,
}

#[derive(Default)]
pub struct Outs {
    pub windows: Vec<Win>,
}

impl Outs {
    /// A window made for each tab out that has none, those put back let go of (shut with them). `owner`: the editor's window, kept under them.
    /// `driven`: behind the others, as the editor's.
    pub fn sync(&mut self, events: &ActiveEventLoop, layout: &Layout, owner: &Window, (card, format): (&Card, wgpu::TextureFormat), driven: bool) -> Result<(), String> {
        self.windows.retain(|w| layout.out.iter().any(|o| o.which == w.which));
        for o in &layout.out {
            if self.windows.iter().all(|w| w.which != o.which) {
                let a = attributes(o, owner, layout.whose.as_ref());
                let window = Arc::new(events.create_window(if driven { desk::driven::behind(a) } else { a }).map_err(|e| e.to_string())?);
                let (surface, config) = surface(card, &window, format)?;
                self.windows.push(Win {
                    which: o.which,
                    window,
                    surface,
                    config,
                    events: Vec::new(),
                    at: None,
                    edge: None,
                    shaped: Default::default(),
                    focused: false,
                    next: None,
                    driven,
                    hand: Default::default(),
                });
            }
        }
        // (The Sound Map goes with the world, frame by frame.)
        self.windows.iter().filter(|w| w.which == Which::SoundMap).for_each(|w| w.window.request_redraw());
        if let Some(w) = layout.raise.and_then(|r| self.windows.iter().find(|w| w.which == r)) {
            w.window.focus_window();
        }
        Ok(())
    }
    /// The card was lost: every window's surface made again on the new one.
    pub fn again(&mut self, card: &Card, format: wgpu::TextureFormat) -> Result<(), String> {
        for w in &mut self.windows {
            (w.surface, w.config) = surface(card, &w.window, format)?;
        }
        Ok(())
    }
    pub fn find(&mut self, id: WindowId) -> Option<&mut Win> {
        self.windows.iter_mut().find(|w| w.window.id() == id)
    }
    /// Every window out drawn again (any repaint asked: `redraws`).
    pub fn redraw_all(&self) {
        self.windows.iter().for_each(|w| w.window.request_redraw());
    }
    /// Those whose time to be drawn again has come.
    pub fn due(&mut self) {
        let now = Instant::now();
        for w in &mut self.windows {
            if w.next.is_some_and(|t| t <= now) {
                w.next = None;
                w.window.request_redraw();
            }
        }
    }
    pub fn focused(&self) -> bool {
        self.windows.iter().any(|w| w.focused)
    }
    /// The soonest one asked to be drawn again.
    pub fn next(&self) -> Option<Instant> {
        self.windows.iter().filter_map(|w| w.next).min()
    }
}

/// Which windows a repaint asked of egui draws again: any ask, the editor's window's included, draws every window out (a thread's ask, with
/// no pass running, is the editor's window's: a tool's thread wakes its window out so).
pub fn redraws(asked: ViewportId, outs: &[Out]) -> Vec<ViewportId> {
    let all = outs.iter().map(Out::viewport);
    if asked == ViewportId::ROOT { all.collect() } else { all.filter(|v| *v == asked).collect() }
}

/// How long after its pass a window out is drawn again, egui asking for it so soon; none: at nothing asked. Never at once: Windows gives a window that asks
/// from within its own drawing the next turn too, before any other's, and the editor's own window would never be drawn again.
pub fn again(delay: Duration) -> Option<Duration> {
    (delay < Duration::from_secs(60)).then_some(delay.max(Duration::from_millis(8)))
}

fn attributes(o: &Out, owner: &Window, whose: Option<&[String; 2]>) -> winit::window::WindowAttributes {
    let mut a = Window::default_attributes()
        .with_title(crate::whose::titled(o.which.name(), whose))
        .with_inner_size(winit::dpi::PhysicalSize::new(o.size[0], o.size[1]))
        .with_decorations(false);
    if let Some([x, y]) = o.at {
        a = a.with_position(winit::dpi::PhysicalPosition::new(x, y));
    }
    // (Kept above the editor's window, shut with it, as Windows keeps an owned window.)
    #[cfg(windows)]
    {
        use winit::platform::windows::WindowAttributesExtWindows;
        use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(h) = owner.window_handle()
            && let RawWindowHandle::Win32(w) = h.as_raw()
        {
            a = a.with_owner_window(w.hwnd.get());
        }
    }
    a
}

fn surface(card: &Card, window: &Arc<Window>, format: wgpu::TextureFormat) -> Result<(wgpu::Surface<'static>, wgpu::SurfaceConfiguration), String> {
    let surface = card.instance.create_surface(window.clone()).map_err(|e| e.to_string())?;
    let can = surface.get_capabilities(&card.adapter);
    if !can.formats.contains(&format) {
        return Err(format!("a window out takes no {format:?} picture"));
    }
    let inner = window.inner_size();
    let mut config = surface.get_default_config(&card.adapter, inner.width.max(1), inner.height.max(1)).ok_or("the window out is not the card's")?;
    // (Never waiting on the screen's refresh: the editor's own window does, and a loop that waited on each window's would draw the world at a
    // fraction of its rate.)
    (config.format, config.present_mode) = (format, wgpu::PresentMode::AutoNoVsync);
    surface.configure(&card.device, &config);
    Ok((surface, config))
}

impl Win {
    /// One of its window's events: egui's input for its next pass, its place and size kept, its frame's edges sizing it; whether to draw
    /// it again. Shut, its tab goes back in the dock.
    pub fn event(&mut self, event: &WindowEvent, (ppp, modifiers): (f32, Modifiers), layout: &mut Layout) -> bool {
        let at = |p: [f64; 2]| pos2(p[0] as f32 / ppp, p[1] as f32 / ppp);
        let out = layout.out.iter_mut().find(|o| o.which == self.which);
        match event {
            WindowEvent::CloseRequested => {
                layout.put_back(self.which);
                return false;
            }
            WindowEvent::Moved(p) => {
                if let (Some(o), false) = (out, self.window.is_maximized()) {
                    o.at = Some([p.x, p.y]);
                }
                return false;
            }
            WindowEvent::Resized(s) => {
                if let (Some(o), false) = (out, self.window.is_maximized()) {
                    o.size = [s.width.max(1), s.height.max(1)];
                }
            }
            WindowEvent::Focused(on) => self.focused = *on,
            WindowEvent::CursorMoved { position, .. } => {
                let p = [position.x, position.y];
                let size = self.window.inner_size();
                self.edge = if self.driven || self.window.is_maximized() {
                    None
                } else {
                    ui::chrome::edge((p[0], p[1]), (f64::from(size.width), f64::from(size.height)), f64::from(ui::chrome::CUT * ppp))
                };
                self.at = Some(p);
                self.events.push(Event::PointerMoved(at(p)));
            }
            WindowEvent::CursorLeft { .. } => {
                (self.at, self.edge) = (None, None);
                self.events.push(Event::PointerGone);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let down = *state == ElementState::Pressed;
                if let (Some(e), true, MouseButton::Left) = (self.edge, down, button) {
                    self.window.drag_resize_window(crate::host::resize(e)).ok();
                    return false;
                }
                let button = match button {
                    MouseButton::Right => PointerButton::Secondary,
                    MouseButton::Middle => PointerButton::Middle,
                    _ => PointerButton::Primary,
                };
                let pos = self.at.map_or(Pos2::ZERO, at);
                self.events.push(Event::PointerButton { pos, button, pressed: down, modifiers });
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let (unit, d) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (egui::MouseWheelUnit::Line, vec2(*x, *y)),
                    MouseScrollDelta::PixelDelta(p) => (egui::MouseWheelUnit::Point, vec2(p.x as f32, p.y as f32) / ppp),
                };
                self.events.push(Event::MouseWheel { unit, delta: d, phase: egui::TouchPhase::Move, source: egui::MouseWheelSource::Wheel, modifiers });
            }
            WindowEvent::ModifiersChanged(_) => self.events.push(Event::ModifiersChanged(modifiers)),
            WindowEvent::KeyboardInput { event, .. } => {
                let down = event.state == ElementState::Pressed;
                if let PhysicalKey::Code(code) = event.physical_key
                    && let Some(key) = ui::input::key_of(&format!("{code:?}"))
                {
                    self.events.push(Event::Key { key, physical_key: Some(key), pressed: down, repeat: event.repeat, modifiers });
                }
                if let Some(text) = event.text.as_ref().filter(|t| down && !modifiers.ctrl && t.chars().all(|c| !c.is_control())) {
                    self.events.push(Event::Text(text.to_string()));
                }
            }
            _ => return false,
        }
        true
    }

    /// To be drawn again as the program next waits (`Outs::due`).
    pub fn asks(&mut self) {
        self.next = Some(Instant::now());
    }
    /// What an order says of it by no event of Windows' (a key, words, what is asked of a control), with its next pass.
    pub fn hears(&mut self, e: Event) {
        self.events.push(e);
        self.window.request_redraw();
    }

    /// egui's input for its next pass: its viewport, the editor's window as its parent, `ppp` the editor's scale; its surface sized to its
    /// window first.
    pub fn input(&mut self, device: &wgpu::Device, ppp: f32, time: f64) -> RawInput {
        let inner = self.window.inner_size();
        if [inner.width.max(1), inner.height.max(1)] != [self.config.width, self.config.height] {
            (self.config.width, self.config.height) = (inner.width.max(1), inner.height.max(1));
            self.surface.configure(device, &self.config);
        }
        self.shaped.cut(&self.window, ui::chrome::OFF * ppp);
        let size = vec2(self.config.width as f32, self.config.height as f32) / ppp;
        let id = Out::viewport_of(self.which);
        let mut raw = RawInput { screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)), viewport_id: id, ..Default::default() };
        let info = raw.viewports.entry(id).or_default();
        let focused = self.focused || self.driven;
        (info.native_pixels_per_point, info.parent, info.focused) = (Some(ppp), Some(ViewportId::ROOT), Some(focused));
        (raw.time, raw.focused, raw.events) = (Some(time), focused, std::mem::take(&mut self.events));
        raw
    }

    /// Its surface's size, pixels.
    pub fn size(&self) -> [u32; 2] {
        [self.config.width, self.config.height]
    }
    /// Its pass's shapes drawn on its surface by the painter, the pointer its frame's or egui's; drawn again when egui asks (`delay`).
    pub fn present(&mut self, (card, painter): (&Card, &mut draw::screens::Screens), shapes: &packet::screens::Shapes, (cursor, delay): (egui::CursorIcon, Duration)) {
        use wgpu::CurrentSurfaceTexture as T;
        let frame = match self.surface.get_current_texture() {
            T::Success(t) | T::Suboptimal(t) => t,
            T::Outdated | T::Lost => {
                self.surface.configure(&card.device, &self.config);
                return self.asks();
            }
            _ => return,
        };
        let into = frame.texture.create_view(&Default::default());
        let mut encoder = card.device.create_command_encoder(&Default::default());
        crate::host::cleared(&mut encoder, &into);
        painter.draw(&card.device, &card.queue, &mut encoder, &into, [self.config.width, self.config.height], shapes);
        card.queue.submit([encoder.finish()]);
        card.queue.present(frame);
        self.window.set_cursor(desk::caught::looks(self.edge.or(self.hand.edge()).map_or(cursor, ui::chrome::sizing)));
        self.next = again(delay).map(|d| Instant::now() + d);
    }

    /// Given orders, its owner's hand on it: its frame alone hears that.
    pub fn by_hand(&mut self, e: &WindowEvent, interface: f32, layout: &mut Layout) {
        let asked = self.hand.hears(e, &self.window, crate::host::scale(&self.window) * interface);
        self.asked(asked, layout);
    }

    /// What its frame was asked for done to its window: shut, its tab back in the dock.
    pub fn asked(&mut self, asked: Option<ui::chrome::Asked>, layout: &mut Layout) {
        use ui::chrome::Asked;
        match asked {
            Some(Asked::Drag) if self.driven => {}
            Some(Asked::Drag) => {
                self.window.drag_window().ok();
                // (Windows keeps the button while the window moves: egui is told it was let go.)
                self.events.push(Event::PointerButton { pos: Pos2::ZERO, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
            }
            Some(Asked::Away) => self.window.set_minimized(true),
            Some(Asked::Full) => self.window.set_maximized(!self.window.is_maximized()),
            Some(Asked::Close) => layout.put_back(self.which),
            None => {}
        }
    }
}
