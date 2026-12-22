//! The editor's tabs, a line a tab (docs/ascended-editor-plan/03-tabs.md §1): its `pub mod` line and its line here, nothing else edited.
use crate::{editor, families, helpbook};

crate::tabs! {
    View = editor::seen::Seen,
    Light = editor::light::Light,
    Helpbook = helpbook::Helpbook,
    Trees = families::trees::Trees,
}
