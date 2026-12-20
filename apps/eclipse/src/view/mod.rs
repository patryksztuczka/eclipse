pub mod keyboard;
pub mod keys;
pub mod lighting;
pub mod live_test;
pub mod profile;
pub mod settings;
pub mod widgets;

use eclipse_protocol::Profile;
use rune::{Align, Cx, El, HasPopup, PopupItem, PopupMenu, ScrollSpec, Spring, Tx, col, el, icon, row, text};

use crate::model::{Dialog, Link, Saving, State, Tab};
use crate::theme::{self, Palette, palette};
use widgets::{BODY, LABEL, NAME, SMALL, TAB, TITLE, WORDMARK};

const COLUMN: f32 = 835.0;
const MARGIN: f32 = 40.0;
const HAZE_HEIGHT: f32 = 380.0;
pub const HEADER_HEIGHT: f32 = 64.0;

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    cx.keyboard_focus_only();
    let p = palette();
    let window = cx.window_size();
    let keys_shown = s.tab == Tab::Keys && s.snapshot.is_some();
    let drawer = if keys_shown && s.live_test {
        live_test::WIDTH
    } else {
        0.0
    };
    let column = (window.0 - drawer - MARGIN * 2.0).min(COLUMN);
    col()
        .key(widgets::ROOT)
        .w_full()
        .h_full()
        .fill(p.bg)
        .focusable(true)
        .focus_on_press()
        .on_physical_input(crate::tester::on_input)
        .child(
            row()
                .key("frame")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .child(
                    col()
                        .key("main")
                        .grow(1.0)
                        .min_w(0.0)
                        .h_full()
                        .child(haze())
                        .child(page(s, p, column))
                        .child(header(s, p, cx.titlebar_inset())),
                )
                .child(
                    row()
                        .key("drawer")
                        .h_full()
                        .animated_width(drawer, Spring::new(0.32, 0.0))
                        .clip_x()
                        .children((drawer > 0.0).then(|| live_test::drawer(s, p))),
                ),
        )
        .children((keys_shown && !s.live_test).then(|| live_test::handle(p, window)))
        .children(dialog(s, p))
}

fn haze() -> El {
    el().key("haze")
        .absolute(0.0, 0.0)
        .w_full()
        .h(HAZE_HEIGHT)
        .inert()
        .radial_gradient([0.5, 60.0 / HAZE_HEIGHT], [400.0, 320.0], theme::haze())
}

fn page(s: &State, p: Palette, column: f32) -> El {
    col()
        .key("page")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(
            col()
                .key("content")
                .w_full()
                .items_center()
                .pt(HEADER_HEIGHT + 16.0)
                .pb(48.0)
                .child(
                    col()
                        .key("column")
                        .w(column)
                        .gap(16.0)
                        .child(notice(s, p))
                        .children(read_only(s, p))
                        .child(match s.tab {
                            _ if s.snapshot.is_none() => waiting(s, p),
                            Tab::Keys => keys::view(s, p, column),
                            Tab::Lighting => lighting::view(s, p, column),
                        }),
                ),
        )
}

fn dialog(s: &State, p: Palette) -> Option<El> {
    Some(match s.dialog.as_ref()? {
        Dialog::Profile { profile, name } => profile::view(s, *profile, name, p),
        Dialog::Settings => settings::view(s, p),
    })
}

fn header(s: &State, p: Palette, traffic_lights: f32) -> El {
    row()
        .key("header")
        .absolute(0.0, 0.0)
        .w_full()
        .h(HEADER_HEIGHT)
        .px(MARGIN)
        .pl(MARGIN.max(traffic_lights + 20.0))
        .window_drag()
        .gap(40.0)
        .items_center()
        .child(
            text("ECLIPSE")
                .key("brand")
                .label("Eclipse")
                .font(WORDMARK)
                .color(p.text),
        )
        .child(
            widgets::tabs(
                "tabs",
                28.0,
                TAB,
                p.muted,
                [(Tab::Keys, "Keys"), (Tab::Lighting, "Lighting")]
                    .into_iter()
                    .map(|(tab, label)| {
                        let f: Box<dyn Fn(&mut State)> = Box::new(move |s: &mut State| s.tab = tab);
                        (format!("tab-{tab:?}"), label.to_owned(), s.tab == tab, f)
                    })
                    .collect(),
                p,
            )
            .label("Sections"),
        )
        .child(row().key("spacer").grow(1.0))
        .child(
            row()
                .key("controls")
                .gap(12.0)
                .items_center()
                .child(not_saved(s, p))
                .child(profile_trigger(s, p))
                .child(
                    widgets::round("settings", "Settings", 34.0, p)
                        .on_press(widgets::press(|s: &mut State| s.open_settings()))
                        .child(icon(&widgets::GEAR, 15.0).color(p.muted)),
                ),
        )
}

