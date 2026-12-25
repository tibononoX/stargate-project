//! What a place is heard by: the numbers the game has (what was saved, laid over the code's), and over them the figures tried by the tab's bars, heard as they
//! are moved.
use std::path::Path;

use sound::own::{Figures, Own, SOUNDS};
use sound::table::TABLE;

pub struct Tried {
    /// As the game would be heard, read from its files.
    pub game: Own,
    /// What of it was saved could not be laid, in words.
    pub refused: Vec<String>,
    read: bool,
    /// The figures tried, by their rows of the table.
    pub rows: Vec<(usize, Figures)>,
}
impl Default for Tried {
    fn default() -> Tried {
        Tried { game: Own::game(), refused: Vec::new(), read: false, rows: Vec::new() }
    }
}
impl Tried {
    /// The game's files read, the first time it is heard.
    pub fn begins(&mut self, root: &Path) {
        if !self.read {
            self.reads(root);
        }
    }
    fn reads(&mut self, root: &Path) {
        (self.game, self.refused) = desk::saved::heard_on_disk(root);
        self.read = true;
    }
    pub fn own(&self) -> Own {
        let mut own = self.game;
        self.rows.iter().for_each(|(k, f)| own.rows[*k] = *f);
        own
    }
    /// A row of the table by other figures from now on; by the game's own again, none of it is tried.
    pub fn tries(&mut self, k: usize, f: Figures) {
        self.lets_go(k);
        if f != self.game.rows[k] {
            self.rows.push((k, f));
        }
    }
    pub fn lets_go(&mut self, k: usize) {
        self.rows.retain(|t| t.0 != k);
    }
    /// A row's figures as they are tried, written for the game to be built with.
    pub fn save(&mut self, root: &Path, k: usize) -> Result<(), String> {
        crate::saved::write_heard(root, &self.own(), SOUNDS, TABLE[k].name)?;
        self.lets_go(k);
        self.reads(root);
        Ok(())
    }
}
