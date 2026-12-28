//! The editor's worlds made beside its window (the owner, 2026-12-23, of the game's new loading: "Will that new loading be used by AE as well?"):
//! the first one, before there is any view, and each viewer's own copy as its tab asks for it, on threads of their own (`desk::window::Maker`,
//! the game's). Its window answers and its tabs work meanwhile, the loading screen over the view that waits.
use std::path::Path;
use std::sync::Arc;

use base::jobs::Pool;
use desk::card::Card;
use desk::reports::Reports;
use desk::told::Told;
use desk::window::Maker;

use crate::view::View;
use crate::views::{Shown, Views};

/// Where a viewer's eye is at first: over the ground by the gate, till its tab frames what it shows.
const AT_FIRST: crate::orbit::Aim = crate::orbit::Aim { at: [0.0, 0.0], high: 6.0, round: 0.0, lift: 0.2, far: 40.0 };

/// What the editor's worlds are made with; the format of its window's pictures.
pub struct With<'a> {
    pub pool: &'a Arc<Pool>,
    pub card: &'a Card,
    pub format: wgpu::TextureFormat,
    pub told: &'a Told,
    pub root: &'a Path,
}
impl With<'_> {
    /// The first world begun, its scene at `size`.
    pub fn first(&self, size: [u32; 2]) -> Result<Maker, String> {
        self.begun(self.told.world.ok_or("no world to open (--world=3000)")?, size, None)
    }
    /// `hour`: the hour its clock shows as it opens; none: as it was told, or what it is.
    fn begun(&self, which: world::worlds::Which, size: [u32; 2], hour: Option<f64>) -> Result<Maker, String> {
        let mut told = self.told.clone();
        told.from.hour = hour.or(told.from.hour);
        Maker::new(self.pool.clone(), self.card, (&told, self.root), (which, told.from.who), (size, self.format))
    }
    /// The view of a world made: its land, its trees and its light waited for behind the loading screen, as a world opened in place's.
    pub fn view(&self, made: Maker, orbit: Option<crate::orbit::Aim>) -> Result<View, String> {
        let mut v = View::of(self.card, (self.told, self.root), made.taken()?, orbit)?;
        v.flown.settle_anew(self.pool);
        Ok(v)
    }
}

/// The viewers' views, each frame: one asked for begun, unless it is being made already; one made taken in. Never waits.
pub fn viewers(views: &mut Views, with: &With<'_>, reports: &Reports) {
    for own in Shown::OWN {
        let (which, size, focused) = (views.copied(own), views.world.scene.size(), views.world.focused);
        let (view, wanted, coming) = views.own(own);
        let mut done = Ok(());
        if std::mem::take(wanted) && coming.as_ref().is_none_or(|m| m.which() != which) {
            // (The plants in daylight, whatever the hour there; its day bar has it after.)
            let hour = (own == Shown::Nature).then_some(crate::families::grass::HOUR);
            done = with.begun(which, size, hour).map(|m| *coming = Some(m));
        }
        if let Some(made) = coming.take_if(|m| m.there()) {
            done = with.view(made, Some(AT_FIRST)).map(|mut v| {
                if own == Shown::Models {
                    v.ids = crate::view::MODELS;
                }
                v.focus(focused);
                *view = Some(v);
            });
        }
        if let Err(e) = done {
            reports.failed(&format!("a viewer's view: {e}"));
            views.shown = Shown::World;
        }
    }
}
