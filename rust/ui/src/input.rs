//! egui's whole input from a window's, with no window's type here (`ui` knows nothing of the card nor the window): keys by their place's
//! name as winit's `KeyCode` writes them ("KeyA", "Digit1", "ArrowLeft", "F6", "NumpadEnter"), each program keeping its few lines of glue.

/// The egui key a key's place names; none, one egui has no key for.
pub fn key_of(name: &str) -> Option<egui::Key> {
    let short = name.strip_prefix("Key").or_else(|| name.strip_prefix("Digit")).unwrap_or(match name {
        "NumpadEnter" => "Enter",
        "Backquote" => "Backtick",
        "BracketLeft" => "OpenBracket",
        "BracketRight" => "CloseBracket",
        "Equal" => "Equals",
        "Period" => "Period",
        _ => name,
    });
    egui::Key::from_name(short)
}

/// The modifiers held, as egui has them (Ctrl is the command key on Windows).
pub fn modifiers(alt: bool, ctrl: bool, shift: bool) -> egui::Modifiers {
    egui::Modifiers { alt, ctrl, shift, mac_cmd: false, command: ctrl }
}

#[cfg(test)]
mod tests {
    use super::key_of;
    #[test]
    fn the_keys_reach_egui_by_their_place_s_name() {
        for (name, key) in [
            ("KeyA", egui::Key::A),
            ("Digit1", egui::Key::Num1),
            ("ArrowLeft", egui::Key::ArrowLeft),
            ("F6", egui::Key::F6),
            ("Escape", egui::Key::Escape),
            ("NumpadEnter", egui::Key::Enter),
            ("Space", egui::Key::Space),
            ("Backspace", egui::Key::Backspace),
        ] {
            assert_eq!(key_of(name), Some(key), "{name}");
        }
        assert_eq!(key_of("NotAKey"), None);
    }
}
