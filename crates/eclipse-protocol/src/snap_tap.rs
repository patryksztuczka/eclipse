use std::fmt;

use crate::request::{PAYLOAD_LEN, Profile};
use crate::usage::{Usage, usage_by_code};

pub const MAX_SNAP_TAP_PAIRS: usize = 40;

const READ: u8 = 0x89;
const WRITE: u8 = 0x09;
const ENABLED: usize = 2;
const WRITE_PAIRS: usize = 7;
const REPLY_ENABLED: usize = 7;
const REPLY_PAIRS: usize = 8;
const PAIR_BYTES: usize = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SnapTapError {
    TooManyPairs(usize),
    UnknownUsage(u8),
}

impl fmt::Display for SnapTapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SnapTapError::TooManyPairs(count) => {
                write!(
                    f,
                    "snap tap holds at most {MAX_SNAP_TAP_PAIRS} pairs, not {count}"
                )
            }
            SnapTapError::UnknownUsage(code) => write!(f, "snap tap names unknown key {code:#04x}"),
        }
    }
}

impl std::error::Error for SnapTapError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapTapPair {
    pub kind: u8,
    pub first: Usage,
    pub second: Usage,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnapTap {
    enabled: bool,
    pairs: Vec<SnapTapPair>,
}

impl SnapTap {
    pub fn new(enabled: bool, pairs: Vec<SnapTapPair>) -> Result<SnapTap, SnapTapError> {
        if pairs.len() > MAX_SNAP_TAP_PAIRS {
            return Err(SnapTapError::TooManyPairs(pairs.len()));
        }
        Ok(SnapTap { enabled, pairs })
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn pairs(&self) -> &[SnapTapPair] {
        &self.pairs
    }

    pub fn read_payload(profile: Profile) -> [u8; PAYLOAD_LEN] {
        let mut payload = [0u8; PAYLOAD_LEN];
        payload[0] = READ;
        payload[1] = profile.number();
        payload
    }

    pub fn write_payload(&self, profile: Profile) -> [u8; PAYLOAD_LEN] {
        let mut payload = [0u8; PAYLOAD_LEN];
        payload[0] = WRITE;
        payload[1] = profile.number();
        payload[ENABLED] = u8::from(self.enabled);
        let (slots, _) = payload[WRITE_PAIRS..].as_chunks_mut::<PAIR_BYTES>();
        for (pair, bytes) in self.pairs.iter().zip(slots) {
            *bytes = [pair.kind, pair.first.code, pair.second.code];
        }
        payload
    }

    pub(crate) fn reply_payload(&self) -> [u8; PAYLOAD_LEN] {
        let mut payload = [0u8; PAYLOAD_LEN];
        payload[0] = READ;
        payload[REPLY_ENABLED] = u8::from(self.enabled);
        let (slots, _) = payload[REPLY_PAIRS..].as_chunks_mut::<PAIR_BYTES>();
        for (pair, bytes) in self.pairs.iter().zip(slots) {
            *bytes = [pair.kind, pair.first.code, pair.second.code];
        }
        payload
    }

    pub fn from_reply(bytes: &[u8; PAYLOAD_LEN]) -> Result<SnapTap, SnapTapError> {
        let mut pairs = Vec::new();
        let (slots, _) = bytes[REPLY_PAIRS..].as_chunks::<PAIR_BYTES>();
        for &[kind, first, second] in slots.iter().take(MAX_SNAP_TAP_PAIRS) {
            if first == 0 {
                break;
            }
            pairs.push(SnapTapPair {
                kind,
                first: usage(first)?,
                second: usage(second)?,
            });
        }
        Ok(SnapTap {
            enabled: bytes[REPLY_ENABLED] != 0,
            pairs,
        })
    }
}

fn usage(code: u8) -> Result<Usage, SnapTapError> {
    usage_by_code(code)
        .copied()
        .ok_or(SnapTapError::UnknownUsage(code))
}
