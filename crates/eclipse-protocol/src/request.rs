use crate::keymap::{KEYMAP_BYTES, Keymap};
use crate::macros::{Macro, MacroId, RepeatModes};
use crate::per_key::{ColourSlot, PerKeyChunk, PerKeyColours};
use crate::profile_settings::ProfileSettings;
use crate::reply::{KEYMAP_START, Timing};
use crate::snap_tap::SnapTap;

pub const PAYLOAD_LEN: usize = 255;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Profile(u8);

impl Profile {
    pub const ALL: [Profile; 3] = [Profile(1), Profile(2), Profile(3)];

    pub fn new(number: u8) -> Option<Self> {
        (1..=3).contains(&number).then_some(Self(number))
    }

    pub fn from_index(index: u8) -> Option<Self> {
        Self::new(index.checked_add(1)?)
    }

    pub fn number(self) -> u8 {
        self.0
    }

    pub fn index(self) -> usize {
        usize::from(self.0 - 1)
    }

    pub(crate) fn index_byte(self) -> u8 {
        self.0 - 1
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Layer {
    Base,
    Fn,
}

impl Layer {
    pub const ALL: [Layer; 2] = [Layer::Base, Layer::Fn];

    fn wire(self) -> u8 {
        match self {
            Layer::Base => 1,
            Layer::Fn => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    ReadActiveProfile,
    ReadVersion,
    ReadTiming,
    ReadSettings(Profile),
    ReadKeymap(Profile, Layer),
    ReadPerKeyColours(Profile, ColourSlot, PerKeyChunk),
    ReadMacro(MacroId),
    ReadRepeatModes(Profile, Layer),
    ReadSnapTap(Profile),
    SelectProfile(Profile),
    WriteSettings(Box<ProfileSettings>),
    WriteKeymap(Profile, Layer, Box<Keymap>),
    WritePerKeyColours(Profile, ColourSlot, PerKeyChunk, Box<PerKeyColours>),
    WriteMacro(MacroId, Macro),
    WriteRepeatModes(Profile, Layer, Box<RepeatModes>),
    WriteSnapTap(Profile, SnapTap),
    WriteTiming(Timing),
}

impl Request {
    pub fn command(&self) -> u8 {
        match self {
            Request::ReadActiveProfile => 0x81,
            Request::ReadSettings(_) => 0x82,
            Request::ReadKeymap(..) => 0x83,
            Request::ReadRepeatModes(..) => 0x84,
            Request::ReadMacro(_) => 0x85,
            Request::ReadVersion => 0x88,
            Request::ReadSnapTap(_) => 0x89,
            Request::ReadPerKeyColours(..) => 0x8a,
            Request::ReadTiming => 0x8b,
            Request::SelectProfile(_) => 0x01,
            Request::WriteSettings(_) => 0x02,
            Request::WriteKeymap(..) => 0x03,
            Request::WriteRepeatModes(..) => 0x04,
            Request::WriteMacro(..) => 0x05,
            Request::WriteSnapTap(..) => 0x09,
            Request::WritePerKeyColours(..) => 0x0a,
            Request::WriteTiming(_) => 0x0b,
        }
    }

    pub fn checked(&self) -> bool {
        match self {
            Request::ReadActiveProfile
            | Request::ReadVersion
            | Request::ReadTiming
            | Request::ReadSettings(_)
            | Request::ReadKeymap(..)
            | Request::SelectProfile(_)
            | Request::WriteSettings(_)
            | Request::WriteKeymap(..) => true,
            Request::ReadPerKeyColours(..)
            | Request::ReadMacro(_)
            | Request::ReadRepeatModes(..)
            | Request::ReadSnapTap(_)
            | Request::WritePerKeyColours(..)
            | Request::WriteMacro(..)
            | Request::WriteRepeatModes(..)
            | Request::WriteSnapTap(..)
            | Request::WriteTiming(_) => false,
        }
    }

    pub fn writes(&self) -> bool {
        self.command() < 0x80
    }

    pub fn encode(&self) -> [u8; PAYLOAD_LEN] {
        let mut payload = [0u8; PAYLOAD_LEN];
        payload[0] = self.command();
        match self {
            Request::ReadActiveProfile | Request::ReadVersion | Request::ReadTiming => {}
            Request::ReadSettings(profile) | Request::SelectProfile(profile) => {
                payload[1] = profile.number();
            }
            Request::ReadKeymap(profile, layer) => {
                payload[1] = profile.number();
                payload[2] = layer.wire();
            }
            Request::WriteSettings(settings) => {
                payload = settings.write_payload();
            }
            Request::WriteKeymap(profile, layer, keymap) => {
                payload[1] = profile.number();
                payload[2] = layer.wire();
                payload[KEYMAP_START..KEYMAP_START + KEYMAP_BYTES].copy_from_slice(keymap.as_bytes());
            }
            Request::ReadPerKeyColours(profile, slot, chunk) => {
                payload = PerKeyColours::read_payload(*profile, *slot, *chunk);
            }
            Request::WritePerKeyColours(profile, slot, chunk, colours) => {
                payload = colours.write_payloads(*profile, *slot)[chunk.index()];
            }
            Request::ReadMacro(id) => payload = Macro::read_payload(*id),
            Request::WriteMacro(id, contents) => payload = contents.write_payload(*id),
            Request::ReadRepeatModes(profile, layer) => {
                payload = RepeatModes::read_payload(*profile, *layer);
            }
            Request::WriteRepeatModes(profile, layer, modes) => {
                payload = modes.write_payload(*profile, *layer);
            }
            Request::ReadSnapTap(profile) => payload = SnapTap::read_payload(*profile),
            Request::WriteSnapTap(profile, snap_tap) => payload = snap_tap.write_payload(*profile),
            Request::WriteTiming(timing) => payload = timing.write_payload(),
        }
        payload
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiles_are_numbered_one_to_three() {
        assert_eq!(Profile::new(0), None);
        assert_eq!(Profile::new(4), None);
        assert_eq!(Profile::from_index(2).map(Profile::number), Some(3));
        assert_eq!(Profile::from_index(255), None);
    }

    #[test]
    fn selecting_a_profile_never_sends_the_factory_reset() {
        for profile in Profile::ALL {
            let payload = Request::SelectProfile(profile).encode();
            assert_eq!(payload[0], 0x01);
            assert!((1..=3).contains(&payload[1]), "0x01 0xff resets the keyboard");
        }
    }

    #[test]
    fn a_keymap_read_names_the_profile_and_layer() {
        let payload = Request::ReadKeymap(Profile(2), Layer::Fn).encode();
        assert_eq!(&payload[..4], &[0x83, 2, 2, 0]);
        assert!(payload[4..].iter().all(|b| *b == 0));
    }
}
