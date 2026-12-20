use eclipse_protocol::{Action, Layer, Layout, key_in_slot};
use rune::{El, col, el, row, text};

use crate::labels;
use crate::model::{Group, State};
use crate::theme::Palette;
use crate::view::keyboard;
use crate::view::widgets::{self, BODY, HEADING, MONO, SMALL, STRONG};

pub fn group_of(action: Action) -> Group {
    Group::ALL
        .into_iter()
        .find(|g| labels::choices(*g).contains(&action))
        .unwrap_or(Group::Special)
}

pub fn view(s: &State, p: Palette) -> El {
    col()
        .key("keys")
        .gap(16.0)
        .child(toolbar(s, p))
        .child(
            row()
                .key("board-row")
                .w_full()
                .justify_center()
                .child(board(s, p)),
        )
        .child(
            row()
                .key("below")
                .w_full()
                .gap(16.0)
                .items_start()
                .child(inspector(s, p).grow(1.0))
                .child(tester(s, p).w(360.0)),
        )
}

fn board(s: &State, p: Palette) -> El {
    match s.snapshot.as_ref().and_then(|snap| snap.identity.layout()) {
        Some(Layout::Ansi87) => keyboard::view(s, p),
        Some(Layout::Iso87) | None => widgets::card("no-board", p).w_full().child(
            text("Eclipse cannot draw this keyboard's layout yet, so it shows no keys here.")
                .key("text")
                .font(BODY)
                .color(p.muted)
                .wrap(),
        ),
    }
}

fn toolbar(s: &State, p: Palette) -> El {
    row()
        .key("toolbar")
        .w_full()
        .gap(12.0)
        .items_center()
        .child(crate::view::profile_picker(s, p))
        .child(widgets::segmented(
            "layer",
            vec![
                (
                    "Base layer".into(),
                    s.layer == Layer::Base,
                    Box::new(|s: &mut State| s.layer = Layer::Base),
                ),
                (
                    "Fn layer".into(),
                    s.layer == Layer::Fn,
                    Box::new(|s: &mut State| s.layer = Layer::Fn),
                ),
            ],
            p,
        ))
        .child(row().key("spacer").grow(1.0))
        .child(if s.layer == Layer::Fn {
            text("Keys on this layer work while you hold Fn, the Dark Project key.")
                .key("fn-hint")
                .font(SMALL)
                .color(p.muted)
        } else if !s.writable() {
            text("Click a key to see what it sends.")
                .key("fn-hint")
                .font(SMALL)
                .color(p.muted)
        } else {
            text("Click a key to change what it sends. Changes are saved on the keyboard at once.")
                .key("fn-hint")
                .font(SMALL)
                .color(p.muted)
        })
}

fn inspector(s: &State, p: Palette) -> El {
    let card = widgets::card("inspector", p).min_w(0.0);
    let Some(slot) = s.selected else {
        let hint = if s.writable() {
            "Pick a key on the keyboard above to remap it. Keys with a purple dot differ from the factory layout."
        } else {
            "Pick a key on the keyboard above to see what it sends. Keys with a purple dot differ from the factory layout."
        };
        return card
            .child(widgets::overline("Key", p))
            .child(text(hint).key("empty").font(BODY).color(p.muted).wrap());
    };
    let id = key_in_slot(slot).map_or("?", |k| k.id);
    let current = s.action(slot);
    let factory = s.factory_action(slot);
    let changed = current != factory;
    let title = keyboard::physical_label(id);
    card.child(
        row()
            .key("head")
            .w_full()
            .gap(10.0)
            .items_center()
            .child(widgets::overline(
                if s.layer == Layer::Fn { "Fn +" } else { "Key" },
                p,
            ))
            .child(text(title).key("title").font(HEADING).color(p.text))
            .child(text("→").key("arrow").font(HEADING).color(p.faint))
            .child(
                text(current.map_or_else(|| "—".into(), labels::describe))
                    .key("current")
                    .font(HEADING)
                    .color(if changed { p.accent_text } else { p.text }),
            )
            .child(row().key("spacer").grow(1.0))
            .child(if changed {
                let factory_label = factory.map_or_else(|| "—".into(), labels::describe);
                row()
                    .key("reset-row")
                    .gap(10.0)
                    .items_center()
                    .child(
                        text(format!("Factory: {factory_label}"))
                            .key("factory")
                            .font(SMALL)
                            .color(p.muted),
                    )
                    .child(widgets::button(
                        "reset",
                        "Reset",
                        false,
                        p,
                        move |s: &mut State| {
                            if let Some(action) = s.factory_action(slot) {
                                s.assign(slot, action);
                            }
                        },
                    ))
            } else {
                text("Factory setting")
                    .key("reset-row")
                    .font(SMALL)
                    .color(p.faint)
            }),
    )
    .child(match current.and_then(labels::note) {
        Some(note) => text(note).key("note").font(BODY).color(p.warn).wrap(),
        None => el().key("note").size(0.0, 0.0),
    })
    .child(
        row()
            .key("groups")
            .w_full()
            .gap(6.0)
            .flex_wrap()
            .children(Group::ALL.into_iter().map(|g| {
                widgets::chip(
                    format!("group-{g:?}"),
                    g.label(),
                    s.group == g,
                    p,
                    move |s: &mut State| s.group = g,
                )
            })),
    )
    .child(
        row().key("choices").w_full().gap(6.0).flex_wrap().children(
            labels::choices(s.group)
                .into_iter()
                .enumerate()
                .map(|(i, action)| {
                    widgets::chip(
                        format!("choice-{i}"),
                        choice_label(action),
                        current == Some(action),
                        p,
                        move |s: &mut State| s.assign(slot, action),
                    )
                    .help(labels::describe(action))
                }),
        ),
    )
}

