#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    Ansi87,
    Iso87,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhysicalKey {
    pub id: &'static str,
    pub slot: usize,
}

pub fn key_by_id(id: &str) -> Option<&'static PhysicalKey> {
    KEYS.iter().find(|key| key.id == id)
}

pub fn key_in_slot(slot: usize) -> Option<&'static PhysicalKey> {
    KEYS.iter().find(|key| key.slot == slot)
}

pub const KEYS: [PhysicalKey; 87] = [
    PhysicalKey {
        id: "Escape",
        slot: 0,
    },
    PhysicalKey { id: "F1", slot: 6 },
    PhysicalKey { id: "F2", slot: 12 },
    PhysicalKey { id: "F3", slot: 18 },
    PhysicalKey { id: "F4", slot: 24 },
    PhysicalKey { id: "F5", slot: 30 },
    PhysicalKey { id: "F6", slot: 36 },
    PhysicalKey { id: "F7", slot: 42 },
    PhysicalKey { id: "F8", slot: 48 },
    PhysicalKey { id: "F9", slot: 54 },
    PhysicalKey { id: "F10", slot: 60 },
    PhysicalKey { id: "F11", slot: 66 },
    PhysicalKey { id: "F12", slot: 72 },
    PhysicalKey {
        id: "PrintScreen",
        slot: 78,
    },
    PhysicalKey {
        id: "ScrollLock",
        slot: 84,
    },
    PhysicalKey {
        id: "Pause",
        slot: 90,
    },
    PhysicalKey {
        id: "Backquote",
        slot: 1,
    },
    PhysicalKey {
        id: "Digit1",
        slot: 7,
    },
    PhysicalKey {
        id: "Digit2",
        slot: 13,
    },
    PhysicalKey {
        id: "Digit3",
        slot: 19,
    },
    PhysicalKey {
        id: "Digit4",
        slot: 25,
    },
    PhysicalKey {
        id: "Digit5",
        slot: 31,
    },
    PhysicalKey {
        id: "Digit6",
        slot: 37,
    },
    PhysicalKey {
        id: "Digit7",
        slot: 43,
    },
    PhysicalKey {
        id: "Digit8",
        slot: 49,
    },
    PhysicalKey {
        id: "Digit9",
        slot: 55,
    },
    PhysicalKey {
        id: "Digit0",
        slot: 61,
    },
    PhysicalKey {
        id: "Minus",
        slot: 67,
    },
    PhysicalKey {
        id: "Equal",
        slot: 73,
    },
    PhysicalKey {
        id: "Backspace",
        slot: 79,
    },
    PhysicalKey {
        id: "Insert",
        slot: 85,
    },
    PhysicalKey { id: "Home", slot: 91 },
    PhysicalKey {
        id: "PageUp",
        slot: 87,
    },
    PhysicalKey { id: "Tab", slot: 2 },
    PhysicalKey { id: "KeyQ", slot: 8 },
    PhysicalKey { id: "KeyW", slot: 14 },
    PhysicalKey { id: "KeyE", slot: 20 },
    PhysicalKey { id: "KeyR", slot: 26 },
    PhysicalKey { id: "KeyT", slot: 32 },
    PhysicalKey { id: "KeyY", slot: 38 },
    PhysicalKey { id: "KeyU", slot: 44 },
    PhysicalKey { id: "KeyI", slot: 50 },
    PhysicalKey { id: "KeyO", slot: 56 },
    PhysicalKey { id: "KeyP", slot: 62 },
    PhysicalKey {
        id: "BracketLeft",
        slot: 68,
    },
    PhysicalKey {
        id: "BracketRight",
        slot: 74,
    },
    PhysicalKey {
        id: "Backslash",
        slot: 80,
    },
    PhysicalKey {
        id: "Delete",
        slot: 86,
    },
    PhysicalKey { id: "End", slot: 92 },
    PhysicalKey {
        id: "PageDown",
        slot: 93,
    },
    PhysicalKey {
        id: "CapsLock",
        slot: 3,
    },
    PhysicalKey { id: "KeyA", slot: 9 },
    PhysicalKey { id: "KeyS", slot: 15 },
    PhysicalKey { id: "KeyD", slot: 21 },
    PhysicalKey { id: "KeyF", slot: 27 },
    PhysicalKey { id: "KeyG", slot: 33 },
    PhysicalKey { id: "KeyH", slot: 39 },
    PhysicalKey { id: "KeyJ", slot: 45 },
    PhysicalKey { id: "KeyK", slot: 51 },
    PhysicalKey { id: "KeyL", slot: 57 },
    PhysicalKey {
        id: "Semicolon",
        slot: 63,
    },
    PhysicalKey {
        id: "Quote",
        slot: 69,
    },
    PhysicalKey {
        id: "Enter",
        slot: 75,
    },
    PhysicalKey {
        id: "ShiftLeft",
        slot: 5,
    },
    PhysicalKey { id: "KeyZ", slot: 10 },
    PhysicalKey { id: "KeyX", slot: 16 },
    PhysicalKey { id: "KeyC", slot: 22 },
    PhysicalKey { id: "KeyV", slot: 28 },
    PhysicalKey { id: "KeyB", slot: 34 },
    PhysicalKey { id: "KeyN", slot: 40 },
    PhysicalKey { id: "KeyM", slot: 46 },
    PhysicalKey {
        id: "Comma",
        slot: 52,
    },
    PhysicalKey {
        id: "Period",
        slot: 58,
    },
    PhysicalKey {
        id: "Slash",
        slot: 64,
    },
    PhysicalKey {
        id: "ShiftRight",
        slot: 70,
    },
    PhysicalKey {
        id: "ArrowUp",
        slot: 76,
    },
    PhysicalKey {
        id: "ControlLeft",
        slot: 11,
    },
    PhysicalKey {
        id: "MetaLeft",
        slot: 17,
    },
    PhysicalKey {
        id: "AltLeft",
        slot: 23,
    },
    PhysicalKey {
        id: "Space",
        slot: 29,
    },
    PhysicalKey {
        id: "AltRight",
        slot: 65,
    },
    PhysicalKey { id: "Fn", slot: 71 },
    PhysicalKey {
        id: "ContextMenu",
        slot: 77,
    },
    PhysicalKey {
        id: "ControlRight",
        slot: 83,
    },
    PhysicalKey {
        id: "ArrowLeft",
        slot: 89,
    },
    PhysicalKey {
        id: "ArrowDown",
        slot: 95,
    },
    PhysicalKey {
        id: "ArrowRight",
        slot: 82,
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::keymap::SLOTS;

    #[test]
    fn every_key_has_its_own_slot() {
        let mut seen = [false; SLOTS];
        for key in KEYS {
            assert!(key.slot < SLOTS, "{}", key.id);
            assert!(!seen[key.slot], "{} shares slot {}", key.id, key.slot);
            seen[key.slot] = true;
        }
    }
}
