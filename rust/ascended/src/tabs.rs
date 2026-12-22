//! The editor's tabs, a line a tab (docs/ascended-editor-plan/03-tabs.md §1): its `pub mod` line and its line here, nothing else edited.
use crate::{editor, families, helpbook, tools};

crate::tabs! {
    View = editor::seen::Seen,
    Light = editor::light::Light,
    Worlds = editor::worlds::Worlds,
    Helpbook = helpbook::Helpbook,
    Trees = families::trees::Trees,
    Grass = families::family::Of<families::grass_forms::GrassForms>,
    ColumnCacti = families::family::Of<families::cacti_forms::ColumnCacti>,
    LowCacti = families::family::Of<families::cacti_forms::LowCacti>,
    FrameTiles = tools::frames::Frames,
    Planet = tools::planet::Planet,
    Models = tools::models::Models,
}
