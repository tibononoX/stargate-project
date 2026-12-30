//! The program's own picture, for the taskbar and its shortcut: the gate, blue within.
use egui::{Color32, Pos2};
use painted::icon;

fn inside(p: &egui::Painter, middle: Pos2, radius: f32) {
    p.circle_filled(middle, radius, Color32::from_rgb(0x12, 0x5f, 0x9b));
}
/// `size` across, red, green, blue and how solid, a pixel after the other.
pub fn rgba(size: usize) -> Vec<u8> {
    icon::rgba(size, inside)
}
/// A shortcut's file (.ico).
pub fn file() -> Vec<u8> {
    icon::file(inside)
}
