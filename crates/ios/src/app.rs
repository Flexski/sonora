use gpui::{App, Context, Window, WindowOptions, div, prelude::*, rgb};

struct Smoke {
    taps: u32,
}

impl Render for Smoke {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let insets = window.insets().effective();
        div()
            .id("root")
            .size_full()
            .pt(insets.top)
            .pr(insets.right)
            .pb(insets.bottom)
            .pl(insets.left)
            .bg(rgb(0x14141f))
            .text_color(rgb(0xffffff))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_4()
            .on_click(cx.listener(|this, _, _, cx| {
                this.taps += 1;
                cx.notify();
            }))
            .child(div().text_2xl().child("Sonora on iOS"))
            .child(
                div()
                    .px_6()
                    .py_3()
                    .rounded_xl()
                    .bg(rgb(0x7c5cff))
                    .child(format!("Taps: {}", self.taps)),
            )
            .child(
                div()
                    .text_color(rgb(0x9a9ab0))
                    .child("Tap anywhere. The coloured area fills the screen."),
            )
    }
}

pub fn run() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_, cx| {
            cx.new(|_| Smoke { taps: 0 })
        })
        .expect("failed to open the window");
        cx.activate(true);
    });
}
