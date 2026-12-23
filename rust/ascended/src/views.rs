//! The editor's views (docs/ascended-editor-plan/02-the-program.md §4): the world's, flown over, and the Nature Viewer's own, a second copy of the
//! same world turned round a patch of its woods (the owner, 2026-12-22: "The tree viewer should be in its own render window, showing a patch of
//! forest with options to view trees, like the current webgl does"). One is shown at a time, chosen by the tabs over the view; only the one
//! shown is beaten and drawn, the other waits where it was. A viewer's is made beside the window (`crate::coming`), its loading screen over it.
use desk::loading::Loading;
use desk::window::Maker;
use world::worlds::Which;

use crate::view::View;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shown {
    World,
    Nature,
    Planet,
    Models,
    Textures,
}
impl Shown {
    pub const ALL: [Shown; 5] = [Shown::World, Shown::Nature, Shown::Planet, Shown::Models, Shown::Textures];
    /// The viewers with a view of their own, another copy of the world.
    pub const OWN: [Shown; 2] = [Shown::Nature, Shown::Models];
    pub fn name(self) -> &'static str {
        match self {
            Shown::World => "World",
            Shown::Nature => "Nature Viewer",
            Shown::Planet => "Planet",
            Shown::Models => "Models",
            Shown::Textures => "Textures",
        }
    }
}

pub struct Views {
    pub world: View,
    /// The Nature Viewer's, once it is asked for and made.
    pub trees: Option<View>,
    pub shown: Shown,
    /// The Nature Viewer's asked for: begun before the next frame.
    pub wanted: bool,
    /// The Model Viewer's, round what stands by its gate, once it is asked for and made; asked for.
    pub models: Option<View>,
    pub models_wanted: bool,
    /// The Nature Viewer's and the Model Viewer's while they are made, each on a thread of its own.
    pub trees_coming: Option<Maker>,
    pub models_coming: Option<Maker>,
    /// The Planet Viewer's planet, its world's map step by step (`planet::viewed`), once it is asked for: drawn in place of a view, no world's.
    pub planet: Option<crate::planet::viewed::Viewed>,
    /// The Texture Viewer's piece of ground, once it is asked for: no world's either.
    pub textures: Option<Box<crate::textures::Textures>>,
    /// How they are lit, which of their layers drawn (the Light and layers tab): told to each every frame.
    pub lit: crate::editor::lit::Lit,
}

