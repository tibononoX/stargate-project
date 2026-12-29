//! The orders of a page (`files.rs` in the place of its files): one lot at a time in the browser's own storage, put there by who drives it
//! (`tools/page.mjs`, 'do ...'), taken, its answer left beside.
use std::path::{Path, PathBuf};

use crate::web;

/// Looked for so often at the most, s.
const LOOKS: f64 = 0.04;
const ORDERS: &str = "driven.orders";
const ANSWER: &str = "driven.answer";

pub struct Files {
    pub folder: PathBuf,
    looked: f64,
}
impl Files {
    pub fn open(folder: &Path, _: Option<&str>) -> Result<Files, String> {
        Ok(Files { folder: folder.into(), looked: f64::NEG_INFINITY })
    }
    pub fn next(&mut self, now: f64) -> Option<(String, String)> {
        if now - self.looked < LOOKS {
            return None;
        }
        self.looked = now;
        web::taken(ORDERS).map(|text| (ORDERS.into(), text))
    }
    /// (One lot at a time: none comes behind the one in hand.)
    pub fn closing(&mut self, _: f64) -> Option<String> {
        None
    }
    /// (No file beside it in a page: all of it.)
    pub fn answer(&self, _: &str, text: &str, all: Option<&str>) {
        web::write(ANSWER, all.unwrap_or(text));
    }
}
