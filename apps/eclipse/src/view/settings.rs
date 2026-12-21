use rune::{El, col, row, text};

use crate::model::State;
use crate::settings::Role;
use crate::theme::Palette;
use crate::updater::{Update, VERSION};
use crate::view::widgets::{self, BODY, SMALL, TITLE};

pub fn view(s: &State, p: Palette) -> El {
    let this = Role::of_this_computer();
    let target = s.settings.profile_for(this).map_or_else(
        || {
            format!(
                "No profile is used with {} yet. Mark one in Edit profile.",
                this.label()
            )
        },
        |profile| {
            format!(
                "Selects “{}”, the profile used with {}, whenever the keyboard appears.",
                s.settings.profile_name(profile),
                this.label()
            )
        },
    );
    widgets::dialog(
        "settings-dialog",
        "Settings",
        480.0,
        col()
            .key("body")
            .w_full()
            .gap(18.0)
            .child(text("Settings").key("title").font(TITLE).color(p.text))
            .child(widgets::overline("This computer", p))
            .child(widgets::setting(
                "auto",
                "Switch profile when the keyboard connects",
                &target,
                widgets::toggle("auto-toggle", s.settings.auto_switch(), p, |s: &mut State| {
                    let on = !s.settings.auto_switch();
                    s.settings.set_auto_switch(on);
                    if on && let Some(target) = s.settings.target().get() {
                        s.select_profile(target);
                    }
                }),
                p,
            ))
            .child(widgets::setting(
                "login",
                "Open at login",
                "Starts Eclipse in the menu bar so the switch above happens without opening this window.",
                widgets::toggle(
                    "login-toggle",
                    s.settings.launch_at_login(),
                    p,
                    crate::login::toggle,
                ),
                p,
            ))
            .child(widgets::overline("Keyboard", p))
            .child(
                text(keyboard(s))
                    .key("keyboard")
                    .w_full()
                    .font(BODY)
                    .color(p.text)
                    .wrap(),
            )
            .child(
                text(s.settings.backup_dir().map_or_else(
                    || "Backups are off: no settings folder.".to_owned(),
                    |dir| {
                        format!(
                            "The first time Eclipse meets your keyboard it saves a backup to {}",
                            dir.display()
                        )
                    },
                ))
                .key("backups")
                .w_full()
                .font(SMALL)
                .color(p.faint)
                .wrap(),
            )
            .child(widgets::overline("Eclipse", p))
            .child(widgets::setting(
                "update",
                &format!("Version {VERSION}"),
                &update_detail(s.updater.status()),
                update_control(s.updater.status(), p),
                p,
            ))
            .child(col().key("actions").w_full().items_end().child(widgets::button(
                "done",
                "Done",
                true,
                p,
                |s: &mut State| s.close_dialog(),
            ))),
        p,
    )
}

fn keyboard(s: &State) -> String {
    match &s.snapshot {
        Some(snapshot) => {
            let fw = snapshot.firmware;
            format!(
                "{} · firmware {:x}.{:02x}",
                snapshot.identity.name(),
                fw >> 8,
                fw & 0xff
            )
        }
        None => "No keyboard connected.".to_owned(),
    }
}

fn update_detail(update: &Update) -> String {
    match update {
        Update::Off => "Updates install only in Eclipse from the disk image.".to_owned(),
        Update::Idle => "Eclipse looks for a new version when it starts and every six hours.".to_owned(),
        Update::Checking => "Looking for a new version…".to_owned(),
        Update::UpToDate => "This is the latest version.".to_owned(),
        Update::Downloading {
            version,
            percent: Some(percent),
        } => format!("Downloading Eclipse {version}… {percent}%"),
        Update::Downloading { version, .. } => format!("Downloading Eclipse {version}…"),
        Update::Ready(version) => {
            format!("Eclipse {version} is downloaded and checked. Restart to use it.")
        }
        Update::Manual(version) => format!(
            "Eclipse {version} is out. Eclipse cannot replace itself where it is now, so download it and drag it to Applications."
        ),
        Update::Installing(version) => format!("Installing Eclipse {version}…"),
        Update::Failed(why) => format!("The update failed: {why}"),
    }
}

fn update_control(update: &Update, p: Palette) -> El {
    match update {
        Update::Ready(_) => {
            widgets::button("update-button", "Restart to update", true, p, |s: &mut State| {
                s.install_update()
            })
        }
        Update::Manual(_) => widgets::button("update-button", "Download", true, p, |s: &mut State| {
            s.install_update()
        }),
        Update::Idle | Update::UpToDate | Update::Failed(_) => {
            widgets::button("update-button", "Check for updates", false, p, |s: &mut State| {
                s.check_for_updates()
            })
        }
        Update::Off | Update::Checking | Update::Downloading { .. } | Update::Installing(_) => {
            row().key("update-button")
        }
    }
}
