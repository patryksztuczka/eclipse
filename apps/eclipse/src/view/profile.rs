use eclipse_protocol::{Layer, Profile};
use rune::{El, TextEdit, Tx, col, el, row, text, text_input};

use crate::model::{Dialog, State};
use crate::presets;
use crate::settings::Role;
use crate::theme::Palette;
use crate::view::widgets::{self, BODY, SMALL, TITLE};

const MAC_LAYOUT: &str =
    "⌘ Command next to the space bar, ⌥ Option outside it. The right Alt stays ⌥ for Polish letters.";

const MAC_FUNCTION_ROW: &str = "F1 to F12 do what they do on a Mac: brightness, Mission Control, Spotlight, dictation, Do Not Disturb, media and volume. Fn + F1 to F12 gives plain F-keys.";

pub fn view(s: &State, profile: Profile, name: &TextEdit, p: Palette) -> El {
    let Some(snapshot) = &s.snapshot else {
        return el().key("backdrop");
    };
    let state = snapshot.profile(profile);
    let mac = presets::has_mac_layout(&state.base);
    let function_row = presets::has_mac_function_row(&state.base, &state.fn_layer);
    let base_changes = presets::changed_keys(&state.base, Layer::Base);
    let fn_changes = presets::changed_keys(&state.fn_layer, Layer::Fn);
    let role = s.settings.role(profile);
    let shown = s.settings.profile_name(profile);
    let writable = s.writable();
    widgets::dialog(
        "profile-dialog",
        "Edit profile",
        460.0,
        col()
            .key("body")
            .w_full()
            .gap(18.0)
            .child(
                col()
                    .key("head")
                    .gap(4.0)
                    .child(text("Edit profile").key("title").font(TITLE).color(p.text))
                    .child(
                        text(format!("Profile {} on the keyboard", profile.number()))
                            .key("slot")
                            .font(SMALL)
                            .color(p.muted),
                    ),
            )
            .child(
                col()
                    .key("name-row")
                    .w_full()
                    .gap(8.0)
                    .child(widgets::overline("Name", p))
                    .child(
                        el().key("name-field")
                            .w_full()
                            .h(36.0)
                            .px(12.0)
                            .radius(8.0)
                            .fill(p.raised)
                            .border(1.0, p.line)
                            .center_y()
                            .child(
                                text_input(name, BODY)
                                    .key("name")
                                    .label("Name")
                                    .w_full()
                                    .single_line()
                                    .autofocus()
                                    .color(p.text)
                                    .placeholder(shown, p.faint)
                                    .on_edit_opt(|s: &mut State| match &mut s.dialog {
                                        Some(Dialog::Profile { name, .. }) => Some(name.as_mut()),
                                        _ => None,
                                    })
                                    .on_submit(|s: &mut State, tx: &mut Tx| {
                                        s.close_dialog();
                                        widgets::settle(s, tx);
                                    }),
                            ),
                    ),
            )
            .child(
                col()
                    .key("roles-row")
                    .gap(8.0)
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
                                    move |s: &mut State| s.toggle_role(profile, r),
                                )
                            })),
                    ),
            )
            .child(widgets::setting(
                "mac",
                "Mac layout",
                MAC_LAYOUT,
                widgets::toggle("mac-toggle", mac, p, move |s: &mut State| {
                    s.set_mac_layout(profile, !mac);
                }),
                p,
            ))
            .child(widgets::setting(
                "mac-function-row",
                "Mac function row",
                MAC_FUNCTION_ROW,
                widgets::toggle(
                    "mac-function-row-toggle",
                    function_row,
                    p,
                    move |s: &mut State| {
                        s.set_mac_function_row(profile, !function_row);
                    },
                ),
                p,
            ))
            .child(
                col()
                    .key("keys-row")
                    .w_full()
                    .gap(8.0)
                    .child(widgets::overline("Keys", p))
                    .child(
                        text(summary(base_changes, fn_changes))
                            .key("summary")
                            .w_full()
                            .font(BODY)
                            .color(p.muted)
                            .wrap(),
                    ),
            )
            .child(
                row()
                    .key("actions")
                    .w_full()
                    .gap(8.0)
                    .items_center()
                    .children(writable.then(|| {
                        widgets::button(
                            "factory",
                            "Restore factory keys",
                            false,
                            p,
                            move |s: &mut State| s.restore_factory_keys(profile),
                        )
                    }))
                    .children(writable.then(|| {
                        widgets::destructive_button("remove", "Remove profile", p, move |s: &mut State| {
                            s.remove_profile(profile)
                        })
                    }))
                    .child(row().key("spacer").grow(1.0))
                    .child(widgets::button("done", "Done", true, p, |s: &mut State| {
                        s.close_dialog()
                    })),
            ),
        p,
    )
}

fn summary(base: usize, fn_layer: usize) -> String {
    match (base, fn_layer) {
        (0, 0) => "Factory layout.".to_owned(),
        (b, 0) => format!("{b} {} changed.", plural(b)),
        (0, f) => format!("{f} Fn-layer {} changed.", plural(f)),
        (b, f) => format!("{b} {} and {f} Fn-layer {} changed.", plural(b), plural(f)),
    }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "key" } else { "keys" }
}