impl Views {
    pub fn new(world: View) -> Views {
        Views {
            world,
            trees: None,
            shown: Shown::World,
            wanted: false,
            models: None,
            models_wanted: false,
            trees_coming: None,
            models_coming: None,
            planet: None,
            textures: None,
            lit: Default::default(),
        }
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
        let (trees, planet, models, textures) = (
            self.trees.is_some() || self.wanted || self.trees_coming.is_some(),
            self.planet.is_some(),
            self.models.is_some() || self.models_wanted || self.models_coming.is_some(),
            self.textures.is_some(),
        );
        Shown::ALL.into_iter().filter(move |s| match s {
            Shown::World => true,
            Shown::Nature => trees,
            Shown::Planet => planet,
            Shown::Models => models,
            Shown::Textures => textures,
        })
    }
    /// The world a viewer's view is a copy of: the Nature Viewer's, the one the world's view runs now, which the seed's corner or the Worlds tab may
    /// have opened in place; the Model Viewer's, its system's gate's, by which what it shows stands.
    pub(crate) fn copied(&self, own: Shown) -> Which {
        let now = self.world.flown.which();
        if own == Shown::Models { Which::gate(now.seed) } else { now }
    }
    /// A viewer's view, whether it is asked for, it while it is made.
    pub(crate) fn own(&mut self, own: Shown) -> (&mut Option<View>, &mut bool, &mut Option<Maker>) {
        match own {
            Shown::Models => (&mut self.models, &mut self.models_wanted, &mut self.models_coming),
            _ => (&mut self.trees, &mut self.wanted, &mut self.trees_coming),
        }
    }
    /// Another world opened in the world's view (the seed's corner, the Worlds tab): the viewers' own views made again of it, whether their
    /// tabs are seen or not, the one being made too (the Nature Viewer's tab reads its species again as it is next shown; the planet takes its
    /// map again as it is).
    pub fn follow(&mut self) {
        for own in Shown::OWN {
            let which = self.copied(own);
            let (view, wanted, coming) = self.own(own);
            if view.as_ref().is_some_and(|v| v.flown.which() != which) || coming.as_ref().is_some_and(|m| m.which() != which) {
                (*view, *wanted, *coming) = (None, true, None);
            }
        }
    }
    /// A viewer's tab shut: its view let go of, made or not, the world's shown.
    pub fn shut(&mut self, own: Shown) {
        let (view, wanted, coming) = self.own(own);
        (*view, *wanted, *coming) = (None, false, None);
        self.shown = Shown::World;
    }
    /// Those being made begun again: the card they were made for is lost.
    pub(crate) fn begun_again(&mut self) {
        for own in Shown::OWN {
            let (_, wanted, coming) = self.own(own);
            *wanted |= coming.take().is_some();
        }
    }
    /// What the view shown waits for, if anything, its loading screen over it (`ui::loading`): the world's view's opening; the Nature
    /// Viewer's, while the world is made aside for the world's view (its own still the old one's), while its own copy is made (not begun
    /// yet: from its first step), then its own.
    pub fn loading(&self) -> Option<Loading> {
        let world = self.world.flown.loading();
        let (view, coming) = match self.shown {
            Shown::World | Shown::Textures => return world,
            Shown::Planet => return None,
            Shown::Nature => (&self.trees, &self.trees_coming),
            Shown::Models => (&self.models, &self.models_coming),
        };
        match view {
            _ if world.is_some_and(|l| l.step < desk::loading::ROUND) => world,
            None => Some(coming.as_ref().map_or(Loading { which: self.copied(self.shown), step: 0, within: 0.0 }, Maker::loading)),
            Some(v) => v.flown.loading(),
        }
    }
    /// The Planet Viewer's planet asked for, and shown.
    pub fn want_planet(&mut self) {
        self.planet.get_or_insert_with(Default::default);
        self.shown = Shown::Planet;
    }
    /// The Texture Viewer's piece of ground asked for, and shown.
    pub fn want_textures(&mut self) -> &mut crate::textures::Textures {
        self.shown = Shown::Textures;
        self.textures.get_or_insert_with(Default::default)
    }
    /// It drawn, while it is shown, by the numbers of the world's view, and lent to the painter.
    pub fn grounds(&mut self, (card, pool, root): (&desk::card::Card, &base::jobs::Pool, &std::path::Path), encoder: &mut wgpu::CommandEncoder, painter: &mut draw::screens::Screens) {
        if let Some(t) = &mut self.textures {
            t.frame((card, pool, root), &self.world, encoder);
            t.lend(painter, &card.device);
        }
    }
    /// The Texture Viewer's piece of ground, while it is what is shown.
    pub fn ground(&self) -> Option<&crate::textures::Textures> {
        self.textures.as_deref().filter(|_| self.shown == Shown::Textures)
    }
    /// Where the view shown is in the window, px.
    pub fn rect(&self) -> Option<[u32; 4]> {
        if let Some(t) = self.ground() { t.rect } else { self.seen().rect }
    }
    /// The Model Viewer's view asked for, and shown.
    pub fn want_models(&mut self) {
        self.models_wanted |= self.models.is_none() && self.models_coming.is_none();
        self.shown = Shown::Models;
    }
    /// The Nature Viewer's view asked for, and shown.
    pub fn want_trees(&mut self) {
        self.wanted |= self.trees.is_none() && self.trees_coming.is_none();
        self.shown = Shown::Nature;
    }
}
