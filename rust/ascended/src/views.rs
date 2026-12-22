//! The editor's views (docs/ascended-editor-plan/02-the-program.md §4): the world's, flown over, and the Nature Viewer's own, a second copy of the
//! same world turned round a patch of its woods (the owner, 2026-12-22: "The tree viewer should be in its own render window, showing a patch of
//! forest with options to view trees, like the current webgl does"). One is shown at a time, chosen by the tabs over the view; only the one
//! shown is beaten and drawn, the other waits where it was.
use crate::view::View;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shown {
    World,
    Nature,
    Planet,
    Models,
}
impl Shown {
    pub const ALL: [Shown; 4] = [Shown::World, Shown::Nature, Shown::Planet, Shown::Models];
    pub fn name(self) -> &'static str {
        match self {
            Shown::World => "World",
            Shown::Nature => "Nature Viewer",
            Shown::Planet => "Planet",
            Shown::Models => "Models",
        }
    }
}

pub struct Views {
    pub world: View,
    /// The Nature Viewer's, once it is asked for (made before the next frame).
    pub trees: Option<View>,
    pub shown: Shown,
    /// The Nature Viewer's asked for and not yet made.
    pub wanted: bool,
    /// The Model Viewer's, round what stands by its gate, once it is asked for (made before the next frame); asked for and not yet made.
    pub models: Option<View>,
    pub models_wanted: bool,
    /// The Planet Viewer's planet, its world's map step by step (`planet::viewed`), once it is asked for: drawn in place of a view, no world's.
    pub planet: Option<crate::planet::viewed::Viewed>,
    /// How they are lit, which of their layers drawn (the Light and layers tab): told to each every frame.
    pub lit: crate::editor::lit::Lit,
}

impl Views {
    pub fn new(world: View) -> Views {
        Views { world, trees: None, shown: Shown::World, wanted: false, models: None, models_wanted: false, planet: None, lit: Default::default() }
    }
    /// The view shown: a viewer's while it is chosen and made, else the world's.
    pub fn shown(&mut self) -> &mut View {
        match (self.shown, &mut self.trees, &mut self.models) {
            (Shown::Nature, Some(v), _) | (Shown::Models, _, Some(v)) => v,
            _ => &mut self.world,
        }
    }
    pub fn seen(&self) -> &View {
        match (self.shown, &self.trees, &self.models) {
            (Shown::Nature, Some(v), _) | (Shown::Models, _, Some(v)) => v,
            _ => &self.world,
        }
    }
    /// The views there are, the one shown and the others.
    pub fn each(&mut self) -> impl Iterator<Item = &mut View> {
        std::iter::once(&mut self.world).chain(self.trees.as_mut()).chain(self.models.as_mut())
    }
    /// Whether the view chosen is a viewer's not made yet.
    pub fn making(&self) -> bool {
        matches!((self.shown, &self.trees, &self.models), (Shown::Nature, None, _) | (Shown::Models, _, None))
    }
    /// Which can be chosen: the world's, the others once asked for.
    pub fn choices(&self) -> impl Iterator<Item = Shown> + use<> {
        let (trees, planet, models) = (self.trees.is_some() || self.wanted, self.planet.is_some(), self.models.is_some() || self.models_wanted);
        Shown::ALL.into_iter().filter(move |s| match s {
            Shown::World => true,
            Shown::Nature => trees,
            Shown::Planet => planet,
            Shown::Models => models,
        })
    }
    /// Another world opened in the world's view (the seed's corner, the Worlds tab): the Nature Viewer's own view made again of it, whether its
    /// tab is seen or not (its tab reads its species again as it is next shown; the planet takes its map again as it is).
    pub fn follow(&mut self) {
        let now = self.world.flown.which();
        if self.trees.as_ref().is_some_and(|t| t.flown.which() != now) {
            self.trees = None;
            self.wanted = true;
        }
        // (What it shows stands by the gate: of any body of a system, its gate's world.)
        if self.models.as_ref().is_some_and(|m| m.flown.which().seed != now.seed) {
            self.models = None;
            self.models_wanted = true;
        }
    }
    /// What the view shown waits for, if anything, its loading screen over it (`ui::loading`): the world's view's opening; the Nature
    /// Viewer's, while the world is made aside for the world's view (its own still the old one's), while its own copy is made again (none
    /// yet: from its first step), then its own.
    pub fn loading(&self) -> Option<desk::loading::Loading> {
        let world = self.world.flown.loading();
        match self.shown {
            Shown::World => world,
            Shown::Planet => None,
            Shown::Nature | Shown::Models => match if self.shown == Shown::Nature { &self.trees } else { &self.models } {
                _ if world.is_some_and(|l| l.step < desk::loading::ROUND) => world,
                None => Some(desk::loading::Loading { which: self.world.flown.which(), step: 0, within: 0.0 }),
                Some(t) => t.flown.loading(),
            },
        }
    }
    /// The Planet Viewer's planet asked for, and shown.
    pub fn want_planet(&mut self) {
        self.planet.get_or_insert_with(Default::default);
        self.shown = Shown::Planet;
    }
    /// The Model Viewer's view asked for, and shown.
    pub fn want_models(&mut self) {
        self.models_wanted |= self.models.is_none();
        self.shown = Shown::Models;
    }
    /// The Nature Viewer's view asked for, and shown.
    pub fn want_trees(&mut self) {
        self.wanted |= self.trees.is_none();
        self.shown = Shown::Nature;
    }
}
