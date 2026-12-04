use gpui::{
    AppContext, InteractiveElement, ParentElement, Render, StatefulInteractiveElement, Styled,
    TitlebarOptions, Window, WindowDecorations, WindowOptions, div, prelude::*, px, rems, rgb,
};

fn main() {
    gpui_platform::application().run(|cx| {
        nahara_ui_toolkit::init(cx).unwrap();

        cx.open_window(
            WindowOptions {
                app_id: Some("vn.io.nahara.uitoolkit.demo.basic".into()),
                window_decorations: Some(WindowDecorations::Client),
                titlebar: Some(TitlebarOptions {
                    title: Some("Nahara's UI Toolkit Demo - Basic".into()),
                    ..Default::default()
                }),
                app_owns_titlebar_drag: true,
                ..Default::default()
            },
            |window, cx| {
                println!("build root view");
                window.set_rem_size(px(12.0));
                cx.new(|_| Basic)
            },
        )
        .expect("failed to open window");

        cx.activate(true);
    });
}

struct Basic;

impl Render for Basic {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .font_family("Inter")
            .line_height(px(1.0))
            .bg(rgb(0xFFFFFF))
            .flex()
            .flex_row()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("button")
                    .h(rems(2.0))
                    .p(rems(0.1))
                    .border(px(1.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .border_color(rgb(0xE0E0E0))
                    .bg(rgb(0xFFFFFF))
                    .hover(|s| s.border_color(rgb(0x808080)).bg(rgb(0xF0F0F0)))
                    .active(|s| s.border_color(rgb(0x404040)).bg(rgb(0xE0E0E0)))
                    .child(
                        div()
                            .px(rems(0.4))
                            .child(format!("Scale factor: {}%", window.scale_factor() * 100.0)),
                    ),
            )
    }
}
