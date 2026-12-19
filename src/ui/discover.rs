use crate::app::CloudMusicApp;
use crate::models::{NavView, Song, format_duration_ms, format_play_count};
use chrono::{Datelike, Local, Timelike};
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, div, img, prelude::*, px, rgba,
    svg,
};
use std::collections::HashSet;

impl CloudMusicApp {
    pub fn render_discover(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let now = Local::now();
        let weekdays = ["星期一", "星期二", "星期三", "星期四", "星期五", "星期六", "星期日"];
        let weekday = weekdays[now.weekday().num_days_from_monday() as usize];
        let date_label = format!("{}月{}日 {}", now.month(), now.day(), weekday);
        let greeting = match now.hour() {
            0..=5 => "夜深了",
            6..=10 => "早上好",
            11..=13 => "中午好",
            14..=17 => "下午好",
            _ => "晚上好",
        };

        let featured_songs: Vec<Song> = if !self.history.is_empty() {
            self.history.iter().take(8).cloned().collect()
        } else {
            self.discover_newsongs.iter().take(8).cloned().collect()
        };

        let mut seen_artists = HashSet::new();
        let mut artist_list = Vec::new();
        for s in featured_songs.iter().take(4) {
            for a in &s.ar {
                if seen_artists.insert(a.name.clone()) && artist_list.len() < 3 {
                    artist_list.push(a.name.clone());
                }
            }
        }
        let hero_desc = if artist_list.is_empty() {
            "根据你的收听记录整理的每日曲目".to_string()
        } else {
            format!(
                "包含 {} 等 {} 首曲目",
                artist_list.join("、"),
                featured_songs.len()
            )
        };

        // Collage covers (up to 3 unique covers)
        let mut cover_urls = Vec::new();
        let mut seen_covers = HashSet::new();
        for url in featured_songs
            .iter()
            .map(|s| s.al.pic_url.as_str())
            .chain(self.discover_playlists.iter().map(|p| p.cover_img_url.as_str()))
        {
            if !url.is_empty() && seen_covers.insert(url.to_string()) && cover_urls.len() < 3 {
                cover_urls.push(url.to_string());
            }
        }
        let collage_imgs: Vec<_> = cover_urls
            .iter()
            .map(|u| self.image_for(u, cx))
            .collect();

        let playlists = self.discover_playlists.clone();
        let playlist_imgs: Vec<_> = playlists
            .iter()
            .map(|p| self.image_for(&p.cover_img_url, cx))
            .collect();

        let newsongs: Vec<Song> = self.discover_newsongs.iter().take(8).cloned().collect();
        let newsong_imgs: Vec<_> = newsongs
            .iter()
            .map(|s| self.image_for(&s.al.pic_url, cx))
            .collect();

        let toplists = self.discover_toplists.clone();
        let toplist_imgs: Vec<_> = toplists
            .iter()
            .map(|c| self.image_for(&c.cover_img_url, cx))
            .collect();
        let chart_tracks = self.discover_chart_tracks.clone();

        let is_logged_in = self.user_profile.is_some();
        let current_song_id = self.current_song.as_ref().map(|s| s.id);
        let is_playing = self.is_playing;

        let mut page = div()
            .w_full()
            .max_w(px(1120.0))
            .mx_auto()
            .px(px(28.0))
            .py(px(24.0))
            .flex()
            .flex_col()
            .gap(px(32.0));

        // 1. Header Greeting
        page = page.child(
            div()
                .flex()
                .items_end()
                .justify_between()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_muted)
                                .child(date_label),
                        )
                        .child(
                            div()
                                .text_size(px(24.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(t.text_primary)
                                .child(greeting),
                        ),
                ),
        );

