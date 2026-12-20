use std::f32::consts::{FRAC_PI_2, PI};

use eclipse_protocol::key_in_slot;
use rune::{El, ScrollSpec, col, el, icon, row, text};

use crate::model::State;
use crate::theme::{self, Palette};
use crate::view::keyboard;
use crate::view::widgets::{self, BODY, CODE, GLYPH, STROKE, TAB};

pub const WIDTH: f32 = 320.0;
const HANDLE_WIDTH: f32 = 34.0;
const HANDLE_HEIGHT: f32 = 132.0;

pub fn handle(p: Palette, window: (f32, f32)) -> El {
    let look = theme::handle();
    look.shadows
        .into_iter()
        .fold(
            col()
                .key("live-test-handle")
                .role("button")
                .label("Open the live test")
                .help("Live test")
                .absolute(window.0 - HANDLE_WIDTH, (window.1 - HANDLE_HEIGHT) / 2.0)
                .size(HANDLE_WIDTH, HANDLE_HEIGHT)
                .corners([12.0, 0.0, 0.0, 12.0])
                .fill(look.stops[1].1)
                .linear_gradient(FRAC_PI_2, look.stops)
                .gap(12.0)
                .items_center()
                .justify_center()
                .hover_brightness(1.4)
                .on_press(widgets::press(|s: &mut State| s.open_live_test())),
            El::box_shadow,
        )
        .child(widgets::dot("dot", p.muted))
        .child(
            el().key("words").size(14.0, 76.0).center().child(
                text("LIVE TEST")
                    .key("title")
                    .font(TAB)
                    .color(theme::control_ink())
                    .rotate(-FRAC_PI_2),
            ),
        )
}

pub fn drawer(s: &State, p: Palette) -> El {
    let look = theme::drawer();
    look.shadows
        .into_iter()
        .fold(
            col()
                .key("live-test")
                .w(WIDTH)
                .h_full()
                .pt(30.0)
                .px(28.0)
                .pb(28.0)
                .fill(look.stops[1].1)
                .linear_gradient(PI, look.stops),
            El::box_shadow,
        )
        .child(head(s, p))
        .children((!s.tester.listening).then(|| {
            text("Another app has the keyboard. Click anywhere in this window to test keys here.")
                .key("paused")
                .pt(14.0)
                .font(BODY)
                .color(p.warn)
                .wrap()
        }))
        .child(
            text("Press keys on the keyboard. Held keys light up on the left.")
                .key("hint")
                .pt(14.0)
                .pb(18.0)
                .font(BODY)
                .color(p.muted)
                .wrap(),
        )
        .child(strokes(s, p))
}

fn head(s: &State, p: Palette) -> El {
    row()
        .key("head")
        .w_full()
        .gap(10.0)
        .items_center()
        .child(if s.tester.listening {
            widgets::lit_dot("listening", p)
        } else {
            widgets::dot("listening", p.faint)
        })
        .child(text("LIVE TEST").key("title").font(TAB).color(p.text))
        .child(row().key("spacer").grow(1.0))
        .child(widgets::link("clear", "Clear", None, p, |s: &mut State| {
            s.tester.clear()
        }))
        .child(
            row()
                .key("close")
                .role("button")
                .label("Close the live test")
                .help("Close the live test")
                .size(28.0, 28.0)
                .center()
                .radius(14.0)
                .box_shadow(theme::ring(0x2a2a2aff))
                .hover_fill(p.raised)
                .on_press(widgets::press(|s: &mut State| s.close_live_test()))
                .child(icon(&widgets::CHEVRON_RIGHT, 10.0).color(theme::control_ink())),
        )
}

fn strokes(s: &State, p: Palette) -> El {
    let list = col()
        .key("strokes")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .border_sides([1.0, 0.0, 0.0, 0.0], p.rule)
        .scroll(ScrollSpec { stick_bottom: false });
    if s.tester.strokes.is_empty() {
        return list.child(
            text(
                "Fn never reaches the computer, so it lights up only together with a key from the Fn layer.",
            )
            .key("fn-note")
            .pt(14.0)
            .font(BODY)
            .color(p.faint)
            .wrap(),
        );
    }
    list.children(s.tester.strokes.iter().enumerate().map(|(i, stroke)| {
        let (glyph, colour) = match &stroke.text {
            Some(typed) => (typed.clone(), p.text),
            None => (stroke.mods.clone(), p.faint),
        };
        row()
            .key(format!("stroke-{i}"))
            .w_full()
            .py(12.0)
            .gap(14.0)
            .items_center()
            .border_sides([0.0, 0.0, 1.0, 0.0], p.rule)
            .opacity((1.0 - i as f32 * 0.2).max(0.25))
            .child(text(glyph).key("text").w(26.0).font(GLYPH).color(colour))
            .child(
                text(with_mods(&stroke.mods, &stroke.code, landed_on(s, &stroke.code)))
                    .key("key")
                    .grow(1.0)
                    .min_w(0.0)
                    .font(STROKE)
                    .color(p.text)
                    .truncate(),
            )
            .child(text(stroke.code.clone()).key("code").font(CODE).color(p.faint))
    }))
}

fn with_mods(mods: &str, code: &str, key: String) -> String {
    let modifier = ["Alt", "Shift", "Control", "Meta"]
        .iter()
        .any(|m| code.starts_with(m));
    if mods.is_empty() || modifier {
        key
    } else {
        format!("{mods} + {key}")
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
