//! A program of no frame's list, made and kept by the same door as those that are: what the Ascended Editor draws of its own by the game's rules (its
//! Texture Viewer). Never one of a player's.
use std::sync::Arc;

use base::jobs::{Need, Pool, State};

use crate::bound::{Bind, made};
use crate::making::Making;
use crate::programs::{Made, Order, Texts, Trust};

pub use crate::groups::layout;

/// A picture painted over a window, four bytes a point (`paint::FORMAT`): its name; its two texts; what it binds, by its fourth group's own.
pub struct Painter<'a> {
    pub name: &'static str,
    pub corners: &'a str,
    pub pixels: &'a str,
    pub own: Arc<[Bind]>,
}

pub struct Alone(Making);

impl Alone {
    /// Asked for of a thread of the pool. `shared`: the layouts of the three groups that all share (`Programs::shared`); `own`: its own one's.
    pub fn asked(device: &wgpu::Device, pool: &Pool, trust: &Trust, layouts: (&[wgpu::BindGroupLayout; 3], &wgpu::BindGroupLayout), p: Painter<'_>) -> Alone {
        Alone(Making::of(order(device, trust, layouts, p), pool, Need::UnderTheFeet, Arc::default()))
    }
    pub fn take(&mut self) -> State<Result<wgpu::RenderPipeline, String>> {
        match self.0.take() {
            State::Waiting => State::Waiting,
            State::Failed => State::Failed,
            State::Done(Err(e)) => State::Done(Err(e)),
            State::Done(Ok((Made::Draws(p), _))) => State::Done(Ok(p)),
            State::Done(Ok(_)) => State::Done(Err("it draws nothing".into())),
        }
    }
}

/// What makes one.
pub(crate) fn order(device: &wgpu::Device, trust: &Trust, (shared, own): (&[wgpu::BindGroupLayout; 3], &wgpu::BindGroupLayout), p: Painter<'_>) -> Order {
    let layouts = [Some(&shared[0]), Some(&shared[1]), Some(&shared[2]), Some(own)];
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some(p.name), bind_group_layouts: &layouts, immediate_size: 0 });
    let texts = Texts { corners: Some(p.corners.into()), pixels: Some(p.pixels.into()), run: None };
    Order::painter(device, p.name, texts, layout, p.own, trust)
}

/// What the three shared groups bind; what a program of the frame's list binds of its own by that name.
pub const SHARED: [&[Bind]; 3] = [made::SHARED[0], made::SHARED[1], made::SHARED[2]];
pub fn bind(name: &str) -> Option<Bind> {
    made::PROGRAMS.iter().flat_map(|p| p.own).find(|b| b.name == name).copied()
}
