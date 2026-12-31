//! The ball of the world one is on, in the star map, with its clouds (`clouded_balls.rs`).
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use base::jobs::Pool;
use world::worlds::Placed;

use crate::clouded_balls::Cloudy;

/// The ball of the world one is on: the map draws it with that world's own ground (`Scene::globe`), which has no clouds, so with this once they are laid.
pub(crate) struct Home {
    place: Arc<Placed>,
    cube: wgpu::Texture,
    view: wgpu::TextureView,
    back: Option<(wgpu::Buffer, Arc<AtomicBool>)>,
    faces: Option<Vec<u8>>,
    cloudy: Cloudy,
    laid: bool,
}
impl crate::afar::Afar {
    /// A frame with the map open: the ball of the world one is on, its ground copied as it was baked, then its clouds as its weather goes on.
    pub(crate) fn home_beat(&mut self, (device, queue): (&wgpu::Device, &draw::writes::Queue), pool: &Pool, scene: &draw::scene::Scene, (place, time): (&Arc<Placed>, f64)) {
        if self.home.as_ref().is_some_and(|h| !Arc::ptr_eq(&h.place, place)) {
            self.home = None;
        }
        let Some(shapes) = self.clouds.clone() else { return };
        if self.home.is_none()
            && let Some(cloudy) = self.cloudy_of(place)
            && let Some(cube) = scene.globe_kept(device, queue, crate::afar::FINE)
        {
            let view = cube.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() });
            let back = Some(crate::afar::read_back(device, queue, &cube));
            self.home = Some(Home { place: place.clone(), cube, view, back, faces: None, cloudy, laid: false });
        }
        let Some(h) = &mut self.home else { return };
        if let Some((buffer, _)) = h.back.take_if(|b| b.1.load(Relaxed)) {
            h.faces = buffer.slice(..).get_mapped_range().ok().map(|data| data.to_vec());
        }
        if let Some(picture) = h.cloudy.beat(pool, &mut h.faces, &shapes, time) {
            queue.lay_sizes(&h.cube, &picture.0);
            h.laid = true;
        }
    }
    /// That ball once its clouds are laid, till then the ground's `own`.
    pub(crate) fn home_or<'a>(&'a self, flown: Option<&crate::flown::Flown>, own: &'a wgpu::TextureView) -> &'a wgpu::TextureView {
        let laid = self.home.as_ref().filter(|h| h.laid && flown.is_some_and(|f| Arc::ptr_eq(&h.place, f.over.place())));
        laid.map_or(own, |h| &h.view)
    }
}
