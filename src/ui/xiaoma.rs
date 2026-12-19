use crate::app::CloudMusicApp;
use crate::models::{Album, XiaoMaFilter};
use chrono::{DateTime, Datelike, Local};
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, div, img, prelude::*, px, rgba,
    svg,
};

fn format_album_year(ts_ms: i64) -> String {
    if ts_ms <= 0 {
        return "经典".to_string();
    }
    DateTime::from_timestamp_millis(ts_ms)
        .map(|dt| dt.with_timezone(&Local).year().to_string())
        .unwrap_or_else(|| "经典".to_string())
}

impl CloudMusicApp {
    pub fn render_xiaoma(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let hero_cover = self.image_for(
            "https://p1.music.126.net/Aqkw0xu6gS3Z9E_BhDy9Mg==/109951173981887486.jpg?param=240y240",
            cx,
        );

        let total_albums = self.xiaoma_albums.len();
        let total_tracks: u32 = self.xiaoma_albums.iter().map(|a| a.size).sum();
        let active_filter = self.xiaoma_filter;
        let query = self.xiaoma_search_text.trim().to_lowercase();

        let filtered: Vec<Album> = self
            .xiaoma_albums
            .iter()
            .filter(|a| {
                let ty = a.album_type.to_lowercase();
                let name = a.name.to_lowercase();
                let matches_cat = match active_filter {
                    XiaoMaFilter::All => true,
                    XiaoMaFilter::Album => {
                        (ty.contains("专辑") || ty.contains("album") || a.size >= 4)
                            && !name.contains("演唱会")
                            && !name.contains("live")
                            && !ty.contains("现场")
                    }
                    XiaoMaFilter::Live => {
                        name.contains("live")
                            || name.contains("演唱会")
                            || name.contains("巡演")
                            || ty.contains("现场")
                    }
                    XiaoMaFilter::Single => {
                        ty.contains("single")
                            || ty.contains("ep")
                            || ty.contains("单曲")
                            || a.size <= 3
                    }
                };
                if !matches_cat {
                    return false;
                }
                if query.is_empty() {
                    return true;
                }
                let year = format_album_year(a.publish_time);
                name.contains(&query)
                    || year.contains(&query)
                    || a.company.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();

        let total_filtered = filtered.len();
        let visible_len = total_filtered.min(self.xiaoma_visible_limit);
        let visible_albums = &filtered[..visible_len];

        let covers: Vec<_> = visible_albums
            .iter()
            .map(|a| self.image_for(&a.pic_url, cx))
            .collect();

        let tab_btn = |id: &'static str, filter: XiaoMaFilter, label: String, cx: &mut Context<Self>| {
            let active = active_filter == filter;
            div()
                .id(id)
                .px(px(12.0))
                .py(px(6.0))
                .rounded(px(6.0))
                .text_size(px(12.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .bg(if active { t.card_active } else { rgba(0x00000000).into() })
                .text_color(if active { t.text_primary } else { t.text_secondary })
                .hover(|s| s.text_color(t.text_primary))
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        this.xiaoma_filter = filter;
                        cx.notify();
                    }),
                )
                .child(label)
        };

        let mut page = div()
            .w_full()
            .max_w(px(1120.0))
            .mx_auto()
            .p(px(28.0))
            .flex()
            .flex_col()
            .gap(px(24.0))
            // Header Card
            .child(
                div()
                    .w_full()
                    .p(px(26.0))
                    .rounded(px(18.0))
                    .bg(t.card_bg)
                    .border_1()
                    .border_color(t.border)
                    .shadow_sm()
                    .flex()
                    .items_center()
                    .gap(px(24.0))
                    .child(
                        div()
                            .size(px(132.0))
                            .rounded(px(12.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(t.border)
                            .bg(t.card_hover)
                            .shadow_md()
                            .flex_shrink_0()
                            .child(img(hero_cover).size_full().object_fit(ObjectFit::Cover)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div().flex().child(
                                    div()
                                        .px(px(9.0))
                                        .py(px(2.5))
                                        .rounded(px(999.0))
                                        .bg(t.accent_soft)
                                        .border_1()
                                        .border_color(t.accent_border)
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(t.accent)
                                        .child("★ 小马喜欢"),
                                ),
                            )
                            .child(
                                div()
                                    .text_size(px(24.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(t.text_primary)
                                    .child("张杰 · 专辑典藏"),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(t.text_muted)
                                    .child(format!(
                                        "{} 张专辑 · {}+ 首曲目 · 2005 至今",
                                        total_albums, total_tracks
                                    )),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(10.0))
                                    .pt(px(6.0))
                                    .child(
                                        div()
                                            .id("xiaoma-play-classic")
                                            .h(px(36.0))
                                            .px(px(18.0))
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
                                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                    if let Some(target) = this
                                                        .xiaoma_albums
                                                        .iter()
                                                        .find(|a| a.name.contains("这，就是爱"))
                                                        .or_else(|| this.xiaoma_albums.first())
                                                        .cloned()
                                                    {
                                                        this.play_album_immediately(target, cx);
                                                    }
                                                }),
                                            )
                                            .child(svg().path("icons/play.svg").size(px(14.0)).text_color(t.accent_text))
                                            .child("播放《这，就是爱》"),
                                    )
                                    .child(
                                        div()
                                            .id("xiaoma-random-album")
                                            .h(px(36.0))
                                            .px(px(14.0))
                                            .rounded(px(8.0))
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
                                                    if !this.xiaoma_albums.is_empty() {
                                                        let idx = rand::random::<usize>()
                                                            % this.xiaoma_albums.len();
                                                        let chosen = this.xiaoma_albums[idx].clone();
                                                        this.play_album_immediately(chosen, cx);
                                                    }
                                                }),
                                            )
                                            .child(
                                                svg()
                                                    .path("icons/shuffle.svg")
                                                    .size(px(14.0))
                                                    .text_color(t.text_secondary),
                                            )
                                            .child("随机专辑"),
                                    ),
                            ),
                    ),
            )
            // Filter Tabs & Inline Search Input
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .p(px(4.0))
                            .rounded(px(9.0))
                            .bg(t.card_bg)
                            .border_1()
                            .border_color(t.border)
                            .flex()
                            .items_center()
                            .gap(px(2.0))
                            .child(tab_btn(
                                "xm-tab-all",
                                XiaoMaFilter::All,
                                format!("全部 ({})", total_albums),
                                cx,
                            ))
                            .child(tab_btn(
                                "xm-tab-album",
                                XiaoMaFilter::Album,
                                "录音室专辑".into(),
                                cx,
                            ))
                            .child(tab_btn(
                                "xm-tab-live",
                                XiaoMaFilter::Live,
                                "现场 Live".into(),
                                cx,
                            ))
                            .child(tab_btn(
                                "xm-tab-single",
                                XiaoMaFilter::Single,
                                "单曲 & EP".into(),
                                cx,
                            )),
                    )
                    .child(div().w(px(240.0)).child(self.xiaoma_filter_input.clone())),
            );

        if self.is_loading_xiaoma && self.xiaoma_albums.is_empty() {
            page = page.child(
                div()
                    .py(px(48.0))
                    .text_size(px(12.0))
                    .text_color(t.text_muted)
                    .child("正在加载张杰专辑典藏..."),
            );
        } else if filtered.is_empty() {
            page = page.child(
                div()
                    .py(px(64.0))
                    .rounded(px(12.0))
                    .bg(t.card_bg)
                    .border_1()
                    .border_color(t.border)
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.0))
                    .child(svg().path("icons/disc.svg").size(px(36.0)).text_color(t.text_subtle))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(t.text_secondary)
                            .child("没有找到匹配的专辑"),
                    )
                    .child(
                        div()
                            .id("xiaoma-reset-filter")
                            .px(px(14.0))
                            .py(px(6.0))
                            .rounded(px(7.0))
                            .bg(t.card_hover)
                            .text_size(px(12.0))
                            .text_color(t.text_primary)
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    this.xiaoma_filter = XiaoMaFilter::All;
                                    this.xiaoma_search_text.clear();
                                    this.xiaoma_filter_input.update(cx, |i, cx| i.clear(cx));
                                    cx.notify();
                                }),
                            )
                            .child("重置筛选"),
                    ),
            );
        } else {
            let mut rows = div().flex().flex_col().gap(px(20.0));
            for (r_idx, chunk) in visible_albums
                .iter()
                .zip(covers.into_iter())
                .collect::<Vec<_>>()
                .chunks(4)
                .enumerate()
            {
                let mut row = div().flex().gap(px(18.0));
                for (c_idx, (album, cover)) in chunk.iter().enumerate() {
                    let al_open = (*album).clone();
                    let al_play = (*album).clone();
                    let id_key = r_idx * 4 + c_idx;
                    row = row.child(
                        div()
                            .id(("xiaoma-album", id_key))
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                    this.open_album(al_open.clone(), cx);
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
                                    .child(img(cover.clone()).size_full().object_fit(ObjectFit::Cover))
                                    .child(
                                        div()
                                            .id(("xiaoma-album-play", id_key))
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
                                                    this.play_album_immediately(al_play.clone(), cx);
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
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(t.text_primary)
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(album.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(t.text_muted)
                                            .child(format!(
                                                "{} · {} 首",
                                                format_album_year(album.publish_time),
                                                album.size
                                            )),
                                    ),
                            ),
                    );
                }
                for _ in chunk.len()..4 {
                    row = row.child(div().flex_1());
                }
                rows = rows.child(row);
            }
            if total_filtered > visible_len {
                let remaining = total_filtered - visible_len;
                rows = rows.child(
                    div().pt(px(8.0)).pb(px(8.0)).flex().justify_center().child(
                        div()
                            .id("xiaoma-load-more")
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
                                    this.xiaoma_visible_limit += 40;
                                    cx.notify();
                                }),
                            )
                            .child(format!(
                                "加载更多专辑（已显示 {} / {}，剩余 {} 张）",
                                visible_len, total_filtered, remaining
                            )),
                    ),
                );
            }
            page = page.child(rows);
        }

        page
    }
}
