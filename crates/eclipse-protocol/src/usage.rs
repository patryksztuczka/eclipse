#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usage {
    pub code: u8,
    pub id: &'static str,
    pub label: &'static str,
}

const fn u(code: u8, id: &'static str, label: &'static str) -> Usage {
    Usage { code, id, label }
}

pub fn usage_by_code(code: u8) -> Option<&'static Usage> {
    USAGES.iter().find(|usage| usage.code == code)
}

pub fn usage_by_id(id: &str) -> Option<&'static Usage> {
    USAGES.iter().find(|usage| usage.id == id)
}

pub const USAGES: [Usage; 134] = [
    u(0x04, "KeyA", "A"),
    u(0x05, "KeyB", "B"),
    u(0x06, "KeyC", "C"),
    u(0x07, "KeyD", "D"),
    u(0x08, "KeyE", "E"),
    u(0x09, "KeyF", "F"),
    u(0x0a, "KeyG", "G"),
    u(0x0b, "KeyH", "H"),
    u(0x0c, "KeyI", "I"),
    u(0x0d, "KeyJ", "J"),
    u(0x0e, "KeyK", "K"),
    u(0x0f, "KeyL", "L"),
    u(0x10, "KeyM", "M"),
    u(0x11, "KeyN", "N"),
    u(0x12, "KeyO", "O"),
    u(0x13, "KeyP", "P"),
    u(0x14, "KeyQ", "Q"),
    u(0x15, "KeyR", "R"),
    u(0x16, "KeyS", "S"),
    u(0x17, "KeyT", "T"),
    u(0x18, "KeyU", "U"),
    u(0x19, "KeyV", "V"),
    u(0x1a, "KeyW", "W"),
    u(0x1b, "KeyX", "X"),
    u(0x1c, "KeyY", "Y"),
    u(0x1d, "KeyZ", "Z"),
    u(0x1e, "Digit1", "1"),
    u(0x1f, "Digit2", "2"),
    u(0x20, "Digit3", "3"),
    u(0x21, "Digit4", "4"),
    u(0x22, "Digit5", "5"),
    u(0x23, "Digit6", "6"),
    u(0x24, "Digit7", "7"),
    u(0x25, "Digit8", "8"),
    u(0x26, "Digit9", "9"),
    u(0x27, "Digit0", "0"),
    u(0x28, "Enter", "Enter"),
    u(0x29, "Escape", "Esc"),
    u(0x2a, "Backspace", "Backspace"),
    u(0x2b, "Tab", "Tab"),
    u(0x2c, "Space", "Space"),
    u(0x2d, "Minus", "-"),
    u(0x2e, "Equal", "="),
    u(0x2f, "BracketLeft", "["),
    u(0x30, "BracketRight", "]"),
    u(0x31, "Backslash", "\\"),
    u(0x32, "IntlHash", "#"),
    u(0x33, "Semicolon", ";"),
    u(0x34, "Quote", "'"),
    u(0x35, "Backquote", "`"),
    u(0x36, "Comma", ","),
    u(0x37, "Period", "."),
    u(0x38, "Slash", "/"),
    u(0x39, "CapsLock", "Caps Lock"),
    u(0x3a, "F1", "F1"),
    u(0x3b, "F2", "F2"),
    u(0x3c, "F3", "F3"),
    u(0x3d, "F4", "F4"),
    u(0x3e, "F5", "F5"),
    u(0x3f, "F6", "F6"),
    u(0x40, "F7", "F7"),
    u(0x41, "F8", "F8"),
    u(0x42, "F9", "F9"),
    u(0x43, "F10", "F10"),
    u(0x44, "F11", "F11"),
    u(0x45, "F12", "F12"),
    u(0x46, "PrintScreen", "Print Screen"),
    u(0x47, "ScrollLock", "Scroll Lock"),
    u(0x48, "Pause", "Pause"),
    u(0x49, "Insert", "Insert"),
    u(0x4a, "Home", "Home"),
    u(0x4b, "PageUp", "Page Up"),
    u(0x4c, "Delete", "Delete"),
    u(0x4d, "End", "End"),
    u(0x4e, "PageDown", "Page Down"),
    u(0x4f, "ArrowRight", "→"),
    u(0x50, "ArrowLeft", "←"),
    u(0x51, "ArrowDown", "↓"),
    u(0x52, "ArrowUp", "↑"),
    u(0x53, "NumLock", "Num Lock"),
    u(0x54, "NumpadDivide", "Num /"),
    u(0x55, "NumpadMultiply", "Num *"),
    u(0x56, "NumpadSubtract", "Num -"),
    u(0x57, "NumpadAdd", "Num +"),
    u(0x58, "NumpadEnter", "Num Enter"),
    u(0x59, "Numpad1", "Num 1"),
    u(0x5a, "Numpad2", "Num 2"),
    u(0x5b, "Numpad3", "Num 3"),
    u(0x5c, "Numpad4", "Num 4"),
    u(0x5d, "Numpad5", "Num 5"),
    u(0x5e, "Numpad6", "Num 6"),
    u(0x5f, "Numpad7", "Num 7"),
    u(0x60, "Numpad8", "Num 8"),
    u(0x61, "Numpad9", "Num 9"),
    u(0x62, "Numpad0", "Num 0"),
    u(0x63, "NumpadDecimal", "Num ."),
    u(0x64, "IntlBackslash", "ISO \\"),
    u(0x65, "ContextMenu", "Menu"),
    u(0x66, "Power", "Power"),
    u(0x67, "NumpadEqual", "Num ="),
    u(0x68, "F13", "F13"),
    u(0x69, "F14", "F14"),
    u(0x6a, "F15", "F15"),
    u(0x6b, "F16", "F16"),
    u(0x6c, "F17", "F17"),
    u(0x6d, "F18", "F18"),
    u(0x6e, "F19", "F19"),
    u(0x6f, "F20", "F20"),
    u(0x70, "F21", "F21"),
    u(0x71, "F22", "F22"),
    u(0x72, "F23", "F23"),
    u(0x73, "F24", "F24"),
    u(0x74, "Open", "Execute"),
    u(0x75, "Help", "Help"),
    u(0x76, "Props", "Menu (alt)"),
    u(0x77, "Select", "Select"),
    u(0x78, "Stop", "Stop"),
    u(0x79, "Again", "Again"),
    u(0x7a, "Undo", "Undo"),
    u(0x7b, "Cut", "Cut"),
    u(0x7c, "Copy", "Copy"),
    u(0x7d, "Paste", "Paste"),
    u(0x7e, "Find", "Find"),
    u(0x7f, "AudioVolumeMute", "Mute"),
    u(0x80, "AudioVolumeUp", "Volume up"),
    u(0x81, "AudioVolumeDown", "Volume down"),
    u(0xe0, "ControlLeft", "Left Ctrl"),
    u(0xe1, "ShiftLeft", "Left Shift"),
    u(0xe2, "AltLeft", "Left Alt / ⌥"),
    u(0xe3, "MetaLeft", "Left Win / ⌘"),
    u(0xe4, "ControlRight", "Right Ctrl"),
    u(0xe5, "ShiftRight", "Right Shift"),
    u(0xe6, "AltRight", "Right Alt / ⌥"),
    u(0xe7, "MetaRight", "Right Win / ⌘"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_ids_are_unique() {
        for (i, a) in USAGES.iter().enumerate() {
            for b in &USAGES[i + 1..] {
                assert_ne!(a.code, b.code, "{} and {}", a.id, b.id);
                assert_ne!(a.id, b.id);
            }
        }
    }

    #[test]
    fn every_physical_key_except_fn_names_a_usage() {
        for key in crate::KEYS {
            if key.id != "Fn" {
                assert!(usage_by_id(key.id).is_some(), "{}", key.id);
            }
        }
    }
}
