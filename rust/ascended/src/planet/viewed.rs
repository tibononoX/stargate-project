//! The Planet Viewer's planet as it is viewed (docs/ascended-editor-plan/05-the-planet-viewer.md): the world's own map, its step, how it is looked at,
//! its pictures painted on the pool a step at a time and kept while the world is the same; drawn in the View when "Planet" is chosen over it.
use std::collections::HashMap;
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use egui::{Align2, Color32, Rect, Sense, Stroke};
use ui::look;
use world::map::covers::QuickBiome;
use world::map::ways::V3;
use world::worlds::Mapped;

use super::drawn::{Look, NEAR, drawn_at, mesh, turned, under};
use super::{HIGH, Step, WIDE, painted};

pub struct Viewed {
    pub step: Step,
    pub look: Look,
    /// The world its map is of, the world's view's (the Worlds tab opens another), and its map.
    of: Option<world::worlds::Which>,
    pub mapped: Option<Arc<Mapped>>,
    /// Where its gate stands on its map.
    gate: V3,
    pictures: HashMap<Step, egui::TextureHandle>,
    painting: Option<(Step, Asked<Vec<u8>>)>,
    /// Its map's covers, made once (the readout's).
    covers: Option<Arc<Vec<Option<QuickBiome>>>>,
    covering: Option<Asked<Vec<Option<QuickBiome>>>>,
    /// The way on the map under the pointer.
    pub pointed: Option<V3>,
}

impl Default for Viewed {
    fn default() -> Viewed {
        Viewed {
            step: Step::Sea,
            look: Look { globe: true, middle: [0.0, 0.0], near: 1.0 },
            of: None,
            mapped: None,
            gate: [0.0, 1.0, 0.0],
            pictures: HashMap::new(),
            painting: None,
            covers: None,
            covering: None,
            pointed: None,
        }
    }
}

impl Viewed {
    /// Each frame: the world's map taken again once it is another world's (looking at its gate), its step's picture asked for, what came put on
    /// the card.
    pub fn beat(&mut self, ctx: &egui::Context, pool: &Pool, world: &crate::view::View) {
        let which = world.flown.which();
        if self.of != Some(which) {
            let mapped = world.flown.over.place().mapped.clone();
            let gate = world.flown.over.place().gate.place.up;
            self.look.middle = world::other_world::lat_lon_on_planet(mapped.facts.seed, gate).map(f64::to_degrees);
            (self.of, self.mapped, self.gate, self.covers, self.pointed) = (Some(which), Some(mapped), gate, None, None);
            (self.pictures, self.painting, self.covering) = (HashMap::new(), None, None);
        }
        let Some(mapped) = self.mapped.clone() else { return };
        if let Some((step, asked)) = &mut self.painting
            && let State::Done(rgba) = asked.take()
        {
            let image = egui::ColorImage::from_rgba_unmultiplied([WIDE, HIGH], &rgba);
            self.pictures.insert(*step, ctx.load_texture(format!("planet {}", step.name()), image, egui::TextureOptions::LINEAR));
            self.painting = None;
        }
        if self.painting.is_none() && !self.pictures.contains_key(&self.step) {
            let (step, m) = (self.step, mapped.clone());
            self.painting = Some((step, pool.ask(Need::UnderTheFeet, move |_| painted(step, &m))));
        }
        if let Some(asked) = &mut self.covering
            && let State::Done(c) = asked.take()
        {
            (self.covers, self.covering) = (Some(Arc::new(c)), None);
        }
        if self.covers.is_none() && self.covering.is_none() {
            self.covering = Some(pool.ask(Need::Ahead, move |_| world::numbers::covers::covers_of(&mapped.map)));
        }
    }
    /// Whether its step's picture is being painted.
    pub fn painting(&self) -> bool {
        self.painting.is_some() && !self.pictures.contains_key(&self.step)
    }
    /// What is told of the place under the pointer (`super::told`).
    pub fn told(&self) -> Option<Vec<(String, String)>> {
        let (mapped, covers, d) = (self.mapped.as_ref()?, self.covers.as_ref()?, self.pointed?);
        Some(super::told(self.step, mapped, covers, d))
    }
    /// The middle looked at taken back to its gate.
    pub fn home(&mut self) {
        if let Some(m) = &self.mapped {
            self.look.middle = world::other_world::lat_lon_on_planet(m.facts.seed, self.gate).map(f64::to_degrees);
        }
    }

    /// Drawn in the View, over `r`: the mouse held turns it, the wheel brings it nearer; the place under the pointer kept.
    pub fn ui(&mut self, ui: &mut egui::Ui, r: Rect) {
        let p = ui.painter_at(r);
        p.rect_filled(r, 0.0, Color32::from_rgb(4, 10, 18));
        let response = ui.interact(r, ui.scope_id().with("planet"), Sense::click_and_drag());
        let Some(mapped) = self.mapped.clone() else { return };
        let seed = mapped.facts.seed;
        if response.dragged() {
            self.look.middle = turned(self.look, r, response.drag_delta());
        }
        if response.hovered() {
            let wheel = ui.input(|i| i.smooth_scroll_delta.y);
            self.look.near = (self.look.near * f64::from(wheel * 0.002).exp()).clamp(NEAR[0], NEAR[1]);
        }
        self.pointed = response.hover_pos().and_then(|at| under(seed, self.look, r, at));
        match self.pictures.get(&self.step).or_else(|| self.pictures.values().next()) {
            Some(t) => {
                p.add(egui::Shape::mesh(mesh(t.id(), seed, self.look, r)));
            }
            None => drop(p.text(r.center(), Align2::CENTER_CENTER, "PAINTING THE PLANET…", look::titled(0.9), look::SECOND)),
        }
        if self.look.globe {
            let (c, radius) = super::drawn::globe(r, self.look.near);
            p.circle_stroke(c, radius, Stroke::new(1.0, look::SECOND.gamma_multiply(0.5)));
        }
        // (Its gate.)
        if let Some(at) = drawn_at(seed, self.look, r, self.gate) {
            p.circle_stroke(at, 7.0, Stroke::new(2.0, look::AMBER));
            p.text(at + egui::vec2(10.0, -10.0), Align2::LEFT_BOTTOM, "GATE", look::strong(0.75), look::AMBER);
        }
        if let Some(at) = self.pointed.and_then(|d| drawn_at(seed, self.look, r, d)) {
            p.circle_stroke(at, 4.0, Stroke::new(1.5, look::CYAN));
        }
    }
}