        // 2. Hero Card: 每日推荐
        let featured_for_btn = featured_songs.clone();
        page = page.child(
            div()
                .w_full()
                .min_h(px(196.0))
                .rounded(px(18.0))
                .px(px(30.0))
                .py(px(26.0))
                .bg(t.card_bg)
                .border_1()
                .border_color(t.border)
                .shadow_sm()
                .flex()
                .items_center()
                .justify_between()
                .gap(px(24.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .max_w(px(460.0))
                        .child(
                            div().flex().child(
                                div()
                                    .px(px(9.0))
                                    .py(px(3.0))
                                    .rounded(px(999.0))
                                    .bg(t.accent_soft)
                                    .border_1()
                                    .border_color(t.accent_border)
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.accent)
                                    .child("✦ 每日精选"),
                            ),
                        )
                        .child(
                            div()
                                .text_size(px(25.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(t.text_primary)
                                .mt(px(10.0))
                                .child("今日精选歌单"),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(t.text_secondary)
                                .mt(px(8.0))
                                .child(hero_desc),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .mt(px(20.0))
                                .child(
                                    div()
                                        .id("hero-play-all")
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
                                                if let Some(first) = featured_for_btn.first().cloned() {
                                                    this.play_song(first, Some(featured_for_btn.clone()), cx);
                                                }
                                            }),
                                        )
                                        .child(svg().path("icons/play.svg").size(px(14.0)).text_color(t.accent_text))
                                        .child("播放全部"),
                                )
                                .when(!is_logged_in, |el| {
                                    el.child(
                                        div()
                                            .id("hero-login-sync")
                                            .h(px(36.0))
                                            .px(px(15.0))
                                            .rounded(px(9.0))
                                            .bg(t.app_bg)
                                            .border_1()
                                            .border_color(t.border)
                                            .text_color(t.text_secondary)
                                            .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                            .flex()
                                            .items_center()
                                            .gap(px(6.0))
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                    this.open_login_modal(cx);
                                                }),
                                            )
                                            .child(
                                                svg()
                                                    .path("icons/user.svg")
                                                    .size(px(14.0))
                                                    .text_color(t.text_secondary),
                                            )
                                            .child("登录同步"),
                                    )
                                }),
                        ),
                )
                .when(!collage_imgs.is_empty(), |el| {
                    el.child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.0))
                            .flex_shrink_0()
                            .children(collage_imgs.into_iter().enumerate().map(|(idx, cover)| {
                                let dim = match idx {
                                    0 => 132.0,
                                    1 => 104.0,
                                    _ => 86.0,
                                };
                                div()
                                    .size(px(dim))
                                    .rounded(px(12.0))
                                    .overflow_hidden()
                                    .border_1()
                                    .border_color(t.border)
                                    .bg(t.card_hover)
                                    .shadow_md()
                                    .when(idx == 1, |d| d.opacity(0.90))
                                    .when(idx >= 2, |d| d.opacity(0.76))
                                    .child(img(cover).size_full().object_fit(ObjectFit::Cover))
                            })),
                    )
                }),
        );

        // 3. Recommended Playlists (4-col grid)
        let mut pl_section = div().flex().flex_col().gap(px(14.0)).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(div().w(px(3.5)).h(px(15.0)).rounded_full().bg(t.accent))
                .child(
                    div()
                        .text_size(px(16.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(t.text_primary)
                        .child("推荐歌单"),
                ),
        );

        if self.is_loading_discover && playlists.is_empty() {
            pl_section = pl_section.child(
                div()
                    .text_size(px(12.0))
                    .text_color(t.text_muted)
                    .py(px(24.0))
                    .child("正在加载推荐歌单..."),
            );
        } else {
            let mut rows = div().flex().flex_col().gap(px(18.0));
            for chunk in playlists
                .iter()
                .zip(playlist_imgs.into_iter())
                .collect::<Vec<_>>()
                .chunks(4)
            {
                let mut row = div().flex().gap(px(18.0));
                for (idx_in_chunk, (pl, cover)) in chunk.iter().enumerate() {
                    let pl_open = (*pl).clone();
                    let pl_play = (*pl).clone();
                    let cover = cover.clone();
                    let play_count_str = format_play_count(pl.play_count);
                    let card_id = pl.id as usize + idx_in_chunk * 1000;
                    row = row.child(
                        div()
                            .id(("discover-pl", card_id))
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                    this.navigate_to(
                                        NavView::PlaylistDetail,
                                        Some(pl_open.clone()),
                                        None,
                                        cx,
                                    );
                                }),
                            )
                            .child(
                                div()
                                    .relative()
                                    .w_full()
                                    .h(px(172.0))
                                    .rounded(px(13.0))
                                    .overflow_hidden()
                                    .bg(t.card_bg)
                                    .border_1()
                                    .border_color(t.border)
                                    .shadow_xs()
                                    .hover(|s| s.border_color(t.border_hover))
                                    .child(img(cover).size_full().object_fit(ObjectFit::Cover))
                                    // Play count badge
                                    .child(
                                        div()
                                            .absolute()
                                            .top(px(8.0))
                                            .right(px(8.0))
                                            .px(px(7.5))
                                            .py(px(2.5))
                                            .rounded(px(999.0))
                                            .bg(rgba(0x0000007a))
                                            .flex()
                                            .items_center()
                                            .gap(px(4.0))
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgba(0xffffffff))
                                            .child(
                                                svg()
                                                    .path("icons/headphones.svg")
                                                    .size(px(10.0))
                                                    .text_color(rgba(0xffffffff)),
                                            )
                                            .child(play_count_str),
                                    )
                                    // Direct play button (Fresh white capsule + coral triangle)
                                    .child(
                                        div()
                                            .id(("discover-pl-play", card_id))
                                            .absolute()
                                            .right(px(10.0))
                                            .bottom(px(10.0))
                                            .size(px(34.0))
                                            .rounded(px(999.0))
                                            .bg(rgba(0xfffffff5))
                                            .shadow_md()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .hover(|s| s.bg(rgba(0xffffffff)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                    this.play_playlist_immediately(pl_play.clone(), cx);
                                                    cx.stop_propagation();
                                                }),
                                            )
                                            .child(
                                                svg()
                                                    .path("icons/play.svg")
                                                    .size(px(14.5))
                                                    .text_color(t.accent),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .line_height(px(19.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text_primary)
                                    .max_h(px(40.0))
                                    .overflow_hidden()
                                    .child(pl.name.clone()),
                            ),
                    );
                }
                // Fill remaining columns if fewer than 4
                for _ in chunk.len()..4 {
                    row = row.child(div().flex_1());
                }
                rows = rows.child(row);
            }
            pl_section = pl_section.child(rows);
        }
        page = page.child(pl_section);

        // 4. New Releases (2-column grid)
        let mut newsongs_rows = div().flex().flex_col().gap(px(4.0));
        let all_ns = newsongs.clone();
        for pair in newsongs
            .iter()
            .zip(newsong_imgs.into_iter())
            .enumerate()
            .collect::<Vec<_>>()
            .chunks(2)
        {
            let mut row = div().flex().gap(px(16.0));
            for (idx, (song, cover)) in pair {
                let s_play = (*song).clone();
                let s_like = (*song).clone();
                let list_clone = all_ns.clone();
                let active = current_song_id == Some(song.id);
                let liked = self.is_liked(song.id);
                let sid = song.id;

                row = row.child(
                    div()
                        .id(("discover-ns", *idx))
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .justify_between()
                        .p(px(8.0))
                        .rounded(px(8.0))
                        .bg(if active { t.card_hover } else { rgba(0x00000000).into() })
                        .hover(|s| s.bg(t.card_hover))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                this.toggle_song_playback(s_play.clone(), Some(list_clone.clone()), cx);
                            }),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(12.0))
                                .min_w_0()
                                .flex_1()
                                .pr(px(8.0))
                                .child(
                                    div()
                                        .relative()
                                        .size(px(44.0))
                                        .rounded(px(6.0))
                                        .overflow_hidden()
                                        .bg(t.card_hover)
                                        .border_1()
                                        .border_color(t.border_subtle)
                                        .flex_shrink_0()
                                        .child(img(cover.clone()).size_full().object_fit(ObjectFit::Cover))
                                        .when(active && is_playing, |d| {
                                            d.child(
                                                div()
                                                    .absolute()
                                                    .inset_0()
                                                    .bg(rgba(0x00000066))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        svg()
                                                            .path("icons/pause.svg")
                                                            .size(px(16.0))
                                                            .text_color(rgba(0xffffffff)),
                                                    ),
                                            )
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
                                                .text_size(px(13.0))
                                                .font_weight(if active {
                                                    FontWeight::SEMIBOLD
                                                } else {
                                                    FontWeight::MEDIUM
                                                })
                                                .text_color(if active { t.accent } else { t.text_primary })
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .child(song.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(t.text_muted)
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .child(format!("{} · {}", song.artist_names(), song.al.name)),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .flex_shrink_0()
                                .child(
                                    div()
                                        .id(("discover-ns-like", *idx))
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
                                        .w(px(40.0))
                                        .text_right()
                                        .text_size(px(11.5))
                                        .text_color(t.text_muted)
                                        .child(format_duration_ms(song.dt)),
                                ),
                        ),
                );
            }
            if pair.len() == 1 {
                row = row.child(div().flex_1());
            }
            newsongs_rows = newsongs_rows.child(row);
        }

        page = page.child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .child(div().w(px(3.5)).h(px(15.0)).rounded_full().bg(t.accent))
                        .child(
                            div()
                                .text_size(px(16.5))
                                .font_weight(FontWeight::BOLD)
                                .text_color(t.text_primary)
                                .child("新歌速递"),
                        ),
                )
                .child(newsongs_rows),
        );

        // 5. Official Charts Preview (2x2)
        let mut chart_rows = div().flex().flex_col().gap(px(14.0));
        for pair in toplists
            .iter()
            .zip(toplist_imgs.into_iter())
            .enumerate()
            .collect::<Vec<_>>()
            .chunks(2)
        {
            let mut row = div().flex().gap(px(14.0));
            for (c_idx, (chart, cover)) in pair {
                let chart_open = (*chart).clone();
                let tracks = chart_tracks.get(&chart.id).cloned().unwrap_or_default();
                let tracks_for_play = tracks.clone();

                row = row.child(
                    div()
                        .id(("discover-chart", *c_idx))
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .items_center()
                        .gap(px(16.0))
                        .p(px(15.0))
                        .rounded(px(14.0))
                        .bg(t.card_bg)
                        .border_1()
                        .border_color(t.border)
                        .shadow_xs()
                        .hover(|s| s.border_color(t.border_hover))
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                this.navigate_to(
                                    NavView::PlaylistDetail,
                                    Some(chart_open.clone()),
                                    None,
                                    cx,
                                );
                            }),
                        )
                        .child(
                            div()
                                .size(px(90.0))
                                .rounded(px(10.0))
                                .overflow_hidden()
                                .bg(t.card_hover)
                                .border_1()
                                .border_color(t.border_subtle)
                                .flex_shrink_0()
                                .child(img(cover.clone()).size_full().object_fit(ObjectFit::Cover)),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(t.text_primary)
                                        .overflow_hidden()
                                        .whitespace_nowrap()
                                        .child(chart.name.clone()),
                                )
                                .children(tracks.into_iter().enumerate().map(|(s_idx, song)| {
                                    let s_clone = song.clone();
                                    let list_clone = tracks_for_play.clone();
                                    let rank_color = match s_idx {
                                        0 => t.accent,
                                        1 => rgba(0xf07b3fff).into(),
                                        2 => rgba(0xe05d7aff).into(),
                                        _ => t.text_muted,
                                    };
                                    div()
                                        .id(("chart-song", *c_idx * 10 + s_idx))
                                        .w_full()
                                        .flex()
                                        .items_center()
                                        .gap(px(8.0))
                                        .px(px(6.0))
                                        .py(px(2.5))
                                        .rounded(px(6.0))
                                        .text_color(t.text_secondary)
                                        .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                this.play_song(
                                                    s_clone.clone(),
                                                    Some(list_clone.clone()),
                                                    cx,
                                                );
                                                cx.stop_propagation();
                                            }),
                                        )
                                        .child(
                                            div()
                                                .w(px(14.0))
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::BOLD)
                                                .text_color(rank_color)
                                                .child((s_idx + 1).to_string()),
                                        )
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .text_size(px(12.0))
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .child(song.name),
                                        )
                                        .child(
                                            div()
                                                .max_w(px(80.0))
                                                .text_size(px(11.0))
                                                .text_color(t.text_muted)
                                                .overflow_hidden()
                                                .whitespace_nowrap()
                                                .child(song.ar.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(" / ")),
                                        )
                                })),
                        ),
                );
            }
            if pair.len() == 1 {
                row = row.child(div().flex_1());
            }
            chart_rows = chart_rows.child(row);
        }

        page = page.child(
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .pb(px(12.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .child(div().w(px(3.5)).h(px(15.0)).rounded_full().bg(t.accent))
                                .child(
                                    div()
                                        .text_size(px(16.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(t.text_primary)
                                        .child("排行榜"),
                                ),
                        )
                        .child(
                            div()
                                .id("discover-view-all-toplists")
                                .flex()
                                .items_center()
                                .gap(px(4.0))
                                .text_size(px(12.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(t.text_secondary)
                                .hover(|s| s.text_color(t.text_primary))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                        this.navigate_to(NavView::Toplist, None, None, cx);
                                    }),
                                )
                                .child("查看全部")
                                .child(
                                    svg()
                                        .path("icons/arrow-right.svg")
                                        .size(px(14.0))
                                        .text_color(t.text_secondary),
                                ),
                        ),
                )
                .child(chart_rows),
        );

        page
    }
}
