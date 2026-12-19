use crate::app::CloudMusicApp;
use crate::models::{NavView, Song, format_duration_ms};
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, div, img, prelude::*, px, rgba,
    svg,
};

impl CloudMusicApp {
    pub fn render_playlist_detail(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let pl = self
            .detail_playlist
            .clone()
            .or_else(|| self.selected_playlist.clone());
        let tracks = self.detail_tracks.clone();

        let cover_img = pl
            .as_ref()
            .map(|p| self.image_for(&p.cover_img_url, cx))
            .unwrap_or_else(|| self.images.fallback());
        let creator_avatar = pl
            .as_ref()
            .and_then(|p| p.creator.as_ref())
            .map(|c| self.image_for(&c.avatar_url, cx));

        let mut page = div()
            .w_full()
            .max_w(px(1120.0))
            .mx_auto()
            .p(px(28.0))
            .flex()
            .flex_col()
            .gap(px(22.0))
            // Back button
            .child(
                div().flex().child(
                    div()
                        .id("pl-back-btn")
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .px(px(10.0))
                        .py(px(6.0))
                        .rounded(px(7.0))
                        .text_size(px(12.0))
                        .text_color(t.text_secondary)
                        .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                if this.can_go_back() {
                                    this.go_back(cx);
                                } else {
                                    this.navigate_to(NavView::Discover, None, None, cx);
                                }
                            }),
                        )
                        .child(
                            svg()
                                .path("icons/arrow-left.svg")
                                .size(px(14.0))
                                .text_color(t.text_secondary),
                        )
                        .child("返回"),
                ),
            );

        if let Some(playlist) = pl {
            let tracks_for_play = tracks.clone();
            page = page.child(
                div()
                    .w_full()
                    .p(px(26.0))
                    .rounded(px(18.0))
                    .bg(t.card_bg)
                    .border_1()
                    .border_color(t.border)
                    .shadow_sm()
                    .flex()
                    .items_start()
                    .gap(px(26.0))
                    .child(
                        div()
                            .size(px(164.0))
                            .rounded(px(12.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(t.border)
                            .bg(t.card_hover)
                            .shadow_md()
                            .flex_shrink_0()
                            .child(img(cover_img).size_full().object_fit(ObjectFit::Cover)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .min_h(px(164.0))
                            .flex()
                            .flex_col()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div().flex().child(
                                            div()
                                                .px(px(8.5))
                                                .py(px(2.0))
                                                .rounded(px(999.0))
                                                .bg(t.accent_soft)
                                                .border_1()
                                                .border_color(t.accent_border)
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(t.accent)
                                                .child(if playlist.is_album { "专辑" } else { "精选歌单" }),
                                        ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(21.0))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text_primary)
                                            .child(playlist.name.clone()),
                                    )
                                    .when_some(playlist.creator.as_ref(), |el, creator| {
                                        el.child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(8.0))
                                                .text_size(px(12.0))
                                                .text_color(t.text_muted)
                                                .when_some(creator_avatar.clone(), |d, av| {
                                                    d.child(
                                                        div()
                                                            .size(px(20.0))
                                                            .rounded(px(999.0))
                                                            .overflow_hidden()
                                                            .border_1()
                                                            .border_color(t.border)
                                                            .child(
                                                                img(av)
                                                                    .size_full()
                                                                    .object_fit(ObjectFit::Cover),
                                                            ),
                                                    )
                                                })
                                                .child(
                                                    div()
                                                        .text_color(t.text_secondary)
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .child(creator.nickname.clone()),
                                                )
                                                .child("·")
                                                .child(format!("{} 首歌曲", tracks.len())),
                                        )
                                    })
                                    .when_some(playlist.description.clone().filter(|d| !d.is_empty()), |el, desc| {
                                        el.child(
                                            div()
                                                .text_size(px(12.0))
                                                .text_color(t.text_muted)
                                                .max_h(px(38.0))
                                                .overflow_hidden()
                                                .child(desc),
                                        )
                                    }),
                            )
                            .child(
                                div().pt(px(12.0)).flex().child(
                                    div()
                                        .id("pl-play-all")
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .h(px(36.0))
                                        .px(px(20.0))
                                        .rounded(px(9.0))
                                        .bg(t.accent)
                                        .text_color(t.accent_text)
                                        .shadow_sm()
                                        .text_size(px(12.5))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .cursor_pointer()
                                        .hover(|s| s.bg(t.accent_hover))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                if let Some(first) = tracks_for_play.first().cloned() {
                                                    this.play_song(
                                                        first,
                                                        Some(tracks_for_play.clone()),
                                                        cx,
                                                    );
                                                }
                                            }),
                                        )
                                        .child(
                                            svg()
                                                .path("icons/play.svg")
                                                .size(px(14.0))
                                                .text_color(t.accent_text),
                                        )
                                        .child("播放全部"),
                                ),
                            ),
                    ),
            );
        }

        if self.is_loading_detail {
            page = page.child(
                div()
                    .py(px(40.0))
                    .text_size(px(12.0))
                    .text_color(t.text_muted)
                    .child("正在加载曲目列表..."),
            );
        } else {
            page = page.child(self.render_song_table(&tracks, "pl-row", cx));
        }

        page
    }

    /// Reusable 5-column Song Table (Index / Title+Cover / Artist / Album / Like+Duration)
    pub fn render_song_table(
        &mut self,
        songs: &[Song],
        id_prefix: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.theme;
        let current_song_id = self.current_song.as_ref().map(|s| s.id);
        let is_playing = self.is_playing;
        let all_songs = songs.to_vec();
        let total_count = songs.len();
        let visible_count = total_count.min(self.tracklist_visible_limit);
        let visible_songs = &songs[..visible_count];

        let covers: Vec<_> = visible_songs
            .iter()
            .map(|s| self.image_for(&s.al.pic_url, cx))
            .collect();

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(4.0))
            // Table Header
            .child(
                div()
                    .w_full()
                    .px(px(12.0))
                    .py(px(8.0))
                    .border_b_1()
                    .border_color(t.border)
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .text_size(px(11.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(t.text_muted)
                    .child(div().w(px(36.0)).child("#"))
                    .child(div().flex_1().min_w(px(180.0)).child("标题"))
                    .child(div().w(px(160.0)).child("艺人"))
                    .child(div().w(px(150.0)).child("专辑"))
                    .child(
                        div()
                            .w(px(76.0))
                            .flex()
                            .justify_end()
                            .child(
                                svg()
                                    .path("icons/clock.svg")
                                    .size(px(14.0))
                                    .text_color(t.text_muted),
                            ),
                    ),
            )
            // Rows
            .children(
                visible_songs
                    .iter()
                    .zip(covers.into_iter())
                    .enumerate()
                    .map(|(idx, (song, cover))| {
                        let active = current_song_id == Some(song.id);
                        let liked = self.is_liked(song.id);
                        let s_play = song.clone();
                        let s_like = song.clone();
                        let list_clone = all_songs.clone();
                        let sid = song.id;

                        div()
                            .id((id_prefix, idx))
                            .relative()
                            .w_full()
                            .h(px(54.0))
                            .px(px(12.0))
                            .rounded(px(10.0))
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .bg(if active {
                                t.accent_soft
                            } else {
                                rgba(0x00000000).into()
                            })
                            .hover(move |s| {
                                if active {
                                    s.bg(t.accent_soft)
                                } else {
                                    s.bg(t.card_hover)
                                }
                            })
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                    this.toggle_song_playback(
                                        s_play.clone(),
                                        Some(list_clone.clone()),
                                        cx,
                                    );
                                }),
                            )
                            .when(active, |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .left_0()
                                        .top(px(12.0))
                                        .bottom(px(12.0))
                                        .w(px(3.0))
                                        .rounded_r(px(99.0))
                                        .bg(t.accent),
                                )
                            })
                            // Index / playing soundwave indicator
                            .child(
                                div()
                                    .w(px(36.0))
                                    .flex()
                                    .items_center()
                                    .text_size(px(12.0))
                                    .font_weight(if active {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::NORMAL
                                    })
                                    .text_color(if active { t.accent } else { t.text_muted })
                                    .child(if active && is_playing {
                                        div()
                                            .flex()
                                            .items_end()
                                            .gap(px(2.0))
                                            .h(px(12.0))
                                            .child(div().w(px(2.5)).h(px(7.0)).rounded_full().bg(t.accent))
                                            .child(div().w(px(2.5)).h(px(12.0)).rounded_full().bg(t.accent))
                                            .child(div().w(px(2.5)).h(px(5.0)).rounded_full().bg(t.accent))
                                            .into_any_element()
                                    } else {
                                        div()
                                            .child(format!("{:02}", idx + 1))
                                            .into_any_element()
                                    }),
                            )
                            // Cover & Title
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(180.0))
                                    .flex()
                                    .items_center()
                                    .gap(px(12.0))
                                    .overflow_hidden()
                                    .child(
                                        div()
                                            .size(px(38.0))
                                            .rounded(px(7.0))
                                            .overflow_hidden()
                                            .border_1()
                                            .border_color(t.border_subtle)
                                            .flex_shrink_0()
                                            .child(img(cover).size_full().object_fit(ObjectFit::Cover)),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .text_size(px(13.0))
                                            .font_weight(if active {
                                                FontWeight::SEMIBOLD
                                            } else {
                                                FontWeight::MEDIUM
                                            })
                                            .text_color(if active {
                                                t.accent
                                            } else {
                                                t.text_primary
                                            })
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(song.name.clone()),
                                    ),
                            )
                            // Artist
                            .child(
                                div()
                                    .w(px(160.0))
                                    .text_size(px(12.0))
                                    .text_color(t.text_muted)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(song.artist_names()),
                            )
                            // Album
                            .child(
                                div()
                                    .w(px(150.0))
                                    .text_size(px(12.0))
                                    .text_color(t.text_muted)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(song.al.name.clone()),
                            )
                            // Like & Duration
                            .child(
                                div()
                                    .w(px(76.0))
                                    .flex()
                                    .items_center()
                                    .justify_end()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .id(gpui::SharedString::from(format!(
                                                "{}-like-{}",
                                                id_prefix, idx
                                            )))
                                            .p(px(4.0))
                                            .cursor_pointer()
                                            .text_color(if liked { t.accent } else { t.text_muted })
                                            .hover(|s| s.text_color(t.accent))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                    this.toggle_like(sid, Some(s_like.clone()), cx);
                                                    cx.stop_propagation();
                                                }),
                                            )
                                            .child(
                                                svg()
                                                    .path(if liked {
                                                        "icons/heart-filled.svg"
                                                    } else {
                                                        "icons/heart.svg"
                                                    })
                                                    .size(px(14.0))
                                                    .text_color(if liked {
                                                        t.accent
                                                    } else {
                                                        t.text_muted
                                                    }),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(t.text_muted)
                                            .child(format_duration_ms(song.dt)),
                                    ),
                            )
                    }),
            )
            .when(total_count > visible_count, |el| {
                let remaining = total_count - visible_count;
                el.child(
                    div().pt(px(12.0)).pb(px(8.0)).flex().justify_center().child(
                        div()
                            .id(gpui::SharedString::from(format!("{}-load-more", id_prefix)))
                            .px(px(18.0))
                            .py(px(8.0))
                            .rounded(px(8.0))
                            .bg(t.card_bg)
                            .border_1()
                            .border_color(t.border)
                            .text_size(px(12.0))
                            .text_color(t.text_secondary)
                            .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    this.tracklist_visible_limit += 60;
                                    cx.notify();
                                }),
                            )
                            .child(format!(
                                "加载更多曲目（已显示 {} / {}，剩余 {} 首）",
                                visible_count, total_count, remaining
                            )),
                    ),
                )
            })
    }
}
