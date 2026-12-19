use crate::app::CloudMusicApp;
use crate::models::NavView;
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, Window, WindowControlArea, div, prelude::*,
    px, rgba, svg,
};

impl CloudMusicApp {
    pub fn render_titlebar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let is_maximized = window.is_maximized();
        let is_album = self
            .selected_playlist
            .as_ref()
            .map(|p| p.is_album)
            .unwrap_or(false);
        let title_str = self.current_view.title(is_album);
        let playlist_title = if self.current_view == NavView::PlaylistDetail {
            self.selected_playlist.as_ref().map(|p| p.name.clone())
        } else {
            None
        };
        let can_back = self.can_go_back();
        let can_forward = self.can_go_forward();

        div()
            .id("app-titlebar")
            .h(px(46.0))
            .w_full()
            .px(px(16.0))
            .flex()
            .items_center()
            .justify_between()
            .border_b_1()
            .border_color(t.border_subtle)
            .bg(t.app_bg)
            .flex_shrink_0()
            // Left: Navigation pills (clickable buttons — outside Drag area)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(2.0))
                    .p(px(2.5))
                    .rounded(px(999.0))
                    .bg(t.card_bg)
                    .border_1()
                    .border_color(t.border)
                    .flex_shrink_0()
                    .child(
                        div()
                            .id("nav-back-btn")
                            .size(px(24.0))
                            .rounded(px(999.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(if can_back { t.text_secondary } else { t.text_subtle })
                            .when(can_back, |el| {
                                el.cursor_pointer()
                                    .hover(|s| s.text_color(t.text_primary).bg(t.card_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.go_back(cx);
                                        }),
                                    )
                            })
                            .child(
                                svg()
                                    .path("icons/chevron-left.svg")
                                    .size(px(14.0))
                                    .text_color(if can_back {
                                        t.text_secondary
                                    } else {
                                        t.text_subtle
                                    }),
                            ),
                    )
                    .child(div().w(px(1.0)).h(px(12.0)).bg(t.border_subtle))
                    .child(
                        div()
                            .id("nav-forward-btn")
                            .size(px(24.0))
                            .rounded(px(999.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(if can_forward { t.text_secondary } else { t.text_subtle })
                            .when(can_forward, |el| {
                                el.cursor_pointer()
                                    .hover(|s| s.text_color(t.text_primary).bg(t.card_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.go_forward(cx);
                                        }),
                                    )
                            })
                            .child(
                                svg()
                                    .path("icons/chevron-right.svg")
                                    .size(px(14.0))
                                    .text_color(if can_forward {
                                        t.text_secondary
                                    } else {
                                        t.text_subtle
                                    }),
                            ),
                    ),
            )
            // Center + Breadcrumb: Full Native Windows Drag & Double-Click Maximize Area
            // Note: Do NOT attach on_mouse_down here so Windows WM_NCLBUTTONDOWN/HTCAPTION handles dragging natively!
            .child(
                div()
                    .id("titlebar-drag-surface")
                    .flex_1()
                    .h_full()
                    .min_w(px(40.0))
                    .px(px(14.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .overflow_hidden()
                    .window_control_area(WindowControlArea::Drag)
                    .child(div().size(px(5.0)).rounded_full().bg(t.accent).flex_shrink_0())
                    .child(
                        div()
                            .text_size(px(12.5))
                            .font_weight(if playlist_title.is_some() {
                                FontWeight::MEDIUM
                            } else {
                                FontWeight::SEMIBOLD
                            })
                            .text_color(if playlist_title.is_some() {
                                t.text_muted
                            } else {
                                t.text_primary
                            })
                            .flex_shrink_0()
                            .child(title_str),
                    )
                    .when_some(playlist_title, |el, name| {
                        el.child(
                            div()
                                .text_size(px(12.0))
                                .text_color(t.text_subtle)
                                .flex_shrink_0()
                                .child("›"),
                        )
                        .child(
                            div()
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary)
                                .max_w(px(340.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(name),
                        )
                    }),
            )
            // Right: Native Windows Window Controls (Min / Max-Restore / Close via WindowControlArea)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(3.0))
                    .flex_shrink_0()
                    .child(
                        div()
                            .id("win-minimize")
                            .w(px(36.0))
                            .h(px(28.0))
                            .rounded(px(7.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .window_control_area(WindowControlArea::Min)
                            .hover(|s| s.bg(t.card_hover))
                            .child(svg().path("icons/minus.svg").size(px(14.0)).text_color(t.text_secondary)),
                    )
                    .child(
                        div()
                            .id("win-maximize")
                            .w(px(36.0))
                            .h(px(28.0))
                            .rounded(px(7.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .window_control_area(WindowControlArea::Max)
                            .hover(|s| s.bg(t.card_hover))
                            .child(
                                svg()
                                    .path(if is_maximized {
                                        "icons/restore.svg"
                                    } else {
                                        "icons/square.svg"
                                    })
                                    .size(px(12.5))
                                    .text_color(t.text_secondary),
                            ),
                    )
                    .child(
                        div()
                            .id("win-close")
                            .w(px(36.0))
                            .h(px(28.0))
                            .rounded(px(7.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .window_control_area(WindowControlArea::Close)
                            .hover(|s| s.bg(rgba(0xe64348ff)))
                            .child(svg().path("icons/x.svg").size(px(15.0)).text_color(t.text_secondary)),
                    ),
            )
    }
}
