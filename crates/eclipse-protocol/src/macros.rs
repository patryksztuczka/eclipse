use std::fmt;

use crate::action::MouseButton;
use crate::keymap::SLOTS;
use crate::request::{Layer, PAYLOAD_LEN, Profile};
use crate::usage::{Usage, usage_by_code};

pub const MAX_MACROS: u8 = 10;
pub const MAX_MACRO_EVENTS: usize = 80;
pub const MAX_DELAY_MS: u16 = 0x7fff;

const READ_MACRO: u8 = 0x85;
const WRITE_MACRO: u8 = 0x05;
const READ_REPEAT_MODES: u8 = 0x84;
const WRITE_REPEAT_MODES: u8 = 0x04;
const DATA_START: usize = 7;
const EVENT_BYTES: usize = 3;
const KEY_DOWN: u8 = 0x80;

const MOUSE_CODES: [(MouseButton, u8); 7] = [
    (MouseButton(1), 183),
    (MouseButton(2), 184),
    (MouseButton(3), 185),
    (MouseButton(5), 186),
    (MouseButton(4), 187),
    (MouseButton(6), 192),
    (MouseButton(7), 193),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MacroError {
    TooManyEvents(usize),
    DelayTooLong(u16),
    MouseButtonNotInMacros(MouseButton),
    UnknownCode(u8),
    UnknownRepeatMode { slot: usize, bytes: [u8; 2] },
}

impl fmt::Display for MacroError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MacroError::TooManyEvents(count) => {
                write!(f, "a macro holds at most {MAX_MACRO_EVENTS} events, not {count}")
            }
            MacroError::DelayTooLong(ms) => {
                write!(f, "a macro delay is at most {MAX_DELAY_MS} ms, not {ms}")
            }
            MacroError::MouseButtonNotInMacros(button) => {
                write!(f, "mouse button {} cannot be played by a macro", button.0)
            }
            MacroError::UnknownCode(code) => write!(f, "the macro holds unknown code {code:#04x}"),
            MacroError::UnknownRepeatMode { slot, bytes } => {
                write!(f, "slot {slot} holds unknown repeat mode {bytes:02x?}")
            }
        }
    }
}

impl std::error::Error for MacroError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MacroId(u8);

impl MacroId {
    pub fn new(number: u8) -> Option<Self> {
        (1..=MAX_MACROS).contains(&number).then_some(Self(number))
    }

