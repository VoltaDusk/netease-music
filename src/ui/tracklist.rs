use crate::app::CloudMusicApp;
use crate::models::Song;
use gpui::{Context, FontWeight, MouseButton, MouseDownEvent, div, prelude::*, px, svg};

impl CloudMusicApp {
    pub fn render_tracklist(
        &mut self,
        title: &str,
        subtitle: &str,
        songs: &[Song],
        empty_text: &str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.theme;
        let songs_for_all = songs.to_vec();

        let mut page = div()
            .w_full()
            .max_w(px(1120.0))
            .mx_auto()
            .p(px(28.0))
            .flex()
            .flex_col()
            .gap(px(22.0))
            .child(
                div()
                    .pb(px(16.0))
                    .border_b_1()
                    .border_color(t.border)
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(22.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.text_primary)
                                    .child(title.to_string()),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(t.text_muted)
                                    .child(subtitle.to_string()),
                            ),
                    )
                    .when(!songs.is_empty(), |el| {
                        el.child(
                            div()
                                .id("tracklist-play-all")
                                .h(px(36.0))
                                .px(px(20.0))
                                .rounded(px(9.0))
                                .bg(t.accent)
                                .text_color(t.accent_text)
                                .shadow_sm()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .text_size(px(12.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .cursor_pointer()
                                .hover(|s| s.bg(t.accent_hover))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                        if let Some(first) = songs_for_all.first().cloned() {
                                            this.play_song(first, Some(songs_for_all.clone()), cx);
                                        }
                                    }),
                                )
                                .child(svg().path("icons/play.svg").size(px(14.0)).text_color(t.accent_text))
                                .child("播放全部"),
                        )
                    }),
            );

        if songs.is_empty() {
            page = page.child(
                div()
                    .py(px(96.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(12.0))
                    .child(svg().path("icons/music.svg").size(px(36.0)).text_color(t.text_subtle))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(t.text_secondary)
                            .child(empty_text.to_string()),
                    ),
            );
        } else {
            page = page.child(self.render_song_table(songs, "tracklist-row", cx));
        }

        page
    }
}
