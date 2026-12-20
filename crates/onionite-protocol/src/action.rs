#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Mods(u8);

impl Mods {
    pub const NONE: Mods = Mods(0);
    pub const CTRL: Mods = Mods(1);
    pub const SHIFT: Mods = Mods(2);
    pub const ALT: Mods = Mods(4);
    pub const META: Mods = Mods(8);
    const MASK: u8 = 0x0f;

    pub fn bits(self) -> u8 {
        self.0
    }

    pub fn from_bits(bits: u8) -> Self {
        Mods(bits & Self::MASK)
    }

    pub fn contains(self, other: Mods) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn with(self, other: Mods) -> Mods {
        Mods(self.0 | other.0)
    }

    pub fn without(self, other: Mods) -> Mods {
        Mods(self.0 & !other.0)
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ConsumerCode(pub u8);

impl ConsumerCode {
    pub const MEDIA_PLAYER: ConsumerCode = ConsumerCode(0);
    pub const PLAY_PAUSE: ConsumerCode = ConsumerCode(1);
    pub const MUTE: ConsumerCode = ConsumerCode(2);
    pub const VOLUME_UP: ConsumerCode = ConsumerCode(3);
    pub const VOLUME_DOWN: ConsumerCode = ConsumerCode(4);
    pub const STOP: ConsumerCode = ConsumerCode(5);
    pub const PREVIOUS: ConsumerCode = ConsumerCode(6);
    pub const NEXT: ConsumerCode = ConsumerCode(7);
    pub const BROWSER_HOME: ConsumerCode = ConsumerCode(8);
    pub const MY_COMPUTER: ConsumerCode = ConsumerCode(15);
    pub const CALCULATOR: ConsumerCode = ConsumerCode(16);
    pub const EMAIL: ConsumerCode = ConsumerCode(17);

    pub const KNOWN: [ConsumerCode; 12] = [
        Self::PLAY_PAUSE,
        Self::NEXT,
        Self::PREVIOUS,
        Self::STOP,
        Self::MUTE,
        Self::VOLUME_UP,
        Self::VOLUME_DOWN,
        Self::MEDIA_PLAYER,
        Self::BROWSER_HOME,
        Self::MY_COMPUTER,
        Self::CALCULATOR,
        Self::EMAIL,
    ];

    pub fn label(self) -> Option<&'static str> {
        Some(match self.0 {
            0 => "Media player",
            1 => "Play / pause",
            2 => "Mute",
            3 => "Volume up",
            4 => "Volume down",
            5 => "Stop",
            6 => "Previous track",
            7 => "Next track",
            8 => "Browser home",
            15 => "My computer",
            16 => "Calculator",
            17 => "Email",
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MouseButton(pub u8);

impl MouseButton {
    pub const KNOWN: [MouseButton; 7] = [
        MouseButton(1),
        MouseButton(2),
        MouseButton(3),
        MouseButton(4),
        MouseButton(5),
        MouseButton(6),
        MouseButton(7),
    ];

    pub fn label(self) -> Option<&'static str> {
        Some(match self.0 {
            1 => "Left click",
            2 => "Right click",
            3 => "Middle click",
            4 => "Back",
            5 => "Forward",
            6 => "Scroll up",
            7 => "Scroll down",
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProfileCycle(pub u8);

impl ProfileCycle {
    pub const NEXT: ProfileCycle = ProfileCycle(0);
    pub const PREVIOUS: ProfileCycle = ProfileCycle(4);

    pub fn label(self) -> Option<&'static str> {
        Some(match self.0 {
            0 => "Next profile",
            4 => "Previous profile",
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct FirmwareCode(pub u8);

impl FirmwareCode {
    pub const FN: FirmwareCode = FirmwareCode(0);
    pub const WINDOWS_MODE: FirmwareCode = FirmwareCode(23);
    pub const MAC_MODE: FirmwareCode = FirmwareCode(24);

    pub fn label(self) -> Option<&'static str> {
        Some(match self.0 {
            0 => "Fn",
            23 => "Windows mode",
            24 => "Mac mode",
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Disabled,
    Key(u8),
    Combo { mods: Mods, usage: u8 },
    Consumer(ConsumerCode),
    Mouse(MouseButton),
    ProfileCycle(ProfileCycle),
    Macro(u8),
    Firmware(FirmwareCode),
    Raw { kind: u8, code: u8 },
}

const KIND_DISABLED: u8 = 0;
const KIND_KEY: u8 = 1;
const KIND_CONSUMER: u8 = 3;
const KIND_MACRO: u8 = 5;
const KIND_FIRMWARE: u8 = 6;
const KIND_PROFILE_CYCLE: u8 = 8;
const KIND_MOUSE: u8 = 9;
const KIND_COMBO: u8 = 0xe0;

impl Action {
    pub fn decode(code: u8, kind: u8) -> Action {
        match kind {
            KIND_DISABLED => Action::Disabled,
            KIND_KEY => Action::Key(code),
            KIND_CONSUMER => Action::Consumer(ConsumerCode(code)),
            KIND_MACRO => Action::Macro(code),
            KIND_FIRMWARE => Action::Firmware(FirmwareCode(code)),
            KIND_PROFILE_CYCLE => Action::ProfileCycle(ProfileCycle(code)),
            KIND_MOUSE => Action::Mouse(MouseButton(code)),
            k if k & 0xf0 == KIND_COMBO => Action::Combo {
                mods: Mods::from_bits(k),
                usage: code,
            },
            kind => Action::Raw { kind, code },
        }
    }

    pub fn encode(self) -> (u8, u8) {
        match self {
            Action::Disabled => (0, KIND_DISABLED),
            Action::Key(usage) => (usage, KIND_KEY),
            Action::Combo { mods, usage } => (usage, KIND_COMBO | mods.bits()),
            Action::Consumer(c) => (c.0, KIND_CONSUMER),
            Action::Mouse(b) => (b.0, KIND_MOUSE),
            Action::ProfileCycle(p) => (p.0, KIND_PROFILE_CYCLE),
            Action::Macro(id) => (id, KIND_MACRO),
            Action::Firmware(f) => (f.0, KIND_FIRMWARE),
            Action::Raw { kind, code } => (code, kind),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_survives_a_round_trip() {
        for kind in 0..=255u8 {
            for code in [0u8, 1, 4, 23, 0xe6] {
                if kind == 0 && code != 0 {
                    continue;
                }
                let action = Action::decode(code, kind);
                assert_eq!(action.encode(), (code, kind), "{action:?}");
            }
        }
    }

    #[test]
    fn a_combo_carries_left_hand_modifiers() {
        let action = Action::decode(0x06, 0xe0 | 1 | 2);
        assert_eq!(
            action,
            Action::Combo {
                mods: Mods::CTRL.with(Mods::SHIFT),
                usage: 0x06
            }
        );
    }
}
