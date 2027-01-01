//! What the window draws into (docs/systems/window-and-devices.md): the screen's own pictures; or, for a copy driven where no screen is to be had
//! (`--unseen`: a laptop reached over the network, 2026-12-30), one picture kept on the card, which its orders read as they would the screen's.
use std::sync::Arc;

use draw::times::Times;
use winit::window::Window;

use crate::card::Card;
use crate::told::Told;

/// The size of the window, px, where nothing says another.
const SIZE: [u32; 2] = [1600, 900];

/// Where its frames go.
enum Into {
    Window(wgpu::Surface<'static>),
    Kept(wgpu::Texture),
    /// None once let go: a window takes another card's pictures only when the last one's are gone.
    Gone,
}
/// A picture to be drawn, then shown.
pub(crate) enum Frame {
    Window(wgpu::SurfaceTexture),
    Kept(wgpu::Texture),
}
impl Frame {
    pub fn texture(&self) -> &wgpu::Texture {
        match self {
            Frame::Window(t) => &t.texture,
            Frame::Kept(t) => t,
        }
    }
    pub fn shown(self, queue: &draw::writes::Queue) {
        if let Frame::Window(t) = self {
            queue.present(t);
        }
    }
}

/// What is the card's own, made anew when it is lost.
pub(crate) struct Screen {
    pub card: Card,
    into: Into,
    pub config: wgpu::SurfaceConfiguration,
    pub times: Option<Times>,
}

impl Screen {
    /// On the card had (a page's), else on one asked for.
    pub fn new(told: &Told, window: &Arc<Window>, had: Option<(Card, wgpu::Surface<'static>)>) -> Result<Screen, String> {
        if told.unseen {
            return Screen::unseen(Card::new(told.by)?, told.size.unwrap_or(SIZE));
        }
        let (card, surface) = match had {
            Some(had) => had,
            None => Card::for_window(told.by, window.clone())?,
        };
        let can = surface.get_capabilities(&card.adapter);
        // (The colours are as they are to be shown: a surface that leaves them so, if it has one.)
        let format = can.formats.iter().copied().find(|f| f.remove_srgb_suffix() == *f).or(can.formats.first().copied()).ok_or("the window takes no picture")?;
        let inner = window.inner_size();
        let mut config = surface.get_default_config(&card.adapter, inner.width.max(1), inner.height.max(1)).ok_or("the window is not the card's")?;
        config.format = format;
        // (Driven: its picture read back when an order asks for it.)
        if told.drive.is_some() {
            config.usage |= can.usages & wgpu::TextureUsages::COPY_SRC;
        }
        config.present_mode = if told.free { wgpu::PresentMode::AutoNoVsync } else { wgpu::PresentMode::AutoVsync };
        let times = Times::new(&card.device, &card.queue);
        let s = Screen { card, into: Into::Window(surface), config, times };
        s.asked();
        Ok(s)
    }
    /// With no screen: a picture as large, its colours laid as a window's are.
    fn unseen(card: Card, [width, height]: [u32; 2]) -> Result<Screen, String> {
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            format: wgpu::TextureFormat::Bgra8Unorm,
            color_space: Default::default(),
            width,
            height,
            present_mode: wgpu::PresentMode::AutoNoVsync,
            desired_maximum_frame_latency: 2,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: Vec::new(),
        };
        let times = Times::new(&card.device, &card.queue);
        let mut s = Screen { card, into: Into::Gone, config, times };
        s.into = Into::Kept(s.kept());
        Ok(s)
    }
    fn kept(&self) -> wgpu::Texture {
        let c = &self.config;
        self.card.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("the picture of a copy with no screen"),
            size: wgpu::Extent3d { width: c.width, height: c.height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: c.format,
            usage: c.usage,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }
    /// Its configuration changed: asked of the window anew.
    pub fn set(&mut self) {
        match &self.into {
            Into::Window(_) => self.asked(),
            Into::Kept(_) => self.into = Into::Kept(self.kept()),
            Into::Gone => {}
        }
    }
    fn asked(&self) {
        if let Into::Window(s) = &self.into {
            s.configure(&self.card.device, &self.config);
        }
    }
    /// As large as its window now; one with no screen stays as it was asked for, whatever size that computer gives a window nobody sees.
    pub fn sized(&mut self, width: u32, height: u32) {
        if !matches!(self.into, Into::Kept(_)) {
            (self.config.width, self.config.height) = (width, height);
            self.set();
        }
    }
    pub fn let_go(&mut self) {
        self.into = Into::Gone;
    }
    pub fn surface(&self) -> Option<&wgpu::Surface<'static>> {
        if let Into::Window(s) = &self.into { Some(s) } else { None }
    }
    /// The next picture to be drawn; none now: the window is hidden, or its card is gone.
    pub fn frame(&self) -> Option<Frame> {
        use wgpu::CurrentSurfaceTexture as T;
        let surface = match &self.into {
            Into::Window(s) => s,
            Into::Kept(t) => return Some(Frame::Kept(t.clone())),
            Into::Gone => return None,
        };
        match surface.get_current_texture() {
            T::Success(t) | T::Suboptimal(t) => return Some(Frame::Window(t)),
            T::Timeout | T::Occluded => {}
            T::Outdated | T::Lost => self.asked(),
            // (A lost card refuses first, and says why later, if at all.)
            T::Validation => self.card.lose(),
        }
        None
    }
}

/// The card's clock, for a scene of its own (`switching::Others`).
pub(crate) type Clock = Times;