const PROFILE_MENU: &str = "profile-menu";

fn profile_trigger(s: &State, p: Palette) -> El {
    if s.snapshot.is_none() {
        return row().key(PROFILE_MENU);
    }
    let live = s.active() == Some(s.editing);
    let name = s.settings.profile_name(s.editing);
    theme::pill()
        .into_iter()
        .fold(
            row()
                .key(PROFILE_MENU)
                .role("button")
                .label(format!("Profile: {name}"))
                .has_popup(HasPopup::Menu)
                .h(34.0)
                .pl(14.0)
                .pr(12.0)
                .gap(10.0)
                .items_center()
                .radius(17.0)
                .fill(p.panel)
                .hover_fill(p.raised),
            El::box_shadow,
        )
        .on_press(|s: &mut State, tx: &mut Tx| {
            tx.popup_menu(profile_menu(s), PROFILE_MENU, |s: &mut State, picked, tx| {
                if let Some(picked) = picked {
                    pick(s, picked);
                }
                widgets::settle(s, tx);
            });
        })
        .children(live.then(|| widgets::lit_dot("live", p)))
        .child(text("PROFILE").key("label").font(LABEL).color(p.muted))
        .child(text(name).key("name").font(NAME).color(p.text))
        .child(icon(&widgets::CHEVRON_DOWN, 14.0).color(p.muted))
}

fn profile_menu(s: &State) -> PopupMenu {
    let active = s.active();
    let menu = s
        .profiles_in_use()
        .into_iter()
        .fold(PopupMenu::new(), |menu, profile| {
            menu.item(
                PopupItem::new(
                    format!("use-{}", profile.number()),
                    s.settings.profile_name(profile),
                )
                .checked(active == Some(profile)),
            )
        });
    let free = s.free_profile().is_some();
    let new = if free {
        "New profile"
    } else {
        "New profile (the keyboard holds 3)"
    };
    menu.separator()
        .item(PopupItem::new("new", new).enabled(free && s.writable()))
        .item(PopupItem::new(
            "edit",
            format!("Edit “{}”…", s.settings.profile_name(s.editing)),
        ))
}

fn pick(s: &mut State, picked: &str) {
    match picked {
        "new" => s.new_profile(),
        "edit" => s.edit_profile(s.editing),
        other => {
            if let Some(profile) = other
                .strip_prefix("use-")
                .and_then(|n| n.parse().ok())
                .and_then(Profile::new)
            {
                s.use_profile(profile);
            }
        }
    }
}

fn not_saved(s: &State, p: Palette) -> El {
    match &s.saving {
        Saving::Failed(why) => widgets::badge("saving", "Not saved", p.bad, p).help(why.clone()),
        _ => row().key("saving"),
    }
}

fn notice(s: &State, p: Palette) -> El {
    let message = match (&s.notice, &s.link) {
        (Some(message), _) => message.clone(),
        (None, Link::Failed(why)) => format!("The keyboard could not be opened: {why}"),
        (None, _) => return row().key("notice"),
    };
    row()
        .key("notice")
        .w_full()
        .padding(12.0)
        .radius(10.0)
        .fill(p.raised)
        .border(1.0, p.bad)
        .child(text(message).key("text").font(BODY).color(p.text).wrap())
}

fn read_only(s: &State, p: Palette) -> Option<El> {
    let snapshot = s.snapshot.as_ref().filter(|snap| !snap.identity.writable())?;
    let notice = row()
        .key("read-only")
        .w_full()
        .padding(12.0)
        .radius(10.0)
        .fill(p.raised)
        .border(1.0, p.warn)
        .child(
            text(snapshot.identity.read_only_notice())
                .key("text")
                .font(BODY)
                .color(p.text)
                .wrap(),
        );
    Some(notice)
}

