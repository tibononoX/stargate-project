//! The window (next).
use crate::card::Asked;
use crate::files::Folder;

pub fn open(_: Asked, _: Folder, _: Folder, _: &str) -> Result<(), String> {
    Err("no window yet".into())
}
