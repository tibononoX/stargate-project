//! The editor's tabs, a line a tab (docs/ascended-editor-plan/03-tabs.md §1): its `pub mod` line and its line here, nothing else edited.
use crate::{editor, families, helpbook, tools};

crate::tabs! {
    View = editor::seen::Seen,
    Light = editor::light::Light,
    Worlds = editor::worlds::Worlds,
    Helpbook = helpbook::Helpbook,
    Nature = families::nature::Nature,
    FrameTiles = tools::frames::Frames,
    Planet = tools::planet::Planet,
    Models = tools::models::Models,
    Ships = tools::ships::Ships,
    Textures = tools::textures::Textures,
    Sounds = tools::sounds::Sounds,
    SoundMap = tools::sound_map::SoundMap,
    Wormhole = tools::wormhole::Wormhole,
}
