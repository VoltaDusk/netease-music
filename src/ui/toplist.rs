use crate::app::CloudMusicApp;
use crate::models::{NavView, format_play_count};
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, div, img, prelude::*, px, rgba,
    svg,
};

impl CloudMusicApp {
    pub fn render_toplist(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let items = self.all_toplists.clone();
        let covers: Vec<_> = items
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
            .child(
                div()
                    .text_size(px(22.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(t.text_primary)
                    .child("排行榜"),
            );

        if self.is_loading_toplist && items.is_empty() {
            page = page.child(
                div()
                    .py(px(48.0))
                    .text_size(px(12.0))
                    .text_color(t.text_muted)
                    .child("正在加载官方排行榜..."),
            );
        } else {
            let mut rows = div().flex().flex_col().gap(px(20.0));
            for (row_idx, chunk) in items
                .iter()
                .zip(covers.into_iter())
                .collect::<Vec<_>>()
                .chunks(4)
                .enumerate()
            {
                let mut row = div().flex().gap(px(18.0));
                for (col_idx, (pl, cover)) in chunk.iter().enumerate() {
                    let pl_open = (*pl).clone();
                    let pl_play = (*pl).clone();
                    let id_key = row_idx * 4 + col_idx;
                    row = row.child(
                        div()
                            .id(("toplist-card", id_key))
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
                                    .child(img(cover.clone()).size_full().object_fit(ObjectFit::Cover))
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
                                            .child(format_play_count(pl.play_count)),
                                    )
                                    .child(
                                        div()
                                            .id(("toplist-play", id_key))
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
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text_primary)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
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
