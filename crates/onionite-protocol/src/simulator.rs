use crate::keymap::Keymap;
use crate::lighting::LightingRecord;
use crate::recording::Recording;
use crate::reply::Reply;
use crate::request::{Layer, Profile, Request};

#[derive(Debug, Clone)]
pub struct Simulator {
    recorded: Recording,
    active: Profile,
    lighting: [LightingRecord; 3],
    keymaps: [[Keymap; 2]; 3],
}

impl Simulator {
    pub fn from_recording(recording: &Recording) -> Option<Simulator> {
        let read = |request: Request| recording.reply(&request);
        let active = read(Request::ReadActiveProfile)?.active_profile()?;
        read(Request::ReadVersion)?;
        read(Request::ReadTiming)?;
        let lighting = Profile::ALL.map(|p| read(Request::ReadLighting(p)).map(|r| r.lighting_record()));
        let keymaps =
            Profile::ALL.map(|p| Layer::ALL.map(|l| read(Request::ReadKeymap(p, l)).map(|r| r.keymap())));
        let [Some(l1), Some(l2), Some(l3)] = lighting else {
            return None;
        };
        let [[Some(b1), Some(f1)], [Some(b2), Some(f2)], [Some(b3), Some(f3)]] = keymaps else {
            return None;
        };
        Some(Simulator {
            recorded: recording.clone(),
            active,
            lighting: [l1, l2, l3],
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
            Request::ReadLighting(profile) => {
                Reply::echo(request, self.lighting[profile.index()].write_payload())
            }
            Request::ReadKeymap(profile, layer) => {
                recorded().with_keymap(&self.keymaps[profile.index()][side(*layer)])
            }
            Request::SelectProfile(profile) => {
                self.active = *profile;
                Reply::echo(request, request.encode())
            }
            Request::WriteLighting(record) => {
                if let Some(profile) = Profile::new(record.profile_number()) {
                    self.lighting[profile.index()] = (**record).clone();
                }
                Reply::echo(request, request.encode())
            }
            Request::WriteKeymap(profile, layer, keymap) => {
                self.keymaps[profile.index()][side(*layer)] = (**keymap).clone();
                Reply::echo(request, request.encode())
            }
        }
    }
}

fn side(layer: Layer) -> usize {
    match layer {
        Layer::Base => 0,
        Layer::Fn => 1,
    }
}
