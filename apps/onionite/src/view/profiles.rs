use onionite_protocol::{Layer, Profile, factory_keymap};
use rune::{El, col, row, text};

use crate::model::State;
use crate::presets;
use crate::settings::Role;
use crate::theme::Palette;
use crate::view::widgets::{self, BODY, HEADING, SMALL};

pub fn view(s: &State, p: Palette) -> El {
    let Some(snapshot) = &s.snapshot else {
        return col().key("profiles").child(crate::view::waiting(s, p));
    };
    col()
        .key("profiles")
        .w_full()
        .gap(16.0)
        .child(
            row()
                .key("cards")
                .w_full()
                .gap(16.0)
                .items_start()
                .children(Profile::ALL.into_iter().map(|profile| {
                    let state = snapshot.profile(profile);
                    let active = snapshot.active == Some(profile);
                    let mac = presets::has_mac_layout(&state.base);
                    let base_changes = presets::changed_keys(&state.base, Layer::Base);
                    let fn_changes = presets::changed_keys(&state.fn_layer, Layer::Fn);
                    let role = s.settings.role(profile);
                    let n = profile.number();
                    widgets::card(&format!("profile-{n}"), p)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(
                            row()
                                .key("head")
                                .w_full()
                                .h(32.0)
                                .gap(10.0)
                                .items_center()
                                .child(
                                    text(format!("Profile {n}"))
                                        .key("name")
                                        .font(HEADING)
                                        .color(p.text),
                                )
                                .child(row().key("spacer").grow(1.0))
                                .child(if active {
                                    widgets::badge("state", "On keyboard", p.good, p)
                                } else {
                                    widgets::button("use", "Use now", false, p, move |s: &mut State| {
                                        s.select_profile(profile)
                                    })
                                }),
                        )
                        .child(widgets::overline("Used with", p))
                        .child(
                            row()
                                .key("roles")
                                .gap(6.0)
                                .children(Role::ALL.into_iter().map(|r| {
                                    widgets::chip(
                                        format!("role-{}", r.label()),
                                        r.label(),
                                        role == Some(r),
                                        p,
                                        move |s: &mut State| {
                                            let next = if s.settings.role(profile) == Some(r) {
                                                None
                                            } else {
                                                Some(r)
                                            };
                                            s.settings.set_role(profile, next);
                                            crate::tray::refresh(s);
                                        },
                                    )
                                })),
                        )
                        .child(widgets::overline("Keys", p))
                        .child(
                            text(summary(base_changes, fn_changes, mac))
                                .key("summary")
                                .font(BODY)
                                .color(p.muted)
                                .wrap(),
                        )
                        .child(
                            row()
                                .key("actions")
                                .gap(8.0)
                                .flex_wrap()
                                .child(if mac {
                                    widgets::button(
                                        "mac",
                                        "Undo Mac layout",
                                        false,
                                        p,
                                        move |s: &mut State| {
                                            if let Some(base) = s
                                                .snapshot
                                                .as_ref()
                                                .map(|snap| snap.profile(profile).base.clone())
                                            {
                                                s.replace_keymap(
                                                    profile,
                                                    Layer::Base,
                                                    presets::without_mac_layout(&base),
                                                );
                                            }
                                        },
                                    )
                                } else {
                                    widgets::button(
                                        "mac",
                                        "Apply Mac layout",
                                        true,
                                        p,
                                        move |s: &mut State| {
                                            if let Some(base) = s
                                                .snapshot
                                                .as_ref()
                                                .map(|snap| snap.profile(profile).base.clone())
                                            {
                                                s.replace_keymap(
                                                    profile,
                                                    Layer::Base,
                                                    presets::with_mac_layout(&base),
                                                );
                                            }
                                        },
                                    )
                                })
                                .child(widgets::button(
                                    "factory",
                                    "Restore factory keys",
                                    false,
                                    p,
                                    move |s: &mut State| {
                                        for layer in Layer::ALL {
                                            let current = s
                                                .snapshot
                                                .as_ref()
                                                .map(|snap| snap.profile(profile).keymap(layer).clone());
                                            if let Some(current) = current {
                                                let factory = factory_keymap(layer, &current);
                                                if factory != current {
                                                    s.replace_keymap(profile, layer, factory);
                                                }
                                            }
                                        }
                                    },
                                )),
                        )
                })),
        )
        .child(preferences(s, p))
}

fn summary(base: usize, fn_layer: usize, mac: bool) -> String {
    let mut out = match (base, fn_layer) {
        (0, 0) => "Factory layout.".to_owned(),
        (b, 0) => format!("{b} {} changed.", plural(b)),
        (0, f) => format!("{f} Fn-layer {} changed.", plural(f)),
        (b, f) => format!("{b} {} and {f} Fn-layer {} changed.", plural(b), plural(f)),
    };
    if mac {
        out.push_str(" Mac layout: ⌘ Command sits next to the space bar, ⌥ Option outside it.");
    }
    out
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "key" } else { "keys" }
}

fn preferences(s: &State, p: Palette) -> El {
    let auto = s.settings.auto_switch();
    let login = s.settings.launch_at_login();
    let this = Role::of_this_computer();
    let target = s.settings.profile_for(this).map_or_else(
        || format!("No profile is marked for {} yet.", this.label()),
        |profile| format!("Profile {} is marked for {}.", profile.number(), this.label()),
    );
    widgets::card("preferences", p)
        .child(widgets::overline("This computer", p))
        .child(setting(
            "auto",
            "Switch profile when the keyboard connects",
            &format!(
                "Selects the {} profile whenever the keyboard appears. {target}",
                this.label()
            ),
            widgets::toggle("auto-toggle", auto, p, |s: &mut State| {
                let on = !s.settings.auto_switch();
                s.settings.set_auto_switch(on);
                if on && let Some(target) = s.settings.target().get() {
                    s.select_profile(target);
                }
            }),
            p,
        ))
        .child(setting(
            "login",
            "Open at login",
            "Starts Onionite in the menu bar so the switch above happens without opening this window.",
            widgets::toggle("login-toggle", login, p, |s: &mut State| {
                let on = !s.settings.launch_at_login();
                match rune::set_login_item(on) {
                    Ok(_) => {
                        s.settings.remember_launch_at_login(on);
                        s.notice = None;
                    }
                    Err(e) => s.notice = Some(format!("Could not change the login item: {e}")),
                }
            }),
            p,
        ))
        .child(
            text(s.settings.backup_dir().map_or_else(
                || "Backups are off: no settings folder.".to_owned(),
                |dir| {
                    format!(
                        "The first time Onionite meets your keyboard it saves a backup to {}",
                        dir.display()
                    )
                },
            ))
            .key("backups")
            .font(SMALL)
            .color(p.faint)
            .wrap(),
        )
}

fn setting(key: &str, title: &str, detail: &str, control: El, p: Palette) -> El {
    row()
        .key(key.to_owned())
        .w_full()
        .gap(16.0)
        .items_center()
        .child(
            col()
                .key("words")
                .grow(1.0)
                .min_w(0.0)
                .gap(2.0)
                .child(
                    text(title.to_owned())
                        .key("title")
                        .font(widgets::STRONG)
                        .color(p.text),
                )
                .child(
                    text(detail.to_owned())
                        .key("detail")
                        .font(SMALL)
                        .color(p.muted)
                        .wrap(),
                ),
        )
        .child(control)
}