    pub fn number(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacroKey {
    Key(Usage),
    Mouse(MouseButton),
}

impl MacroKey {
    fn code(self) -> Option<u8> {
        match self {
            MacroKey::Key(usage) => Some(usage.code),
            MacroKey::Mouse(button) => MOUSE_CODES
                .iter()
                .find(|(known, _)| *known == button)
                .map(|(_, code)| *code),
        }
    }

    fn from_code(code: u8) -> Option<MacroKey> {
        if let Some(usage) = usage_by_code(code) {
            return Some(MacroKey::Key(*usage));
        }
        MOUSE_CODES
            .iter()
            .find(|(_, known)| *known == code)
            .map(|(button, _)| MacroKey::Mouse(*button))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MacroEvent {
    pub key: MacroKey,
    pub pressed: bool,
    pub delay_ms: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Macro {
    events: Vec<MacroEvent>,
}

impl Macro {
    pub fn new(events: Vec<MacroEvent>) -> Result<Macro, MacroError> {
        if events.len() > MAX_MACRO_EVENTS {
            return Err(MacroError::TooManyEvents(events.len()));
        }
        for event in &events {
            if event.delay_ms > MAX_DELAY_MS {
                return Err(MacroError::DelayTooLong(event.delay_ms));
            }
            if let MacroKey::Mouse(button) = event.key
                && event.key.code().is_none()
            {
                return Err(MacroError::MouseButtonNotInMacros(button));
            }
        }
        Ok(Macro { events })
    }

    pub fn events(&self) -> &[MacroEvent] {
        &self.events
    }

    pub fn read_payload(id: MacroId) -> [u8; PAYLOAD_LEN] {
        let mut payload = [0u8; PAYLOAD_LEN];
        payload[0] = READ_MACRO;
        payload[1] = id.number();
        payload
    }

    pub fn write_payload(&self, id: MacroId) -> [u8; PAYLOAD_LEN] {
        let mut payload = [0u8; PAYLOAD_LEN];
        payload[0] = WRITE_MACRO;
        payload[1] = id.number();
        // VENDOR: CommonKeyboardSeries.TranslateMacroData writes an event count at index 0 and then overwrites it with the first event, so events start at [7] with no count.
        let (slots, _) = payload[DATA_START..].as_chunks_mut::<EVENT_BYTES>();
        for (event, bytes) in self.events.iter().zip(slots) {
            let [high, low] = event.delay_ms.to_be_bytes();
            let flags = if event.pressed { high | KEY_DOWN } else { high };
            *bytes = [flags, low, event.key.code().unwrap_or(0)];
        }
        payload
    }

    pub fn from_reply(bytes: &[u8; PAYLOAD_LEN]) -> Result<Macro, MacroError> {
        let mut events = Vec::new();
        let (slots, _) = bytes[DATA_START..].as_chunks::<EVENT_BYTES>();
        for &[flags, low, code] in slots.iter().take(MAX_MACRO_EVENTS) {
            if code == 0 {
                break;
            }
            let key = MacroKey::from_code(code).ok_or(MacroError::UnknownCode(code))?;
            // VENDOR: CommonKeyboardSeries.getMacroData drops the delay's high byte on key-up events; it is read here for both.
            events.push(MacroEvent {
                key,
                pressed: flags & KEY_DOWN != 0,
                delay_ms: u16::from_be_bytes([flags & !KEY_DOWN, low]),
            });
        }
        Ok(Macro { events })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RepeatCount(u8);

impl RepeatCount {
    pub fn new(times: u8) -> Option<Self> {
        (times >= 2).then_some(Self(times))
    }

    pub fn times(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RepeatMode {
    Once,
    Times(RepeatCount),
    Toggle,
    WhileHeld,
}

impl RepeatMode {
    fn encode(self) -> [u8; 2] {
        match self {
            RepeatMode::Once => [0, 1],
            RepeatMode::Times(count) => [0, count.times()],
            RepeatMode::Toggle => [0, 0],
            RepeatMode::WhileHeld => [0xff, 0xff],
        }
    }

    fn decode(bytes: [u8; 2]) -> Option<RepeatMode> {
        match bytes {
            [0, 0] => Some(RepeatMode::Toggle),
            [0, 1] => Some(RepeatMode::Once),
            [0, times] => RepeatCount::new(times).map(RepeatMode::Times),
            [0xff, 0xff] => Some(RepeatMode::WhileHeld),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepeatModes {
    modes: [RepeatMode; SLOTS],
}

impl RepeatModes {
    pub fn new(modes: [RepeatMode; SLOTS]) -> Self {
        Self { modes }
    }

    pub fn mode(&self, slot: usize) -> Option<RepeatMode> {
        self.modes.get(slot).copied()
    }

    pub fn set(&mut self, slot: usize, mode: RepeatMode) -> bool {
        match self.modes.get_mut(slot) {
            Some(entry) => {
                *entry = mode;
                true
            }
            None => false,
        }
    }

    pub fn read_payload(profile: Profile, layer: Layer) -> [u8; PAYLOAD_LEN] {
        repeat_header(READ_REPEAT_MODES, profile, layer)
    }

    pub fn write_payload(&self, profile: Profile, layer: Layer) -> [u8; PAYLOAD_LEN] {
        let mut payload = repeat_header(WRITE_REPEAT_MODES, profile, layer);
        // VENDOR: CommonKeyboardSeries.SetMacroTypeToDevice lays the layers out 192 bytes apart but sends 248 bytes from a 256-byte stride, so its Base write carries Fn slots 0..27 after slot 95 and its Fn write starts at Fn slot 32; each layer here sends only its own 96 slots from [7].
        let (slots, _) = payload[DATA_START..].as_chunks_mut::<2>();
        for (mode, bytes) in self.modes.iter().zip(slots) {
            *bytes = mode.encode();
        }
        payload
    }

    pub fn from_reply(bytes: &[u8; PAYLOAD_LEN]) -> Result<RepeatModes, MacroError> {
        let mut modes = [RepeatMode::Toggle; SLOTS];
        let (slots, _) = bytes[DATA_START..].as_chunks::<2>();
        for (slot, (mode, &pair)) in modes.iter_mut().zip(slots).enumerate() {
            *mode = RepeatMode::decode(pair).ok_or(MacroError::UnknownRepeatMode { slot, bytes: pair })?;
        }
        Ok(RepeatModes { modes })
    }
}

impl Default for RepeatModes {
    fn default() -> Self {
        Self::new([RepeatMode::Once; SLOTS])
    }
}

fn repeat_header(command: u8, profile: Profile, layer: Layer) -> [u8; PAYLOAD_LEN] {
    let mut payload = [0u8; PAYLOAD_LEN];
    payload[0] = command;
    payload[1] = match layer {
        Layer::Base => 0,
        Layer::Fn => 1,
    };
    payload[2] = profile.number();
    payload
}
