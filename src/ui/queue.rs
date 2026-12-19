use crate::app::CloudMusicApp;
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ScrollWheelEvent, div, prelude::*, px, rgba,
    svg,
};

impl CloudMusicApp {
    pub fn render_queue_drawer(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let songs = self.playlist.clone();
        let current_song_id = self.current_song.as_ref().map(|s| s.id);
        let is_playing = self.is_playing;

        div()
            .id("queue-drawer")
            .absolute()
            .top(px(46.0))
            .bottom(px(80.0))
            .right_0()
            .w(px(320.0))
            .bg(t.popover_bg)
            .border_l_1()
            .border_color(t.border)
            .shadow_lg()
            .flex()
            .flex_col()
            .occlude()
            .on_scroll_wheel(|_: &ScrollWheelEvent, _, cx| {
                cx.stop_propagation();
            })
            .on_mouse_down_out(cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                if !this.queue_btn_bounds.get().contains(&ev.position) && this.is_queue_open {
                    this.is_queue_open = false;
                    cx.notify();
                }
            }))
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            // Header
            .child(
                div()
                    .h(px(54.0))
                    .px(px(16.0))
                    .border_b_1()
                    .border_color(t.border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(t.text_primary)
                                    .child("当前播放队列"),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(t.text_muted)
                                    .child(format!("({} 首)", songs.len())),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(8.0))
                            .when(!songs.is_empty(), |el| {
                                el.child(
                                    div()
                                        .id("queue-clear-btn")
                                        .flex()
                                        .items_center()
                                        .gap(px(4.0))
                                        .px(px(6.0))
                                        .py(px(4.0))
                                        .rounded(px(6.0))
                                        .text_size(px(11.0))
                                        .text_color(t.text_muted)
                                        .hover(|s| s.text_color(t.accent).bg(t.card_hover))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                this.clear_queue(cx);
                                            }),
                                        )
                                        .child(
                                            svg()
                                                .path("icons/trash.svg")
                                                .size(px(13.0))
                                                .text_color(t.text_muted),
                                        )
                                        .child("清空"),
                                )
                            })
                            .child(
                                div()
                                    .id("queue-close-btn")
                                    .p(px(5.0))
                                    .rounded(px(7.0))
                                    .text_color(t.text_muted)
                                    .hover(|s| s.text_color(t.text_primary).bg(t.card_hover))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.is_queue_open = false;
                                            cx.notify();
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path("icons/x.svg")
                                            .size(px(15.0))
                                            .text_color(t.text_secondary),
                                    ),
                            ),
                    ),
            )
            // Scrollable Track List
            .child(
                div()
                    .id("queue-scroll")
                    .track_scroll(&self.queue_scroll)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(8.0))
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .when(songs.is_empty(), |el| {
                        el.child(
                            div()
                                .py(px(80.0))
                                .flex()
                                .justify_center()
                                .text_size(px(12.0))
                                .text_color(t.text_muted)
                                .child("播放列表为空"),
                        )
                    })
                    .children(songs.into_iter().enumerate().map(|(idx, song)| {
                        let active = current_song_id == Some(song.id);
                        let s_play = song.clone();
                        div()
                            .id(("queue-item", idx))
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .p(px(8.0))
                            .rounded(px(9.0))
                            .bg(if active {
                                t.accent_soft
                            } else {
                                rgba(0x00000000).into()
                            })
                            .text_color(if active { t.accent } else { t.text_secondary })
                            .hover(|s| s.bg(t.card_hover))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                    this.toggle_song_playback(s_play.clone(), None, cx);
                                }),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .flex_1()
                                    .min_w_0()
                                    .pr(px(8.0))
                                    .child(
                                        div()
                                            .w(px(18.0))
                                            .flex_shrink_0()
                                            .text_size(px(10.5))
                                            .text_color(if active { t.accent } else { t.text_muted })
                                            .child(if active && is_playing {
                                                svg()
                                                    .path("icons/pause.svg")
                                                    .size(px(12.0))
                                                    .text_color(t.accent)
                                                    .into_any_element()
                                            } else {
                                                div()
                                                    .child(format!("{:02}", idx + 1))
                                                    .into_any_element()
                                            }),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .font_weight(if active {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .child(song.name.clone()),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.5))
                                                    .text_color(t.text_muted)
                                                    .overflow_hidden()
                                                    .whitespace_nowrap()
                                                    .child(song.artist_names()),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id(("queue-rm", idx))
                                    .p(px(4.0))
                                    .rounded(px(5.0))
                                    .text_color(t.text_muted)
                                    .hover(|s| s.text_color(t.accent).bg(t.card_active))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                            this.remove_from_queue(idx, cx);
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path("icons/x.svg")
                                            .size(px(13.0))
                                            .text_color(t.text_muted),
                                    ),
                            )
                    })),
            )
    }
}
