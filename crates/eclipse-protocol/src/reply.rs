use std::fmt;

use crate::REPORT_ID;
use crate::keymap::{KEYMAP_BYTES, Keymap};
use crate::macros::{Macro, MacroError, RepeatModes};
use crate::per_key::PerKeyColours;
use crate::profile_settings::ProfileSettings;
use crate::request::{PAYLOAD_LEN, Profile, Request};
use crate::snap_tap::{SnapTap, SnapTapError};

pub(crate) const KEYMAP_START: usize = 7;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ReplyError {
    TooShort(usize),
    WrongReportId(u8),
    WrongEcho { expected: u8, got: u8 },
    WrongTarget { expected: Vec<u8>, got: Vec<u8> },
}

impl fmt::Display for ReplyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReplyError::TooShort(len) => write!(f, "the keyboard answered with {len} bytes"),
            ReplyError::WrongReportId(id) => write!(f, "the keyboard answered on report {id:#04x}"),
            ReplyError::WrongEcho { expected, got } => {
                write!(
                    f,
                    "the keyboard answered command {got:#04x} instead of {expected:#04x}"
                )
            }
            ReplyError::WrongTarget { expected, got } => {
                write!(f, "the keyboard answered for {got:?} instead of {expected:?}")
            }
        }
    }
}

impl std::error::Error for ReplyError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceVersion {
    pub vendor_id: u16,
    pub product_id: u16,
    pub firmware: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timing {
    pub sleep_minutes: u8,
    pub debounce_ms: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reply {
    bytes: [u8; PAYLOAD_LEN],
}

impl Reply {
    pub fn from_report(report: &[u8]) -> Result<Reply, ReplyError> {
        let Some((&id, rest)) = report.split_first() else {
            return Err(ReplyError::TooShort(0));
        };
        if id != REPORT_ID {
            return Err(ReplyError::WrongReportId(id));
        }
        let bytes: [u8; PAYLOAD_LEN] = rest
            .get(..PAYLOAD_LEN)
            .and_then(|b| b.try_into().ok())
            .ok_or(ReplyError::TooShort(report.len()))?;
        Ok(Reply { bytes })
    }

    pub(crate) fn echo(request: &Request, mut bytes: [u8; PAYLOAD_LEN]) -> Reply {
        bytes[0] = request.command();
        Reply { bytes }
    }

    pub fn answering(self, request: &Request) -> Result<Reply, ReplyError> {
        let expected = request.command();
        if self.bytes[0] != expected {
            return Err(ReplyError::WrongEcho {
                expected,
                got: self.bytes[0],
            });
        }
        let target = 1..=echoed_target(request);
        let sent = request.encode();
        if self.bytes[target.clone()] != sent[target.clone()] {
            return Err(ReplyError::WrongTarget {
                expected: sent[target.clone()].to_vec(),
                got: self.bytes[target].to_vec(),
            });
        }
        Ok(self)
    }

    pub fn as_bytes(&self) -> &[u8; PAYLOAD_LEN] {
        &self.bytes
    }

    pub fn active_profile(&self) -> Option<Profile> {
        Profile::from_index(self.bytes[1])
    }

    pub fn keymap(&self) -> Keymap {
        let mut bytes = [0u8; KEYMAP_BYTES];
        bytes.copy_from_slice(&self.bytes[KEYMAP_START..KEYMAP_START + KEYMAP_BYTES]);
        Keymap::from_bytes(bytes)
    }

    pub(crate) fn with_keymap(&self, keymap: &Keymap) -> Reply {
        let mut bytes = self.bytes;
        bytes[KEYMAP_START..KEYMAP_START + KEYMAP_BYTES].copy_from_slice(keymap.as_bytes());
        Reply { bytes }
    }

    pub(crate) fn with_active_profile(&self, profile: Profile) -> Reply {
        let mut bytes = self.bytes;
        bytes[1] = profile.index_byte();
        Reply { bytes }
    }

    pub(crate) fn with_timing(&self, timing: Timing) -> Reply {
        let mut bytes = self.bytes;
        bytes[1] = timing.sleep_minutes;
        bytes[2] = timing.debounce_ms;
        Reply { bytes }
    }

    pub fn profile_settings(&self) -> ProfileSettings {
        ProfileSettings::from_reply(self.bytes)
    }

    pub fn version(&self) -> DeviceVersion {
        let word = |i: usize| u16::from_be_bytes([self.bytes[i], self.bytes[i + 1]]);
        DeviceVersion {
            vendor_id: word(9),
            product_id: word(11),
            firmware: word(13),
        }
    }

    pub fn timing(&self) -> Timing {
        Timing {
            sleep_minutes: self.bytes[1],
            debounce_ms: self.bytes[2],
        }
    }

    pub fn per_key_colours(first: &Reply, second: &Reply) -> PerKeyColours {
        PerKeyColours::from_replies(&first.bytes, &second.bytes)
    }

    pub fn macro_contents(&self) -> Result<Macro, MacroError> {
        Macro::from_reply(&self.bytes)
    }

    pub fn repeat_modes(&self) -> Result<RepeatModes, MacroError> {
        RepeatModes::from_reply(&self.bytes)
    }

    pub fn snap_tap(&self) -> Result<SnapTap, SnapTapError> {
        SnapTap::from_reply(&self.bytes)
    }
}

fn echoed_target(request: &Request) -> usize {
    match request {
        Request::ReadPerKeyColours(..) => 3,
        Request::ReadKeymap(..) | Request::WriteKeymap(..) | Request::ReadRepeatModes(..) => 2,
        Request::ReadSettings(_) | Request::ReadMacro(_) => 1,
        Request::ReadActiveProfile
        | Request::ReadVersion
        | Request::ReadTiming
        | Request::ReadSnapTap(_)
        | Request::SelectProfile(_)
        | Request::WriteSettings(_)
        | Request::WritePerKeyColours(..)
        | Request::WriteMacro(..)
        | Request::WriteRepeatModes(..)
        | Request::WriteSnapTap(..)
        | Request::WriteTiming(_) => 0,
    }
}
