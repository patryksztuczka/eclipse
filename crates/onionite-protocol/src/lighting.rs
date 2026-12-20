use crate::request::PAYLOAD_LEN;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Right,
    Left,
    Down,
    Up,
    Clockwise,
    CounterClockwise,
}

impl Direction {
    pub fn label(self) -> &'static str {
        match self {
            Direction::Right => "Right",
            Direction::Left => "Left",
            Direction::Down => "Down",
            Direction::Up => "Up",
            Direction::Clockwise => "Clockwise",
            Direction::CounterClockwise => "Counter-clockwise",
        }
    }
}

const LINEAR: [Direction; 4] = [Direction::Right, Direction::Left, Direction::Down, Direction::Up];
const ROTARY: [Direction; 2] = [Direction::Clockwise, Direction::CounterClockwise];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Effect(u8);

impl Effect {
    pub const WAVE: Effect = Effect(0);
    pub const COLOR_CYCLE: Effect = Effect(1);
    pub const RANDOM: Effect = Effect(2);
    pub const BREATHING: Effect = Effect(3);
    pub const FOOTPRINT: Effect = Effect(4);
    pub const SOLID: Effect = Effect(5);
    pub const SPIRAL: Effect = Effect(6);
    pub const STAR: Effect = Effect(7);
    pub const RIVER: Effect = Effect(8);
    pub const RIPPLES: Effect = Effect(9);
    pub const TRIGGER: Effect = Effect(10);
    pub const COLOR_DISCHARGE: Effect = Effect(11);
    pub const SINE_WAVE: Effect = Effect(12);
    pub const RAIN: Effect = Effect(13);
    pub const PER_KEY: Effect = Effect(14);

    pub const ALL: [Effect; 15] = [
        Self::SOLID,
        Self::BREATHING,
        Self::WAVE,
        Self::SPIRAL,
        Self::COLOR_CYCLE,
        Self::RANDOM,
        Self::STAR,
        Self::FOOTPRINT,
        Self::RIVER,
        Self::RIPPLES,
        Self::TRIGGER,
        Self::COLOR_DISCHARGE,
        Self::SINE_WAVE,
        Self::RAIN,
        Self::PER_KEY,
    ];

    const COUNT: usize = 15;

    pub fn wire(self) -> u8 {
        self.0
    }

    pub fn from_wire(wire: u8) -> Option<Effect> {
        (usize::from(wire) < Self::COUNT).then_some(Effect(wire))
    }

    pub fn label(self) -> &'static str {
        match self.0 {
            0 => "Wave",
            1 => "Color cycle",
            2 => "Random",
            3 => "Breathing",
            4 => "Footprint",
            5 => "Solid",
            6 => "Spiral",
            7 => "Star",
            8 => "River",
            9 => "Ripples",
            10 => "Trigger",
            11 => "Color discharge",
            12 => "Sine wave",
            13 => "Rain",
            _ => "Per key",
        }
    }

    pub fn reacts_to_typing(self) -> bool {
        matches!(self.0, 4 | 9 | 10 | 11)
    }

    pub fn directions(self) -> &'static [Direction] {
        match self {
            Self::WAVE => &LINEAR,
            Self::SPIRAL => &ROTARY,
            _ => &[],
        }
    }

    pub fn takes_color(self) -> bool {
        matches!(self.0, 3 | 4 | 5 | 8 | 9 | 10 | 11 | 12 | 13)
    }
}

pub const MAX_LEVEL: u8 = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lighting {
    pub effect: Effect,
    pub brightness: u8,
    pub speed: u8,
    pub direction: Option<Direction>,
    pub rainbow: bool,
    pub color: Rgb,
}

const EFFECT: usize = 8;
const BRIGHTNESS: usize = 9;
const SPEED: usize = 23;
const MULTICOLOR: usize = 37;
const LINEAR_DIRECTION: usize = 51;
const PER_KEY_SLOT: usize = 52;
const RED: usize = 58;
const GREEN: usize = 66;
const BLUE: usize = 74;
const BREATHING_FLAG: usize = 82;
const ROTARY_DIRECTION: usize = 83;
const DEBOUNCE: usize = 85;
const MULTICOLOR_ON: u8 = 8;
const SPEED_BASE: u8 = 5;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LightingRecord {
    bytes: [u8; PAYLOAD_LEN],
}

impl LightingRecord {
    pub fn from_reply(bytes: [u8; PAYLOAD_LEN]) -> Self {
        Self { bytes }
    }

    pub fn profile_number(&self) -> u8 {
        self.bytes[1]
    }

    pub fn lighting(&self) -> Lighting {
        let wire = self.bytes[EFFECT];
        let effect = Effect::from_wire(wire).unwrap_or(Effect::WAVE);
        let e = usize::from(effect.wire());
        let direction = match effect {
            Effect::WAVE => LINEAR.get(usize::from(self.bytes[LINEAR_DIRECTION])).copied(),
            Effect::SPIRAL => ROTARY.get(usize::from(self.bytes[ROTARY_DIRECTION])).copied(),
            _ => None,
        };
        Lighting {
            effect,
            brightness: self.bytes[BRIGHTNESS + e].min(MAX_LEVEL),
            speed: SPEED_BASE.saturating_sub(self.bytes[SPEED + e]).min(MAX_LEVEL),
            direction,
            rainbow: self.bytes[MULTICOLOR + e] == MULTICOLOR_ON,
            color: Rgb::new(self.bytes[RED], self.bytes[GREEN], self.bytes[BLUE]),
        }
    }

    pub fn with_lighting(&self, lighting: &Lighting, debounce: u8) -> LightingRecord {
        let mut bytes = self.bytes;
        let e = usize::from(lighting.effect.wire());
        bytes[EFFECT] = lighting.effect.wire();
        bytes[BRIGHTNESS + e] = lighting.brightness.min(MAX_LEVEL);
        bytes[SPEED + e] = SPEED_BASE - lighting.speed.min(MAX_LEVEL);
        bytes[MULTICOLOR + e] = if lighting.rainbow { MULTICOLOR_ON } else { 0 };
        match lighting.direction {
            Some(d @ (Direction::Clockwise | Direction::CounterClockwise)) => {
                bytes[ROTARY_DIRECTION] = position(&ROTARY, d);
            }
            Some(d) => bytes[LINEAR_DIRECTION] = position(&LINEAR, d),
            None => {}
        }
        if lighting.effect != Effect::PER_KEY {
            bytes[PER_KEY_SLOT] = 0;
        }
        bytes[BREATHING_FLAG] = if lighting.effect == Effect::BREATHING {
            0
        } else {
            MULTICOLOR_ON
        };
        bytes[DEBOUNCE] = debounce;
        bytes[RED] = lighting.color.r;
        bytes[GREEN] = lighting.color.g;
        bytes[BLUE] = lighting.color.b;
        LightingRecord { bytes }
    }

    pub fn write_payload(&self) -> [u8; PAYLOAD_LEN] {
        let mut payload = self.bytes;
        payload[0] = 0x02;
        payload
    }
}

fn position(directions: &[Direction], direction: Direction) -> u8 {
    directions
        .iter()
        .position(|d| *d == direction)
        .and_then(|i| u8::try_from(i).ok())
        .unwrap_or(0)
}
