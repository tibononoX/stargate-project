//! A tool's help, as the Ascended Editor's Helpbook shows it (docs/ascended-editor-plan/03-tabs.md §1): plain values, a `const` holding a page,
//! so that a tool's crate gives its page without knowing the editor. No figure typed in them: a row's figures are its table's.

/// A tab's page: what it is for, two lines at most; its parts; its keys, hinted in its bottom right corner.
#[derive(Clone, Copy, Debug)]
pub struct Page {
    pub about: &'static str,
    pub parts: &'static [Part],
    pub keys: &'static [Key],
}
/// A part of the tab; the "?" by it shows `does` while hovered.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub name: &'static str,
    pub does: &'static str,
}
/// A key, as "Shift + Left"; `verb` the word written before it.
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub key: &'static str,
    pub verb: Verb,
    pub does: &'static str,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Press,
    Hold,
    Turn,
}
impl Verb {
    pub fn word(self) -> &'static str {
        match self {
            Verb::Press => "Press",
            Verb::Hold => "Hold",
            Verb::Turn => "Turn",
        }
    }
}
impl Page {
    /// The part named so, if the page has it.
    pub fn part(&self, name: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.name == name)
    }
}
