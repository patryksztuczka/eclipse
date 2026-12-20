use rune::{El, col, text};

use crate::model::State;
use crate::settings::Role;
use crate::theme::Palette;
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
