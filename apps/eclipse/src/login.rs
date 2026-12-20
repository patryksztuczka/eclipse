use rune::login_item::{LoginItemOptions, set_enabled_with};

use crate::model::State;
use crate::settings::APP_ID;

pub const AGENT_PLIST: &str = "dev.eclipse-panel.app.agent.plist";

fn options() -> LoginItemOptions {
    LoginItemOptions::new()
        .app_id(APP_ID)
        .display_name("Eclipse")
        .arg("--background")
        .macos_agent_plist(AGENT_PLIST)
}

fn apply(on: bool) -> Result<(), String> {
    set_enabled_with(on, &options())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

fn land(s: &mut State, on: bool, outcome: Result<(), String>) {
    match outcome {
        Ok(()) => {
            s.settings.remember_launch_at_login(on);
            s.notice = None;
        }
        Err(e) => s.notice = Some(format!("Could not change Open at login: {e}")),
    }
}

pub fn toggle(s: &mut State) {
    let on = !s.settings.launch_at_login();
    let Some(app) = s.app.clone() else {
        land(s, on, apply(on));
        return;
    };
    let spawned = std::thread::Builder::new()
        .name("eclipse-login-item".into())
        .spawn(move || {
            let outcome = apply(on);
            app.update(move |s, _| land(s, on, outcome));
        });
    if let Err(e) = spawned {
        s.notice = Some(format!("Could not change Open at login: {e}"));
    }
}
