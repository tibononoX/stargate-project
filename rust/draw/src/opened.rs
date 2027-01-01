//! What of a world its scene is opened with, its own to keep: a scene is opened on any thread, its world going on meanwhile.
use std::sync::Arc;

use base::num::V4;
use world::moment::Over;
use world::worlds::Placed;

/// What of a world its scene is opened with (`Scene::over`): its own to keep, so that one is opened on another thread while the world goes on.
pub struct Of {
    pub(crate) through: Vec<V4<f32>>,
    pub(crate) rim: Vec<V4<f32>>,
    pub(crate) top: f64,
    pub(crate) seed: u32,
    pub(crate) stuff: (i32, f32),
    pub(crate) place: Arc<Placed>,
    /// How many of its pieces, and of their pages, there is to be room for.
    pub(crate) room: usize,
    pub(crate) pages: usize,
}
impl From<&Over> for Of {
    fn from(o: &Over) -> Of {
        Of { through: o.light.through.clone(), rim: o.light.rim.0.clone(), top: o.light.sky.air.top, seed: o.light.sky.seed, stuff: o.stuff, place: o.place().clone(), pages: o.land.pages_room(), room: o.land.room() }
    }
}
