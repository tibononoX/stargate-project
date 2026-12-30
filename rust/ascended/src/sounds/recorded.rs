//! The game's recordings, for a hearing of the editor's own: those the game's own sound has read, else read here, beside the window.
use std::path::Path;
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use desk::aloud::recordings;
use sound::clips::Clips;

use crate::view::View;

#[derive(Default)]
pub struct Recorded {
    /// Read on another thread where the game's own sound has not (it is silent).
    reading: Option<Asked<Clips>>,
    pub clips: Option<Arc<Clips>>,
}
impl Recorded {
    /// Those read already.
    pub fn of(clips: Arc<Clips>) -> Recorded {
        Recorded { reading: None, clips: Some(clips) }
    }
    /// None: they are being read.
    pub fn reads(&mut self, world: &View, (pool, root): (&Pool, &Path)) -> Option<Arc<Clips>> {
        if self.clips.is_none() {
            self.clips = world.sounding().map(|h| h.recorded().clone()).or_else(|| {
                let root = root.to_path_buf();
                let reading = self.reading.get_or_insert_with(|| pool.ask(Need::Ahead, move |_| recordings(&root)));
                match reading.take() {
                    State::Waiting => None,
                    State::Done(clips) => Some(Arc::new(clips)),
                    State::Failed => Some(Arc::default()),
                }
            });
        }
        self.clips.clone()
    }
}
