//! The door every tab of the Ascended Editor uses (docs/ascended-editor-plan/03-tabs.md §1): a tab is made from what it kept, laid out each
//! frame it is seen over the rectangle it is given, and keeps what it wants for next time. Dispatch is a `match` over one `enum`, never `dyn`
//! (MAP's law 9): a tab added is one line of `tabs!` in `tabs.rs`.
use std::path::Path;

use crate::views::Views;

/// The three groups of the Windows menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Group {
    Editor,
    Families,
    Tools,
}
impl Group {
    pub const ALL: [Group; 3] = [Group::Editor, Group::Families, Group::Tools];
    pub fn name(self) -> &'static str {
        match self {
            Group::Editor => "Editor",
            Group::Families => "Families",
            Group::Tools => "Tools",
        }
    }
}

/// What a tab is given: the views (the one shown by `views.shown()`), the pool, the toast, whether the keys are its own, egui's context, `rust/`.
pub struct Host<'a> {
    pub views: &'a mut Views,
    pub pool: &'a base::jobs::Pool,
    pub toast: &'a mut Option<ui::Toast>,
    /// It is in front: the keys are its own.
    pub keyed: bool,
    pub ctx: &'a egui::Context,
    pub root: &'a Path,
    /// The tab in front of the column, whose Helpbook page is shown.
    pub front: crate::tabs::Which,
}

/// What there is before the first world, while it is made: how far it has come, for its loading screen in the View; the rest as a `Host`'s.
pub struct Bare<'a> {
    pub loading: desk::loading::Loading,
    pub keyed: bool,
    pub ctx: &'a egui::Context,
    pub front: crate::tabs::Which,
}

/// What the tabs are laid out over: a world, or none yet (`Bare`: those that need one wait for it).
pub enum Over<'h, 'a> {
    World(&'h mut Host<'a>),
    Coming(&'h mut Bare<'a>),
}
impl<'h, 'a> From<&'h mut Host<'a>> for Over<'h, 'a> {
    fn from(host: &'h mut Host<'a>) -> Over<'h, 'a> {
        Over::World(host)
    }
}
impl Over<'_, '_> {
    pub fn views(&mut self) -> Option<&mut Views> {
        match self {
            Over::World(host) => Some(host.views),
            Over::Coming(_) => None,
        }
    }
    /// The tab in front of the column, and whether the one laid out next has the keys.
    pub fn told(&mut self, front: crate::tabs::Which, keyed: bool) {
        match self {
            Over::World(host) => (host.front, host.keyed) = (front, keyed),
            Over::Coming(bare) => (bare.front, bare.keyed) = (front, keyed),
        }
    }
}

pub trait Tab: Sized {
    /// Its tab's title, its line in the Windows menu, its Helpbook page's title.
    const NAME: &'static str;
    /// The names it had before, by which a layout or a state kept then still finds it (the Nature Viewer's "Tree viewer").
    const WAS: &'static [&'static str] = &[];
    const GROUP: Group;
    /// Its Helpbook page: what it is for in two lines, its parts, its keys.
    const HELP: ui::help::Page;
    /// The rows of the numbers it saves, by family: the Helpbook's tables under its page (none but the Nature Viewer's).
    fn rows() -> Vec<(&'static str, &'static [world::saved::Row])> {
        Vec::new()
    }
    /// Made from what it kept; asks the pool, waits for nothing.
    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Self;
    /// Each frame it is seen, over `ui.max_rect()`, with no frame or title of its own.
    fn ui(&mut self, ui: &mut egui::Ui, host: &mut Host<'_>);
    /// Made before there is a world, if it needs none; it is then laid out by `ui_bare` till there is one.
    fn bare(_: &Bare<'_>) -> Option<Self> {
        None
    }
    fn ui_bare(&mut self, _: &mut egui::Ui, _: &Bare<'_>) {}
    /// For next time, in the editor's state file (out of git).
    fn kept(&self) -> Option<serde_json::Value> {
        None
    }
    /// A file dropped on the editor, offered to the tab in front first.
    fn dropped(&mut self, _file: &Path) -> bool {
        false
    }
    /// Its things changed and not Saved, shown amber.
    fn unsaved(&self) -> usize {
        0
    }
}

/// The registry: `enum Which` (a plain value: the layout, the Windows menu and the Helpbook keep it) and `enum Open` (a tab open), each method a
/// `match` over the tabs named.
#[macro_export]
macro_rules! tabs {
    ($($name:ident = $ty:ty),* $(,)?) => {
        #[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
        pub enum Which { $($name),* }
        impl Which {
            pub const ALL: &'static [Which] = &[$(Which::$name),*];
            pub fn name(self) -> &'static str { match self { $(Which::$name => <$ty as $crate::tab::Tab>::NAME),* } }
            pub fn group(self) -> $crate::tab::Group { match self { $(Which::$name => <$ty as $crate::tab::Tab>::GROUP),* } }
            pub fn help(self) -> ui::help::Page { match self { $(Which::$name => <$ty as $crate::tab::Tab>::HELP),* } }
            pub fn rows(self) -> Vec<(&'static str, &'static [world::saved::Row])> { match self { $(Which::$name => <$ty as $crate::tab::Tab>::rows()),* } }
            /// The tab named so (as `name` writes it, or as it was named before: `Tab::WAS`), if there is one.
            pub fn named(name: &str) -> Option<Which> { Which::ALL.iter().copied().find(|w| w.name() == name || w.was().contains(&name)) }
            pub fn was(self) -> &'static [&'static str] { match self { $(Which::$name => <$ty as $crate::tab::Tab>::WAS),* } }
            pub fn open(self, host: &mut $crate::tab::Host<'_>, kept: Option<&serde_json::Value>) -> Open {
                match self { $(Which::$name => Open::$name(<$ty as $crate::tab::Tab>::opened(host, kept))),* }
            }
            /// Opened before there is a world; none: it waits for one.
            pub fn bare(self, bare: &$crate::tab::Bare<'_>) -> Option<Open> { match self { $(Which::$name => <$ty as $crate::tab::Tab>::bare(bare).map(Open::$name)),* } }
        }
        // (A tab open at most once each: their sizes never add up.)
        #[allow(clippy::large_enum_variant)]
        pub enum Open { $($name($ty)),* }
        impl Open {
            pub fn which(&self) -> Which { match self { $(Open::$name(_) => Which::$name),* } }
            pub fn ui(&mut self, ui: &mut egui::Ui, host: &mut $crate::tab::Host<'_>) { match self { $(Open::$name(t) => $crate::tab::Tab::ui(t, ui, host)),* } }
            pub fn ui_bare(&mut self, ui: &mut egui::Ui, bare: &$crate::tab::Bare<'_>) { match self { $(Open::$name(t) => $crate::tab::Tab::ui_bare(t, ui, bare)),* } }
            pub fn kept(&self) -> Option<serde_json::Value> { match self { $(Open::$name(t) => $crate::tab::Tab::kept(t)),* } }
            pub fn dropped(&mut self, file: &std::path::Path) -> bool { match self { $(Open::$name(t) => $crate::tab::Tab::dropped(t, file)),* } }
            pub fn unsaved(&self) -> usize { match self { $(Open::$name(t) => $crate::tab::Tab::unsaved(t)),* } }
        }
    };
}
