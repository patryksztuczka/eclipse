use rune::tok::{self, type_};
use rune::{AppSpec, Cx, El, col, text};

#[derive(Default)]
struct State;

fn view(_: &State, cx: &mut Cx<State>) -> El {
    let t = tok::theme(cx.system_dark());
    col()
        .w_full()
        .h_full()
        .center()
        .fill(t.bg)
        .child(text("Onionite").font(type_::TITLE).color(t.text))
}

fn main() {
    rune::run(AppSpec::new("Onionite", (640.0, 400.0), State::default, view));
}
