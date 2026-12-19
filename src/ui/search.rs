use crate::app::CloudMusicApp;
use crate::models::{NavView, SearchTab, format_play_count};
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, div, img, prelude::*, px, rgba,
    svg,
};

impl CloudMusicApp {
    pub fn render_search(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let hot_list: Vec<_> = self.hot_keywords.iter().take(10).cloned().collect();
        let active_tab = self.search_tab;
        let songs = self.search_songs.clone();
        let playlists = self.search_playlists.clone();
        let pl_covers: Vec<_> = playlists
            .iter()
            .map(|p| self.image_for(&p.cover_img_url, cx))
            .collect();

        let mut page = div()
            .w_full()
            .max_w(px(1120.0))
            .mx_auto()
            .p(px(28.0))
            .flex()
            .flex_col()
            .gap(px(22.0))
            // Search Input & Button + Hot Chips
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .child(div().flex_1().child(self.search_page_input.clone()))
                            .child(
                                div()
                                    .id("search-submit-btn")
                                    .h(px(40.0))
                                    .px(px(22.0))
                                    .rounded(px(9.0))
                                    .bg(t.accent)
                                    .text_color(t.accent_text)
                                    .shadow_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .cursor_pointer()
                                    .hover(|s| s.bg(t.accent_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            let kw = this.search_page_input.read(cx).value.clone();
                                            this.execute_search(kw, cx);
                                        }),
                                    )
                                    .child("搜索"),
                            ),
                    )
                    .when(!hot_list.is_empty(), |el| {
                        el.child(
                            div()
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .text_color(t.text_muted)
                                        .mr(px(4.0))
                                        .child("热门"),
                                )
                                .children(hot_list.into_iter().enumerate().map(|(idx, item)| {
                                    let kw = item.search_word.clone();
                                    div()
                                        .id(("search-hot-chip", idx))
                                        .px(px(10.0))
                                        .py(px(4.0))
                                        .rounded(px(6.0))
                                        .bg(t.card_bg)
                                        .border_1()
                                        .border_color(t.border)
                                        .text_size(px(11.0))
                                        .text_color(t.text_secondary)
                                        .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                        .cursor_pointer()
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                this.search_page_input.update(cx, |i, cx| {
                                                    i.set_value(kw.clone(), cx)
                                                });
                                                this.execute_search(kw.clone(), cx);
                                            }),
                                        )
                                        .child(item.search_word)
                                })),
                        )
                    }),
            )
            // Tabs: 单曲 / 歌单
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(24.0))
                    .border_b_1()
                    .border_color(t.border)
                    .child(
                        div()
                            .id("search-tab-songs")
                            .relative()
                            .pb(px(10.0))
                            .text_size(px(13.0))
                            .font_weight(if active_tab == SearchTab::Songs {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if active_tab == SearchTab::Songs {
                                t.text_primary
                            } else {
                                t.text_muted
                            })
                            .hover(|s| s.text_color(t.text_primary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    this.search_tab = SearchTab::Songs;
                                    let kw = this.search_page_input.read(cx).value.clone();
                                    if !kw.trim().is_empty() {
                                        this.execute_search(kw, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            )
                            .child("单曲")
                            .when(active_tab == SearchTab::Songs, |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .bottom_0()
                                        .left_0()
                                        .right_0()
                                        .h(px(2.0))
                                        .rounded(px(99.0))
                                        .bg(t.accent),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("search-tab-playlists")
                            .relative()
                            .pb(px(10.0))
                            .text_size(px(13.0))
                            .font_weight(if active_tab == SearchTab::Playlists {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if active_tab == SearchTab::Playlists {
                                t.text_primary
                            } else {
                                t.text_muted
                            })
                            .hover(|s| s.text_color(t.text_primary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    this.search_tab = SearchTab::Playlists;
                                    let kw = this.search_page_input.read(cx).value.clone();
                                    if !kw.trim().is_empty() {
                                        this.execute_search(kw, cx);
                                    } else {
                                        cx.notify();
                                    }
                                }),
                            )
                            .child("歌单")
                            .when(active_tab == SearchTab::Playlists, |el| {
                                el.child(
                                    div()
                                        .absolute()
                                        .bottom_0()
                                        .left_0()
                                        .right_0()
                                        .h(px(2.0))
                                        .rounded(px(99.0))
                                        .bg(t.accent),
                                )
                            }),
                    ),
            );

        if self.is_loading_search {
            page = page.child(
                div()
                    .py(px(40.0))
                    .text_size(px(12.0))
                    .text_color(t.text_muted)
                    .child("正在搜索..."),
            );
        } else if active_tab == SearchTab::Songs {
            if songs.is_empty() {
                page = page.child(
                    div()
                        .py(px(64.0))
                        .flex()
                        .justify_center()
                        .text_size(px(12.0))
                        .text_color(t.text_muted)
                        .child(if self.search_keyword.is_empty() {
                            "输入关键词后按回车搜索"
                        } else {
                            "未找到相关单曲"
                        }),
                );
            } else {
                page = page.child(self.render_song_table(&songs, "search-song", cx));
            }
        } else if playlists.is_empty() {
            page = page.child(
                div()
                    .py(px(64.0))
                    .flex()
                    .justify_center()
                    .text_size(px(12.0))
                    .text_color(t.text_muted)
                    .child(if self.search_keyword.is_empty() {
                        "输入关键词搜索歌单"
                    } else {
                        "未找到相关歌单"
                    }),
            );
        } else {
            let mut rows = div().flex().flex_col().gap(px(18.0));
            for (r_idx, chunk) in playlists
                .iter()
                .zip(pl_covers.into_iter())
                .collect::<Vec<_>>()
                .chunks(4)
                .enumerate()
            {
                let mut row = div().flex().gap(px(18.0));
                for (c_idx, (pl, cover)) in chunk.iter().enumerate() {
                    let pl_open = (*pl).clone();
                    row = row.child(
                        div()
                            .id(("search-pl", r_idx * 4 + c_idx))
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
                                    .h(px(168.0))
                                    .rounded(px(10.0))
                                    .overflow_hidden()
                                    .bg(t.card_bg)
                                    .border_1()
                                    .border_color(t.border)
                                    .hover(|s| s.border_color(t.border_hover))
                                    .child(img(cover.clone()).size_full().object_fit(ObjectFit::Cover))
                                    .when(pl.play_count > 0, |d| {
                                        d.child(
                                            div()
                                                .absolute()
                                                .top(px(8.0))
                                                .right(px(8.0))
                                                .px(px(6.0))
                                                .py(px(2.0))
                                                .rounded(px(5.0))
                                                .bg(rgba(0x00000099))
                                                .flex()
                                                .items_center()
                                                .gap(px(4.0))
                                                .text_size(px(10.0))
                                                .text_color(rgba(0xffffffff))
                                                .child(
                                                    svg()
                                                        .path("icons/headphones.svg")
                                                        .size(px(10.0))
                                                        .text_color(rgba(0xffffffff)),
                                                )
                                                .child(format_play_count(pl.play_count)),
                                        )
                                    }),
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
                for _ in chunk.len()..4 {
                    row = row.child(div().flex_1());
                }
                rows = rows.child(row);
            }
            page = page.child(rows);
        }

        page
    }
}
