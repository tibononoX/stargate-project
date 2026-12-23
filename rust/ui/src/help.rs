//! A tool's or a tab's help, as plain values a `const` holds (docs/ascended-editor-plan, part 03 §1): what it is for, its parts, its keys.
//! The editor's Helpbook shows it; the tool's own hints come from its keys, so the two say the same. Its title is the tool's name. No
//! figure is typed in it: those are the code's.

/// A tool's help.
#[derive(Clone, Copy, Debug)]
pub struct Page {
    /// What it is for, two lines at most.
    pub about: &'static str,
    pub parts: &'static [Part],
    pub keys: &'static [Key],
}

/// A part of a tool: its "?" shows `does` while pointed at.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub name: &'static str,
    pub does: &'static str,
}

/// A key and what it does, hinted in the tool's bottom right corner: `key` as "Shift + Left".
#[derive(Clone, Copy, Debug)]
pub struct Key {
    pub key: &'static str,
    pub verb: Verb,
    pub does: &'static str,
}

/// The word written before the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb {
    Press,
    Hold,
    Turn,
    Push,
    LetGo,
}

impl Verb {
    pub fn word(self) -> &'static str {
        match self {
            Verb::Press => "Press",
            Verb::Hold => "Hold",
            Verb::Turn => "Turn",
            Verb::Push => "Push",
            Verb::LetGo => "Let go of",
        }
    }
}

impl Page {
    /// What a part does, by its name; nothing if the page hasn't it.
    pub fn part(&self, name: &str) -> &'static str {
        self.parts.iter().find(|p| p.name == name).map_or("", |p| p.does)
    }
}