fn choice_label(action: Action) -> String {
    match action {
        Action::Key(code @ 0xe0..=0xe7) => {
            format!(
                "{} {}",
                if code < 0xe4 { "Left" } else { "Right" },
                labels::cap(action)
            )
        }
        Action::Key(_) | Action::Consumer(_) => {
            let cap = labels::cap(action);
            if cap.is_empty() {
                labels::describe(action)
            } else {
                cap
            }
        }
        _ => labels::describe(action),
    }
}

fn landed_on(s: &State, code: &str) -> String {
    keyboard::sent_by(s, code)
        .iter()
        .rev()
        .filter_map(|slot| key_in_slot(*slot))
        .map(|key| keyboard::physical_label(key.id))
        .collect::<Vec<_>>()
        .join(" + ")
}

fn tester(s: &State, p: Palette) -> El {
    let strokes = &s.tester.strokes;
    widgets::card("tester", p)
        .child(
            row()
                .key("head")
                .w_full()
                .items_center()
                .gap(8.0)
                .child(widgets::overline("Live test", p))
                .child(if s.tester.listening {
                    widgets::badge("listening", "Listening", p.good, p)
                } else {
                    widgets::badge("paused", "Paused", p.warn, p)
                })
                .child(row().key("spacer").grow(1.0))
                .child(widgets::button("clear", "Clear", false, p, |s: &mut State| {
                    s.tester.clear()
                })),
        )
        .child(if !s.tester.listening {
            text("Another app has the keyboard. Click anywhere in this window to test keys here.")
                .key("paused-hint")
                .font(BODY)
                .color(p.warn)
                .wrap()
        } else {
            el().key("paused-hint").size(0.0, 0.0)
        })
        .child(if strokes.is_empty() {
            text("Type anything. Each line shows what this computer receives and which key sent it. Fn never reaches the computer, so it lights up only together with a key from the Fn layer.")
                .key("empty")
                .font(BODY)
                .color(p.muted)
                .wrap()
        } else {
            col()
                .key("strokes")
                .w_full()
                .gap(4.0)
                .children(strokes.iter().enumerate().map(|(i, stroke)| {
                    row()
                        .key(format!("stroke-{i}"))
                        .w_full()
                        .h(26.0)
                        .gap(10.0)
                        .items_center()
                        .opacity(if i == 0 {
                            1.0
                        } else {
                            (1.0 - i as f32 * 0.05).max(0.45)
                        })
                        .child(
                            text(stroke.text.clone().unwrap_or_default())
                                .key("text")
                                .font(STRONG)
                                .color(p.text)
                                .w(28.0),
                        )
                        .child(
                            text(landed_on(s, &stroke.code))
                                .key("key")
                                .font(STRONG)
                                .color(p.text)
                                .w(110.0)
                                .truncate(),
                        )
                        .child(
                            text(stroke.code.clone())
                                .key("code")
                                .font(MONO)
                                .color(p.muted)
                                .grow(1.0),
                        )
                        .child(
                            text(stroke.mods.clone())
                                .key("mods")
                                .font(SMALL)
                                .color(p.accent_text),
                        )
                }))
        })
}
