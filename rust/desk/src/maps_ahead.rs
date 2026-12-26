//! What draws the maps, made ahead on a job's thread as the game opens: no frame waits for it as one is first opened (95 and 200 ms of it, 2026-12-25).
use base::jobs::{Asked, Need, Pool, State};
use draw::map::Mapper;

use crate::card::Card;

/// It, being made; none once it is taken, or a map opened first made its own.
#[derive(Default)]
pub struct MapsAhead(Option<Asked<Mapper>>);
impl MapsAhead {
    pub fn ask(&mut self, card: &Card, pool: &Pool, format: wgpu::TextureFormat) {
        let (device, queue) = (card.device.clone(), card.queue.clone());
        self.0 = Some(crate::laying::beside(pool, Need::Idle, move || Mapper::ready(&device, &queue, format)));
    }
    /// Once it is there, once.
    pub fn take(&mut self) -> Option<Mapper> {
        let State::Done(made) = self.0.as_mut()?.take() else { return None };
        self.0 = None;
        Some(made)
    }
}
