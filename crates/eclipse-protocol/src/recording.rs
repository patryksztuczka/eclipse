use std::fmt;

use crate::REPORT_ID;
use crate::per_key::PerKeyChunk;
use crate::reply::{Reply, ReplyError};
use crate::request::{Layer, Profile, Request};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecordingError {
    NoName { line: usize },
    BadHex { line: usize },
    Reply { line: usize, error: ReplyError },
}

impl fmt::Display for RecordingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            RecordingError::NoName { line } => write!(f, "line {line} has no reply name"),
            RecordingError::BadHex { line } => write!(f, "line {line} is not hex"),
            RecordingError::Reply { line, error } => write!(f, "line {line}: {error}"),
        }
    }
}

impl std::error::Error for RecordingError {}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recording {
    replies: Vec<(String, Reply)>,
}

impl Recording {
    pub fn reads() -> Vec<(String, Request)> {
        let mut reads = vec![
            Request::ReadVersion,
            Request::ReadTiming,
            Request::ReadActiveProfile,
        ];
        for profile in Profile::ALL {
            reads.push(Request::ReadSettings(profile));
            reads.push(Request::ReadKeymap(profile, Layer::Base));
            reads.push(Request::ReadKeymap(profile, Layer::Fn));
        }
        reads
            .into_iter()
            .filter_map(|request| Some((name(&request)?, request)))
            .collect()
    }

    pub fn parse(text: &str) -> Result<Recording, RecordingError> {
        let mut recording = Recording::default();
        for (i, row) in text.lines().enumerate().filter(|(_, row)| !row.trim().is_empty()) {
            let line = i + 1;
            let (name, hex) = row.split_once(' ').ok_or(RecordingError::NoName { line })?;
            let report = decode_hex(hex.trim()).ok_or(RecordingError::BadHex { line })?;
            let reply = Reply::from_report(&report).map_err(|error| RecordingError::Reply { line, error })?;
            recording.push(name, reply);
        }
        Ok(recording)
    }

    pub fn get(&self, name: &str) -> Option<&Reply> {
        self.replies
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, reply)| reply)
    }

    pub fn reply(&self, request: &Request) -> Option<Reply> {
        self.get(&name(request)?)?.clone().answering(request).ok()
    }

    pub fn push(&mut self, name: impl Into<String>, reply: Reply) {
        self.replies.push((name.into(), reply));
    }

    pub fn to_text(&self) -> String {
        let mut text = String::new();
        for (name, reply) in &self.replies {
            text.push_str(name);
            text.push(' ');
            text.push_str(&format!("{REPORT_ID:02x}"));
            text.extend(reply.as_bytes().iter().map(|byte| format!("{byte:02x}")));
            text.push('\n');
        }
        text
    }
}

fn name(read: &Request) -> Option<String> {
    let name = match read {
        Request::ReadVersion => "ver".to_owned(),
        Request::ReadTiming => "time".to_owned(),
        Request::ReadActiveProfile => "cur".to_owned(),
        Request::ReadSettings(profile) => format!("p{}", profile.number()),
        Request::ReadKeymap(profile, layer) => {
            let layer = match layer {
                Layer::Base => 1,
                Layer::Fn => 2,
            };
            format!("p{}k{layer}", profile.number())
        }
        Request::ReadPerKeyColours(profile, slot, chunk) => {
            let chunk = match chunk {
                PerKeyChunk::First => 1,
                PerKeyChunk::Second => 2,
            };
            format!("p{}c{}x{chunk}", profile.number(), slot.number())
        }
        Request::ReadRepeatModes(profile, layer) => {
            let layer = match layer {
                Layer::Base => 0,
                Layer::Fn => 1,
            };
            format!("p{}r{layer}", profile.number())
        }
        Request::ReadMacro(id) => format!("m{}", id.number()),
        Request::ReadSnapTap(profile) => format!("p{}snap", profile.number()),
        Request::SelectProfile(_)
        | Request::WriteSettings(_)
        | Request::WriteKeymap(..)
        | Request::WritePerKeyColours(..)
        | Request::WriteMacro(..)
        | Request::WriteRepeatModes(..)
        | Request::WriteSnapTap(..)
        | Request::WriteTiming(_) => return None,
    };
    Some(name)
}

fn decode_hex(hex: &str) -> Option<Vec<u8>> {
    if !hex.len().is_multiple_of(2) {
        return None;
    }
    (0..hex.len())
        .step_by(2)
        .map(|i| {
            hex.get(i..i + 2)
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
        })
        .collect()
}
