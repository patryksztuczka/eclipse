use crate::keymap::Keymap;
use crate::profile_settings::ProfileSettings;
use crate::recording::Recording;
use crate::reply::Reply;
use crate::request::{Layer, Profile, Request};

#[derive(Debug, Clone)]
pub struct Simulator {
    recorded: Recording,
    active: Profile,
    settings: [ProfileSettings; 3],
    keymaps: [[Keymap; 2]; 3],
}

impl Simulator {
    pub fn from_recording(recording: &Recording) -> Option<Simulator> {
        let read = |request: Request| recording.reply(&request);
        let active = read(Request::ReadActiveProfile)?.active_profile()?;
        read(Request::ReadVersion)?;
        read(Request::ReadTiming)?;
        let settings = Profile::ALL.map(|p| read(Request::ReadSettings(p)).map(|r| r.profile_settings()));
        let keymaps =
            Profile::ALL.map(|p| Layer::ALL.map(|l| read(Request::ReadKeymap(p, l)).map(|r| r.keymap())));
        let [Some(s1), Some(s2), Some(s3)] = settings else {
            return None;
        };
        let [[Some(b1), Some(f1)], [Some(b2), Some(f2)], [Some(b3), Some(f3)]] = keymaps else {
            return None;
        };
        Some(Simulator {
            recorded: recording.clone(),
            active,
            settings: [s1, s2, s3],
            keymaps: [[b1, f1], [b2, f2], [b3, f3]],
        })
    }

    pub fn answer(&mut self, request: &Request) -> Reply {
        let recorded = || {
            self.recorded
                .reply(request)
                .unwrap_or_else(|| Reply::echo(request, request.encode()))
        };
        match request {
            Request::ReadVersion | Request::ReadTiming => recorded(),
            Request::ReadActiveProfile => recorded().with_active_profile(self.active),
            Request::ReadSettings(profile) => {
                Reply::echo(request, self.settings[profile.index()].write_payload())
            }
            Request::ReadKeymap(profile, layer) => {
                recorded().with_keymap(&self.keymaps[profile.index()][side(*layer)])
            }
            Request::SelectProfile(profile) => {
                self.active = *profile;
                Reply::echo(request, request.encode())
            }
            Request::WriteSettings(settings) => {
                if let Some(profile) = Profile::new(settings.profile_number()) {
                    self.settings[profile.index()] = (**settings).clone();
                }
                Reply::echo(request, request.encode())
            }
            Request::WriteKeymap(profile, layer, keymap) => {
                self.keymaps[profile.index()][side(*layer)] = (**keymap).clone();
                Reply::echo(request, request.encode())
            }
            Request::ReadPerKeyColours(..)
            | Request::ReadMacro(_)
            | Request::ReadRepeatModes(..)
            | Request::ReadSnapTap(_)
            | Request::WritePerKeyColours(..)
            | Request::WriteMacro(..)
            | Request::WriteRepeatModes(..)
            | Request::WriteSnapTap(..)
            | Request::WriteTiming(_) => Reply::echo(request, request.encode()),
        }
    }
}

fn side(layer: Layer) -> usize {
    match layer {
        Layer::Base => 0,
        Layer::Fn => 1,
    }
}
