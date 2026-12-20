mod action;
mod factory;
mod keymap;
mod layout;
mod lighting;
mod recording;
mod reply;
mod request;
mod simulator;
mod usage;

pub use action::{Action, ConsumerCode, FirmwareCode, Mods, MouseButton, ProfileCycle};
pub use factory::factory_keymap;
pub use keymap::{KEYMAP_BYTES, Keymap, SLOTS};
pub use layout::{KEYS, PhysicalKey, key_by_id, key_in_slot};
pub use lighting::{Direction, Effect, Lighting, LightingRecord, MAX_LEVEL, Rgb};
pub use recording::{Recording, RecordingError};
pub use reply::{DeviceVersion, Reply, ReplyError, Timing};
pub use request::{Layer, PAYLOAD_LEN, Profile, Request};
pub use simulator::Simulator;
pub use usage::{USAGES, Usage, usage_by_code, usage_by_id};

pub const VENDOR_ID: u16 = 0x342d;
pub const PRODUCT_ID: u16 = 0xe40f;
pub const CONFIG_USAGE_PAGE: u16 = 0xff01;
pub const EVENT_USAGE_PAGE: u16 = 0xff00;
pub const REPORT_ID: u8 = 0x07;
pub const PROFILE_CHANGED_EVENT: u8 = 0xf1;
