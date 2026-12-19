use crate::app::CloudMusicApp;
use crate::models::{CommentFilter, SongComment, format_comment_likes, format_count_short};
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, div, img, prelude::*, px, rgba,
    svg,
};

impl CloudMusicApp {
    pub fn render_song_comments(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let hot = self.current_comments.hot_comments.clone();
        let latest = self.current_comments.comments.clone();
        let filter = self.comment_filter;
        let total_count = self.comment_count;
        let is_loading = self.is_loading_comments;
        let is_loading_more = self.is_loading_more_comments;

        let hot_avatars: Vec<_> = hot
            .iter()
            .map(|c| self.image_for(&c.user.avatar_url, cx))
            .collect();
        let latest_avatars: Vec<_> = latest
            .iter()
            .map(|c| self.image_for(&c.user.avatar_url, cx))
            .collect();

        let filter_pill = |id: &'static str, target: CommentFilter, label: String, cx: &mut Context<Self>| {
            let active = filter == target;
            div()
                .id(id)
                .px(px(10.0))
                .py(px(3.0))
                .rounded(px(999.0))
                .text_size(px(10.5))
                .font_weight(if active {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .bg(if active { t.accent } else { t.card_hover })
                .text_color(if active {
                    t.accent_text
                } else {
                    t.text_secondary
                })
                .cursor_pointer()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        this.comment_filter = target;
                        cx.notify();
                    }),
                )
                .child(label)
        };

        let render_card = |prefix: &'static str,
                           idx: usize,
                           c: SongComment,
                           avatar: std::sync::Arc<gpui::RenderImage>,
                           is_hot: bool,
                           cx: &mut Context<Self>| {
            let cid = c.id;
            let liked = c.liked;
            let like_count = format_comment_likes(c.liked_count);
            let meta = if c.ip_location.is_empty() {
                c.time_str.clone()
            } else {
                format!("{} · {}", c.time_str, c.ip_location)
            };

            div()
                .id((prefix, idx))
                .w_full()
                .p(px(14.0))
                .rounded(px(12.0))
                .bg(if is_hot { t.card_bg } else { t.elevated_bg })
                .border_1()
                .border_color(if is_hot { t.border } else { t.border_subtle })
                .flex()
                .flex_col()
                .gap(px(8.0))
                // Top Row: User & Like button
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(10.0))
                                .min_w_0()
                                .child(
                                    div()
                                        .size(px(30.0))
                                        .rounded(px(999.0))
                                        .overflow_hidden()
                                        .border_1()
                                        .border_color(t.border)
                                        .flex_shrink_0()
                                        .child(img(avatar).size_full().object_fit(ObjectFit::Cover)),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .min_w_0()
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(t.text_primary)
                                                        .child(c.user.nickname),
                                                )
                                                .when(c.user.vip_type > 0, |d| {
                                                    d.child(
                                                        div()
                                                            .px(px(4.0))
                                                            .rounded(px(4.0))
                                                            .bg(rgba(0xf59e0b33))
                                                            .text_size(px(8.5))
                                                            .font_weight(FontWeight::BOLD)
                                                            .text_color(rgba(0xf59e0bff))
                                                            .child("VIP"),
                                                    )
                                                }),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(10.0))
                                                .text_color(t.text_muted)
                                                .child(meta),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .id(gpui::SharedString::from(format!("{}-like-{}", prefix, idx)))
                                .flex()
                                .items_center()
                                .gap(px(5.0))
                                .px(px(8.0))
                                .py(px(4.0))
                                .rounded(px(8.0))
                                .bg(if liked {
                                    t.accent_soft
                                } else {
                                    rgba(0x00000000).into()
                                })
                                .text_size(px(11.0))
                                .text_color(if liked { t.accent } else { t.text_muted })
                                .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                .cursor_pointer()
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                        this.toggle_like_comment(cid, cx);
                                    }),
                                )
                                .child(
                                    svg()
                                        .path("icons/thumb.svg")
                                        .size(px(13.0))
                                        .text_color(if liked { t.accent } else { t.text_muted }),
                                )
                                .child(like_count),
                        ),
                )
                // Content
                .child(
                    div()
                        .pl(px(40.0))
                        .text_size(px(12.0))
                        .text_color(if is_hot {
                            t.text_primary
                        } else {
                            t.text_secondary
                        })
                        .child(c.content),
                )
                // Replies
                .when(!c.be_replied.is_empty(), |el| {
                    el.child(
                        div()
                            .ml(px(40.0))
                            .p(px(10.0))
                            .rounded(px(9.0))
                            .bg(t.app_bg)
                            .border_1()
                            .border_color(t.border_subtle)
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .children(c.be_replied.into_iter().map(|r| {
                                div()
                                    .text_size(px(11.0))
                                    .text_color(t.text_secondary)
                                    .child(format!("@{}：{}", r.user.nickname, r.content))
                            })),
                    )
                })
        };

        let mut body = div()
            .id("comments-scroll-body")
            .track_scroll(&self.comments_scroll)
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .pr(px(4.0))
            .flex()
            .flex_col()
            .gap(px(16.0));

        if is_loading {
            body = body.child(
                div()
                    .py(px(40.0))
                    .flex()
                    .justify_center()
                    .text_size(px(12.0))
                    .text_color(t.text_muted)
                    .child("正在加载精彩评论..."),
            );
        } else if hot.is_empty() && latest.is_empty() {
            body = body.child(
                div()
                    .py(px(64.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.0))
                    .child(svg().path("icons/comment.svg").size(px(32.0)).text_color(t.text_subtle))
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(t.text_muted)
                            .child("暂无评论，听完这首歌写下第一句吧"),
                    ),
            );
        } else {
            if (filter == CommentFilter::All || filter == CommentFilter::Hot) && !hot.is_empty() {
                let mut hot_sec = div().flex().flex_col().gap(px(10.0)).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .px(px(4.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(t.text_primary)
                        .child(svg().path("icons/flame.svg").size(px(14.0)).text_color(t.accent))
                        .child("热门评论"),
                );
                for (i, (c, av)) in hot.iter().cloned().zip(hot_avatars.into_iter()).enumerate() {
                    hot_sec = hot_sec.child(render_card("hot-c", i, c, av, true, cx));
                }
                body = body.child(hot_sec);
            }

            if (filter == CommentFilter::All || filter == CommentFilter::Latest)
                && !latest.is_empty()
            {
                let mut latest_sec = div().flex().flex_col().gap(px(10.0)).child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .px(px(4.0))
                        .text_size(px(12.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_secondary)
                        .child(svg().path("icons/clock.svg").size(px(14.0)).text_color(t.text_secondary))
                        .child("最新评论"),
                );
                for (i, (c, av)) in latest
                    .iter()
                    .cloned()
                    .zip(latest_avatars.into_iter())
                    .enumerate()
                {
                    latest_sec = latest_sec.child(render_card("lat-c", i, c, av, false, cx));
                }
                latest_sec = latest_sec.child(
                    div().pt(px(6.0)).flex().justify_center().child(
                        div()
                            .id("comments-load-more")
                            .px(px(16.0))
                            .py(px(8.0))
                            .rounded(px(9.0))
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
                                    if let Some(sid) = this.current_song.as_ref().map(|s| s.id) {
                                        if !this.is_loading_more_comments {
                                            let off = this.comments_offset;
                                            this.load_song_comments(sid, true, off, cx);
                                        }
                                    }
                                }),
                            )
                            .child(if is_loading_more {
                                "正在加载更多..."
                            } else {
                                "加载更多最新评论"
                            }),
                    ),
                );
                body = body.child(latest_sec);
            }
        }

        div()
            .flex_1()
            .min_h_0()
            .h_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            // Header
            .child(
                div()
                    .pb(px(10.0))
                    .border_b_1()
                    .border_color(t.border_subtle)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .flex_shrink_0()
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
                                    .child(
                                        svg()
                                            .path("icons/comment.svg")
                                            .size(px(15.0))
                                            .text_color(t.accent),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text_primary)
                                            .child("歌曲评论"),
                                    )
                                    .when(total_count > 0, |d| {
                                        d.child(
                                            div()
                                                .px(px(8.0))
                                                .py(px(2.0))
                                                .rounded(px(999.0))
                                                .bg(t.accent_soft)
                                                .border_1()
                                                .border_color(t.accent_border)
                                                .text_size(px(10.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(t.accent)
                                                .child(format!("共 {} 条", format_count_short(total_count))),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .id("comments-refresh-btn")
                                    .flex()
                                    .items_center()
                                    .gap(px(4.0))
                                    .px(px(10.0))
                                    .py(px(4.0))
                                    .rounded(px(7.0))
                                    .bg(t.card_bg)
                                    .border_1()
                                    .border_color(t.border)
                                    .text_size(px(11.0))
                                    .text_color(t.text_muted)
                                    .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            if let Some(sid) =
                                                this.current_song.as_ref().map(|s| s.id)
                                            {
                                                this.load_song_comments(sid, false, 0, cx);
                                            }
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path("icons/refresh.svg")
                                            .size(px(12.0))
                                            .text_color(t.text_muted),
                                    )
                                    .child("刷新"),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(filter_pill(
                                "cf-all",
                                CommentFilter::All,
                                format!("全部 ({})", hot.len() + latest.len()),
                                cx,
                            ))
                            .when(!hot.is_empty(), |el| {
                                el.child(filter_pill(
                                    "cf-hot",
                                    CommentFilter::Hot,
                                    format!("精彩热评 ({})", hot.len()),
                                    cx,
                                ))
                            })
                            .when(!latest.is_empty(), |el| {
                                el.child(filter_pill(
                                    "cf-latest",
                                    CommentFilter::Latest,
                                    format!("最新评论 ({})", latest.len()),
                                    cx,
                                ))
                            }),
                    ),
            )
            .child(body)
    }
}
