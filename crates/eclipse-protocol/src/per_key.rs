use crate::keymap::SLOTS;
use crate::lighting::Rgb;
use crate::request::{PAYLOAD_LEN, Profile};

const READ: u8 = 0x8a;
const WRITE: u8 = 0x0a;
const DATA_START: usize = 7;
const CHUNK_BYTES: usize = 2 * SLOTS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ColourSlot(u8);

impl ColourSlot {
    pub const ALL: [ColourSlot; 5] = [
        ColourSlot(1),
        ColourSlot(2),
        ColourSlot(3),
        ColourSlot(4),
        ColourSlot(5),
    ];

    pub fn new(number: u8) -> Option<Self> {
        (1..=5).contains(&number).then_some(Self(number))
    }

    pub fn number(self) -> u8 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PerKeyChunk {
    First,
    Second,
}

impl PerKeyChunk {
    pub const ALL: [PerKeyChunk; 2] = [PerKeyChunk::First, PerKeyChunk::Second];

    fn wire(self) -> u8 {
        match self {
            PerKeyChunk::First => 1,
            PerKeyChunk::Second => 2,
        }
    }

    pub(crate) fn index(self) -> usize {
        usize::from(self.wire() - 1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PerKeyColours {
    colours: [Rgb; SLOTS],
}

impl PerKeyColours {
    pub fn new(colours: [Rgb; SLOTS]) -> Self {
        Self { colours }
    }

    pub fn colour(&self, slot: usize) -> Option<Rgb> {
        self.colours.get(slot).copied()
    }

    pub fn set(&mut self, slot: usize, colour: Rgb) -> bool {
        match self.colours.get_mut(slot) {
            Some(entry) => {
                *entry = colour;
                true
            }
            None => false,
        }
    }

    pub fn read_payload(profile: Profile, slot: ColourSlot, chunk: PerKeyChunk) -> [u8; PAYLOAD_LEN] {
        header(READ, profile, slot, chunk)
    }

    pub fn write_payloads(&self, profile: Profile, slot: ColourSlot) -> [[u8; PAYLOAD_LEN]; 2] {
        let mut first = header(WRITE, profile, slot, PerKeyChunk::First);
        let mut second = header(WRITE, profile, slot, PerKeyChunk::Second);
        for (i, colour) in self.colours.iter().enumerate() {
            first[DATA_START + i] = colour.r;
            first[DATA_START + SLOTS + i] = colour.g;
            second[DATA_START + i] = colour.b;
        }
        [first, second]
    }

    pub fn from_replies(first: &[u8; PAYLOAD_LEN], second: &[u8; PAYLOAD_LEN]) -> PerKeyColours {
        let colours = std::array::from_fn(|i| {
            Rgb::new(
                first[DATA_START + i],
                first[DATA_START + SLOTS + i],
                second[DATA_START + i],
            )
        });
        PerKeyColours { colours }
    }
}

impl Default for PerKeyColours {
    fn default() -> Self {
        Self::new([Rgb::new(0, 0, 0); SLOTS])
    }
}

fn header(command: u8, profile: Profile, slot: ColourSlot, chunk: PerKeyChunk) -> [u8; PAYLOAD_LEN] {
    let mut payload = [0u8; PAYLOAD_LEN];
    payload[0] = command;
    payload[1] = profile.number();
    payload[2] = slot.number();
    payload[3] = chunk.wire();
    payload
}

const _: () = assert!(DATA_START + CHUNK_BYTES <= PAYLOAD_LEN);
