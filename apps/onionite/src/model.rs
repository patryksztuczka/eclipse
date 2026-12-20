use std::sync::{Arc, Mutex};

use onionite_protocol::{
    Action, Keymap, Layer, LightingRecord, Profile, Recording, Request, Timing, factory_keymap,
};
use rune::{AppHandle, Tray};

use crate::device::{Event, Worker};
use crate::settings::Settings;
use crate::tester::Tester;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Link {
    Searching,
    Connected,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileState {
    pub base: Keymap,
    pub fn_layer: Keymap,
    pub lighting: LightingRecord,
}

impl ProfileState {
    pub fn keymap(&self, layer: Layer) -> &Keymap {
        match layer {
            Layer::Base => &self.base,
            Layer::Fn => &self.fn_layer,
        }
    }

    pub fn keymap_mut(&mut self, layer: Layer) -> &mut Keymap {
        match layer {
            Layer::Base => &mut self.base,
            Layer::Fn => &mut self.fn_layer,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub firmware: u16,
    pub timing: Timing,
    pub active: Option<Profile>,
    pub profiles: [ProfileState; 3],
}

impl Snapshot {
    pub fn from_recording(recording: &Recording) -> Option<Snapshot> {
        let read = |request: Request| recording.reply(&request);
        let profiles = Profile::ALL.map(|profile| {
            Some(ProfileState {
                base: read(Request::ReadKeymap(profile, Layer::Base))?.keymap(),
                fn_layer: read(Request::ReadKeymap(profile, Layer::Fn))?.keymap(),
                lighting: read(Request::ReadLighting(profile))?.lighting_record(),
            })
        });
        let [Some(p1), Some(p2), Some(p3)] = profiles else {
            return None;
        };
        Some(Snapshot {
            firmware: read(Request::ReadVersion)?.version().firmware,
            timing: read(Request::ReadTiming)?.timing(),
            active: read(Request::ReadActiveProfile)?.active_profile(),
            profiles: [p1, p2, p3],
        })
    }

    pub fn profile(&self, profile: Profile) -> &ProfileState {
        &self.profiles[profile.index()]
    }

    pub fn profile_mut(&mut self, profile: Profile) -> &mut ProfileState {
        &mut self.profiles[profile.index()]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Keys,
    Lighting,
    Profiles,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Group {
    Letters,
    Modifiers,
    Navigation,
    Function,
    Media,
    Mouse,
    Special,
}

impl Group {
    pub const ALL: [Group; 7] = [
        Group::Modifiers,
        Group::Letters,
        Group::Navigation,
        Group::Function,
        Group::Media,
        Group::Mouse,
        Group::Special,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Group::Letters => "Letters & symbols",
            Group::Modifiers => "Modifiers",
            Group::Navigation => "Navigation",
            Group::Function => "F-keys",
            Group::Media => "Media",
            Group::Mouse => "Mouse",
            Group::Special => "Special",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Saving {
    Idle,
    Writing,
    Saved,
    Failed(String),
}

pub struct State {
    pub link: Link,
    pub snapshot: Option<Snapshot>,
    pub tab: Tab,
    pub editing: Profile,
    pub layer: Layer,
    pub selected: Option<usize>,
    pub group: Group,
    pub saving: Saving,
    pub notice: Option<String>,
    pub tester: Tester,
    pub settings: Settings,
    pub worker: Option<Worker>,
    pub app: Option<AppHandle<State>>,
    pub tray: Arc<Mutex<Option<Tray>>>,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State")
            .field("link", &self.link)
            .field("tab", &self.tab)
            .field("editing", &self.editing)
            .field("layer", &self.layer)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

pub const FIRST_PROFILE: Profile = Profile::ALL[0];

impl State {
    pub fn new(settings: Settings) -> Self {
        State {
            link: Link::Searching,
            snapshot: None,
            tab: Tab::Keys,
            editing: FIRST_PROFILE,
            layer: Layer::Base,
            selected: None,
            group: Group::Modifiers,
            saving: Saving::Idle,
            notice: None,
            tester: Tester::default(),
            settings,
            worker: None,
            app: None,
            tray: Arc::new(Mutex::new(None)),
        }
    }

    pub fn keymap(&self) -> Option<&Keymap> {
        self.snapshot
            .as_ref()
            .map(|s| s.profile(self.editing).keymap(self.layer))
    }

    pub fn action(&self, slot: usize) -> Option<Action> {
        self.keymap().and_then(|k| k.action(slot))
    }

    pub fn factory_action(&self, slot: usize) -> Option<Action> {
        self.keymap()
            .and_then(|k| factory_keymap(self.layer, k).action(slot))
    }

    pub fn is_changed(&self, slot: usize) -> bool {
        self.action(slot) != self.factory_action(slot)
    }

    pub fn assign(&mut self, slot: usize, action: Action) {
        let (editing, layer) = (self.editing, self.layer);
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        let keymap = snapshot.profile_mut(editing).keymap_mut(layer);
        if keymap.action(slot) == Some(action) || !keymap.set(slot, action) {
            return;
        }
        let keymap = keymap.clone();
        self.write_keymap(editing, layer, keymap);
    }

    pub fn replace_keymap(&mut self, profile: Profile, layer: Layer, keymap: Keymap) {
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        *snapshot.profile_mut(profile).keymap_mut(layer) = keymap.clone();
        self.write_keymap(profile, layer, keymap);
    }

    fn write_keymap(&mut self, profile: Profile, layer: Layer, keymap: Keymap) {
        if let Some(worker) = &self.worker {
            self.saving = Saving::Writing;
            worker.write_keymap(profile, layer, keymap);
        }
    }

    pub fn write_lighting(&mut self, profile: Profile, record: LightingRecord) {
        let Some(snapshot) = self.snapshot.as_mut() else {
            return;
        };
        snapshot.profile_mut(profile).lighting = record.clone();
        if let Some(worker) = &self.worker {
            self.saving = Saving::Writing;
            worker.write_lighting(profile, record);
        }
    }

    pub fn select_profile(&mut self, profile: Profile) {
        if let Some(worker) = &self.worker {
            worker.select(profile);
        }
    }

    pub fn apply(&mut self, event: Event) {
        match event {
            Event::Searching => {
                self.link = Link::Searching;
                self.snapshot = None;
            }
            Event::Unavailable(reason) => self.link = Link::Failed(reason),
            Event::Connected(snapshot) => {
                self.link = Link::Connected;
                self.snapshot = Some(*snapshot);
            }
            Event::Unreadable(_) | Event::Lost(_) | Event::BackupFailed(_) => {}
            Event::ActiveProfile(active) => {
                if let Some(snapshot) = self.snapshot.as_mut() {
                    snapshot.active = active;
                }
            }
            Event::KeymapStored {
                profile,
                layer,
                keymap,
                verified,
            } => {
                if let Some(snapshot) = self.snapshot.as_mut() {
                    *snapshot.profile_mut(profile).keymap_mut(layer) = keymap;
                }
                self.saving = if verified {
                    Saving::Saved
                } else {
                    Saving::Failed("the keyboard kept a different keymap".into())
                };
            }
            Event::LightingStored { profile, record } => {
                if let Some(snapshot) = self.snapshot.as_mut() {
                    snapshot.profile_mut(profile).lighting = record;
                }
                self.saving = Saving::Saved;
            }
        }
    }

    pub fn active(&self) -> Option<Profile> {
        self.snapshot.as_ref().and_then(|s| s.active)
    }
}
