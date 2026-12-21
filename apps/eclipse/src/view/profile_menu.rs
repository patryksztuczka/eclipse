use std::f32::consts::PI;

use eclipse_protocol::Profile;
use rune::{Align, El, Icon, Side, TextStyle, Tx, col, el, icon, row, text};

use super::widgets::{self, LABEL};
use crate::model::State;
use crate::theme::{self, Palette};

pub const TRIGGER: &str = "profile-switch";
pub const MENU: &str = "profile-menu";

const NAME: TextStyle = TextStyle::new(15.0, 600.0).lh(20.0);
const IDLE_NAME: TextStyle = TextStyle::new(15.0, 500.0).lh(20.0);
const PLUS: TextStyle = TextStyle::new(15.0, 400.0).lh(20.0);
const NEW: TextStyle = TextStyle::new(14.0, 500.0).lh(20.0);

static PENCIL: Icon = Icon {
    name: "pencil",
    view: 13.0,
    body: r#"<path d="M8.6 2.1l2.3 2.3M2 11l.6-2.9 6.6-6.6a1 1 0 0 1 1.4 0l.9.9a1 1 0 0 1 0 1.4L4.9 10.4 2 11z" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" stroke-linejoin="round"/>"#,
};

pub fn view(s: &State, p: Palette) -> El {
    let look = theme::menu();
    let in_use = s.profiles_in_use();
    let free = Profile::ALL.len() - in_use.len();
    let menu = col()
        .key(MENU)
        .role("menu")
        .label("Profiles")
        .anchored_fit(TRIGGER, Side::Bottom, Align::End, 10.0)
        .modal_tx(true, |s: &mut State, tx: &mut Tx| {
            s.close_dialog();
            widgets::settle(s, tx);
        })
        .focus_group()
        .w(280.0)
        .padding(8.0)
        .radius(16.0)
        .fill(look.stops[1].1)
        .linear_gradient(PI, look.stops)
        .child(
            text(format!("On the keyboard · {} of {}", in_use.len(), Profile::ALL.len()).to_uppercase())
                .key("count")
                .pt(8.0)
                .pb(10.0)
                .px(10.0)
                .font(LABEL)
                .color(p.faint),
        )
        .children(in_use.into_iter().map(|profile| entry(s, profile, &look, p)))
        .child(
            col()
                .key("hairline")
                .w_full()
                .py(8.0)
                .px(10.0)
                .child(el().key("rule").w_full().h(1.0).fill(p.rule)),
        )
        .child(new_profile(free > 0 && s.writable(), free, &look, p));
    look.shadows.into_iter().fold(menu, El::box_shadow)
}

fn entry(s: &State, profile: Profile, look: &theme::Menu, p: Palette) -> El {
    let n = profile.number();
    let name = s.settings.profile_name(profile);
    let active = s.active() == Some(profile);
    let editing = s.editing == profile;
    let dot = if active {
        widgets::lit_dot("dot", p)
    } else {
        el().key("dot").size(6.0, 6.0).radius(3.0).border(1.0, p.faint)
    };
    let pick = if editing { row().autofocus() } else { row() };
    let pick = pick
        .key("use")
        .role("menuitemradio")
        .label(name.clone())
        .checked(active)
        .focusable(true)
        .grow(1.0)
        .min_w(0.0)
        .h(46.0)
        .pl(10.0)
        .pr(12.0)
        .gap(12.0)
        .items_center()
        .on_press(widgets::press(move |s: &mut State| {
            s.close_dialog();
            s.use_profile(profile);
        }))
        .child(dot)
        .child(
            text(name.clone())
                .key("name")
                .grow(1.0)
                .min_w(0.0)
                .font(if editing { NAME } else { IDLE_NAME })
                .color(if editing { p.text } else { look.idle }),
        )
        .children(active.then(|| text("ACTIVE").key("active").font(LABEL).color(p.muted)));
    let pencil = row()
        .key("edit")
        .role("menuitem")
        .label(format!("Edit {name}"))
        .focusable(true)
        .size(26.0, 26.0)
        .center()
        .radius(8.0)
        .on_press(widgets::press(move |s: &mut State| s.edit_profile(profile)))
        .child(icon(&PENCIL, 13.0).color(if editing { p.text } else { p.faint }));
    let pencil = if editing {
        pencil.fill(look.button).box_shadow(look.button_ring)
    } else {
        pencil.hover_fill(look.button)
    };
    let entry = row()
        .key(format!("profile-{n}"))
        .w_full()
        .pr(10.0)
        .items_center()
        .radius(10.0)
        .child(pick)
        .child(pencil);
    if editing {
        entry.fill(look.row)
    } else {
        entry.hover_fill(look.row)
    }
}

fn new_profile(enabled: bool, free: usize, look: &theme::Menu, p: Palette) -> El {
    let ink = |on: rune::Color| if enabled { on } else { p.faint };
    let item = row()
        .key("new")
        .role("menuitem")
        .label("New profile")
        .focusable(enabled)
        .disabled(!enabled)
        .w_full()
        .h(40.0)
        .px(10.0)
        .gap(12.0)
        .items_center()
        .radius(10.0)
        .child(
            text("+")
                .key("plus")
                .w(6.0)
                .font(PLUS)
                .color(ink(p.muted))
                .align(Align::Center),
        )
        .child(
            text("New profile")
                .key("words")
                .grow(1.0)
                .min_w(0.0)
                .font(NEW)
                .color(ink(p.soft)),
        )
        .child(
            text(format!("{free} FREE"))
                .key("free")
                .font(LABEL)
                .color(p.cap_edge),
        );
    if enabled {
        item.hover_fill(look.row)
            .on_press(widgets::press(|s: &mut State| s.new_profile()))
    } else {
        item
    }
}