pub fn waiting(s: &State, p: Palette) -> El {
    let (title, detail) = match &s.link {
        Link::Failed(_) => (
            "Eclipse cannot reach USB devices",
            "The reason is in the message above. Quit Eclipse and open it again; if that does not help, restart the computer.",
        ),
        _ => (
            "Connect your Dark Project keyboard",
            "Plug the keyboard into this computer with its USB cable. Eclipse finds it on its own, and your keys, lighting and profiles open here.",
        ),
    };
    let searching = !matches!(s.link, Link::Failed(_));
    col().key("waiting").w_full().min_h(520.0).center().child(
        col()
            .key("empty")
            .w(460.0)
            .gap(14.0)
            .items_center()
            .child(plugged_out(searching, p))
            .child(el().key("air").size(0.0, 6.0))
            .child(
                text(title)
                    .key("title")
                    .font(TITLE)
                    .color(p.text)
                    .align(Align::Center),
            )
            .child(
                text(detail)
                    .key("detail")
                    .w_full()
                    .font(BODY)
                    .color(p.muted)
                    .align(Align::Center)
                    .wrap(),
            )
            .child(if searching {
                hints(p)
            } else {
                el().key("hints").size(0.0, 0.0)
            }),
    )
}

fn plugged_out(searching: bool, p: Palette) -> El {
    let caps = |key: &str, widths: &[f32]| {
        row()
            .key(key.to_owned())
            .w_full()
            .gap(4.0)
            .children(widths.iter().enumerate().map(|(i, w)| {
                let cap = el()
                    .key(format!("cap-{i}"))
                    .size(*w, 11.0)
                    .radius(3.0)
                    .fill(p.cap)
                    .border(1.0, p.cap_edge);
                if i + 1 == widths.len() { cap.grow(1.0) } else { cap }
            }))
    };
    let keys = |lead: f32, units: usize| [vec![lead], vec![11.0; units], vec![11.0]].concat();
    col()
        .key("art")
        .items_center()
        .child(
            el().key("plug")
                .size(22.0, 14.0)
                .radius(4.0)
                .fill(p.raised)
                .border(1.0, p.cap_edge),
        )
        .child(el().key("gap").size(0.0, 8.0))
        .child(el().key("cable").size(2.0, 34.0).fill(p.cap_edge))
        .child(
            col()
                .key("board")
                .w(276.0)
                .padding(12.0)
                .gap(4.0)
                .radius(12.0)
                .fill(p.panel)
                .border(1.0, p.line)
                .child(
                    row()
                        .key("leds")
                        .w_full()
                        .gap(4.0)
                        .child(row().key("spacer").grow(1.0))
                        .child(widgets::dot("led", if searching { p.warn } else { p.bad })),
                )
                .child(caps("r1", &keys(11.0, 15)))
                .child(caps("r2", &keys(18.0, 13)))
                .child(caps("r3", &keys(22.0, 12)))
                .child(caps("r4", &keys(29.0, 11)))
                .child(caps("r5", &[16.0, 16.0, 16.0, 110.0, 16.0, 16.0, 16.0, 11.0])),
        )
}

fn hints(p: Palette) -> El {
    widgets::card("hints", p)
        .w_full()
        .gap(10.0)
        .child(widgets::overline("If it does not show up", p))
        .children(
            [
                "Use a data cable. Some USB-C cables only charge.",
                "Plug it straight into the computer rather than into a hub or a monitor.",
                "Unplug it, wait a moment and plug it back in.",
            ]
            .into_iter()
            .enumerate()
            .map(|(i, hint)| {
                row()
                    .key(format!("hint-{i}"))
                    .w_full()
                    .gap(10.0)
                    .child(
                        text(format!("{}", i + 1))
                            .key("n")
                            .w(14.0)
                            .font(SMALL)
                            .color(p.faint),
                    )
                    .child(
                        text(hint)
                            .key("t")
                            .grow(1.0)
                            .min_w(0.0)
                            .font(BODY)
                            .color(p.text)
                            .wrap(),
                    )
            }),
        )
}
