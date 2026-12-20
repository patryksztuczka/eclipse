use crate::action::Action;

pub const SLOTS: usize = 96;
pub const KEYMAP_BYTES: usize = 248;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Keymap {
    bytes: [u8; KEYMAP_BYTES],
}

impl Keymap {
    pub fn from_bytes(bytes: [u8; KEYMAP_BYTES]) -> Self {
        Self { bytes }
    }

    pub fn as_bytes(&self) -> &[u8; KEYMAP_BYTES] {
        &self.bytes
    }

    pub fn action(&self, slot: usize) -> Option<Action> {
        (slot < SLOTS).then(|| Action::decode(self.bytes[slot], self.bytes[SLOTS + slot]))
    }

    pub fn set(&mut self, slot: usize, action: Action) -> bool {
        if slot >= SLOTS {
            return false;
        }
        let (code, kind) = action.encode();
        self.bytes[slot] = code;
        self.bytes[SLOTS + slot] = kind;
        true
    }

    pub fn changed_slots(&self, other: &Keymap) -> Vec<usize> {
        (0..SLOTS)
            .filter(|&slot| self.action(slot) != other.action(slot))
            .collect()
    }
}
