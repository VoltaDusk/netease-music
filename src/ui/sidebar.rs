use crate::app::CloudMusicApp;
use crate::models::NavView;
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, WindowControlArea, canvas,
    deferred, div, img, prelude::*, px, rgba, svg,
};

impl CloudMusicApp {
    pub fn render_sidebar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let current_view = self.current_view;
        let liked_count = if !self.liked_songs.is_empty() {
            self.liked_songs.len()
        } else {
            self.liked_ids.len()
        };
        let history_count = self.history.len();

        let user_info = self.user_profile.as_ref().map(|p| {
            (
                p.nickname.clone(),
                p.user_id,
                p.avatar_url.clone(),
            )
        });
        let user_avatar = user_info
            .as_ref()
            .map(|(_, _, url)| self.image_for(url, cx));
        let is_session_expired = self.user_profile.is_none() && self.session_expired_notice.is_some();

        let is_dark = t.is_dark();
        let sidebar_search_bounds = self.sidebar_search_bounds.clone();
        let account_btn_bounds = self.account_btn_bounds.clone();

        let nav_item = |id: &'static str,
                        view: NavView,
                        label: &'static str,
                        icon: &'static str,
                        badge: Option<usize>,
                        heart_active: bool,
                        cx: &mut Context<Self>| {
            let active = current_view == view;
            let icon_color = if heart_active || active {
                t.accent
            } else {
                t.text_muted
            };
            let actual_icon = if heart_active && view == NavView::Liked {
                "icons/heart-filled.svg"
            } else {
                icon
            };

            div()
                .id(id)
                .relative()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .px(px(11.0))
                .py(px(8.5))
                .rounded(px(9.0))
                .cursor_pointer()
                .bg(if active {
                    t.accent_soft
                } else {
                    rgba(0x00000000).into()
                })
                .text_color(if active {
                    t.text_primary
                } else {
                    t.text_secondary
                })
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::MEDIUM
                })
                .hover(move |s| {
                    if active {
                        s.bg(t.accent_soft).text_color(t.text_primary)
                    } else {
                        s.bg(t.card_hover).text_color(t.text_primary)
                    }
                })
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        this.navigate_to(view, None, None, cx);
                    }),
                )
                .when(active, |el| {
                    el.child(
                        div()
                            .absolute()
                            .left_0()
                            .top(px(9.0))
                            .bottom(px(9.0))
                            .w(px(3.0))
                            .rounded_r(px(99.0))
                            .bg(t.accent),
                    )
                })
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.0))
                        .min_w_0()
                        .child(svg().path(actual_icon).size(px(16.0)).text_color(icon_color))
                        .child(
                            div()
                                .text_size(px(13.0))
                                .overflow_hidden()
                                .whitespace_nowrap()
                                .child(label),
                        ),
                )
                .when_some(badge.filter(|&c| c > 0), |el, count| {
                    el.child(
                        div()
                            .px(px(6.5))
                            .py(px(1.0))
                            .rounded(px(999.0))
                            .bg(if active { t.card_bg } else { t.card_hover })
                            .text_size(px(10.5))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(if active { t.accent } else { t.text_muted })
                            .child(count.to_string()),
                    )
                })
        };

        div()
            .id("app-sidebar")
            .w(px(236.0))
            .h_full()
            .flex()
            .flex_col()
            .px(px(14.0))
            .pt(px(14.0))
            .flex_shrink_0()
            .border_r_1()
            .border_color(t.border_subtle)
            .bg(t.sidebar_bg)
            .relative()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    let had_popover = this.is_hot_search_open
                        || this.is_account_menu_open
                        || this.is_quality_menu_open
                        || this.is_volume_open;
                    if had_popover {
                        this.close_popovers();
                        cx.notify();
                    }
                    if !this.root_focus.is_focused(window) {
                        this.root_focus.focus(window);
                    }
                }),
            )
            // Brand Mark (Native Windows Draggable Region)
            .child(
                div()
                    .id("sidebar-brand")
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .px(px(6.0))
                    .h(px(38.0))
                    .mb(px(12.0))
                    .window_control_area(WindowControlArea::Drag)
                    .child(
                        img(self.images.app_logo())
                            .size(px(30.0))
                            .flex_shrink_0(),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(t.text_primary)
                                    .child("云音乐"),
                            )
                            .child(
                                div()
                                    .px(px(5.0))
                                    .py(px(1.0))
                                    .rounded(px(4.0))
                                    .bg(t.accent_soft)
                                    .border_1()
                                    .border_color(t.accent_border)
                                    .text_size(px(9.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(t.accent)
                                    .child("HI-FI"),
                            ),
                    ),
            )
            // Search Input + Hot Search Dropdown
            .child(
                div()
                    .relative()
                    .mb(px(16.0))
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                sidebar_search_bounds.set(bounds);
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    )
                    .child(self.sidebar_search_input.clone())
                    .when(self.is_hot_search_open && !self.hot_keywords.is_empty(), |el| {
                        let hot_list: Vec<_> = self.hot_keywords.iter().take(8).cloned().collect();
                        el.child(
                            deferred(
                                div()
                                    .id("hot-search-popover")
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .top(px(38.0))
                                    .rounded(px(10.0))
                                    .bg(t.popover_bg)
                                    .border_1()
                                    .border_color(t.border)
                                    .shadow_lg()
                                    .p(px(6.0))
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .on_mouse_down_out(cx.listener(
                                        |this, ev: &MouseDownEvent, _, cx| {
                                            if !this
                                                .sidebar_search_bounds
                                                .get()
                                                .contains(&ev.position)
                                                && this.is_hot_search_open
                                            {
                                                this.is_hot_search_open = false;
                                                cx.notify();
                                            }
                                        },
                                    ))
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation();
                                    })
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .px(px(8.0))
                                            .py(px(4.0))
                                            .child(
                                                div()
                                                    .text_size(px(11.0))
                                                    .font_weight(FontWeight::MEDIUM)
                                                    .text_color(t.text_muted)
                                                    .child("大家都在搜"),
                                            )
                                            .child(
                                                div()
                                                    .id("close-hot-search")
                                                    .cursor_pointer()
                                                    .text_color(t.text_muted)
                                                    .hover(|s| s.text_color(t.text_primary))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.is_hot_search_open = false;
                                                            cx.notify();
                                                            cx.stop_propagation();
                                                        }),
                                                    )
                                                    .child(svg().path("icons/x.svg").size(px(12.0)).text_color(t.text_muted)),
                                            ),
                                    )
                                    .children(hot_list.into_iter().enumerate().map(|(idx, item)| {
                                        let kw = item.search_word.clone();
                                        div()
                                            .id(("hot-kw", idx))
                                            .w_full()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(8.0))
                                            .px(px(8.0))
                                            .py(px(6.0))
                                            .rounded(px(6.0))
                                            .cursor_pointer()
                                            .text_color(t.text_secondary)
                                            .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                    this.is_hot_search_open = false;
                                                    this.trigger_search(kw.clone(), cx);
                                                    cx.stop_propagation();
                                                }),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(8.0))
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .w(px(14.0))
                                                            .text_size(px(11.0))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(if idx < 3 {
                                                                t.accent
                                                            } else {
                                                                t.text_subtle
                                                            })
                                                            .child((idx + 1).to_string()),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(12.0))
                                                            .overflow_hidden()
                                                            .whitespace_nowrap()
                                                            .child(item.search_word),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .text_color(t.text_subtle)
                                                    .child(item.score.to_string()),
                                            )
                                    })),
                            )
                            .with_priority(10),
                        )
                    }),
            )
            // Navigation Menus
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .overflow_hidden()
                    // Online Music
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .px(px(10.0))
                                    .mb(px(4.0))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text_muted)
                                    .child("在线音乐"),
                            )
                            .child(nav_item(
                                "nav-discover",
                                NavView::Discover,
                                "发现音乐",
                                "icons/house.svg",
                                None,
                                false,
                                cx,
                            ))
                            .child(nav_item(
                                "nav-toplist",
                                NavView::Toplist,
                                "排行榜",
                                "icons/trending.svg",
                                None,
                                false,
                                cx,
                            ))
                            .child(nav_item(
                                "nav-xiaoma",
                                NavView::XiaoMa,
                                "小马喜欢",
                                "icons/star.svg",
                                None,
                                false,
                                cx,
                            )),
                    )
                    // My Music
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .px(px(10.0))
                                    .mb(px(4.0))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(t.text_muted)
                                    .child("我的音乐"),
                            )
                            .child(nav_item(
                                "nav-liked",
                                NavView::Liked,
                                "我喜欢的音乐",
                                "icons/heart.svg",
                                Some(liked_count),
                                liked_count > 0,
                                cx,
                            ))
                            .child(nav_item(
                                "nav-history",
                                NavView::History,
                                "最近播放",
                                "icons/history.svg",
                                Some(history_count),
                                false,
                                cx,
                            )),
                    ),
            )
            // Sidebar Bottom: User Profile & Actions (aligned with 80px PlayerBar height)
            .child(
                div()
                    .mt_auto()
                    .h(px(80.0))
                    .flex_shrink_0()
                    .border_t_1()
                    .border_color(t.player_border)
                    .flex()
                    .items_center()
                    // Account & Theme & Settings bar
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .id("sidebar-account-btn")
                                    .relative()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .px(px(5.0))
                                    .py(px(3.5))
                                    .rounded(px(999.0))
                                    .min_w_0()
                                    .cursor_pointer()
                                    .when(is_session_expired, |d| {
                                        d.bg(t.accent_soft)
                                            .border_1()
                                            .border_color(t.accent_border)
                                    })
                                    .text_color(if is_session_expired {
                                        t.accent
                                    } else {
                                        t.text_secondary
                                    })
                                    .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            if this.user_profile.is_some() {
                                                let next = !this.is_account_menu_open;
                                                this.close_popovers();
                                                this.is_account_menu_open = next;
                                                cx.notify();
                                            } else {
                                                this.open_login_modal(cx);
                                            }
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .child(
                                        canvas(
                                            move |bounds, _, _| {
                                                account_btn_bounds.set(bounds);
                                            },
                                            |_, _, _, _| {},
                                        )
                                        .absolute()
                                        .inset_0(),
                                    )
                                    .child(match user_avatar {
                                        Some(av) => div()
                                            .size(px(26.0))
                                            .rounded(px(999.0))
                                            .overflow_hidden()
                                            .border_1()
                                            .border_color(t.border)
                                            .flex_shrink_0()
                                            .child(img(av).size_full().object_fit(ObjectFit::Cover))
                                            .into_any_element(),
                                        None if is_session_expired => div()
                                            .size(px(26.0))
                                            .rounded(px(999.0))
                                            .bg(t.card_bg)
                                            .border_1()
                                            .border_color(t.accent_border)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .flex_shrink_0()
                                            .child(
                                                svg()
                                                    .path("icons/alert.svg")
                                                    .size(px(13.5))
                                                    .text_color(t.accent),
                                            )
                                            .into_any_element(),
                                        None => div()
                                            .size(px(26.0))
                                            .rounded(px(999.0))
                                            .bg(t.card_bg)
                                            .border_1()
                                            .border_color(t.border)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .flex_shrink_0()
                                            .child(svg().path("icons/user.svg").size(px(13.5)).text_color(t.text_muted))
                                            .into_any_element(),
                                    })
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .max_w(px(96.0))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(
                                                user_info
                                                    .as_ref()
                                                    .map(|(n, _, _)| n.clone())
                                                    .unwrap_or_else(|| {
                                                        if is_session_expired {
                                                            "登录已过期".to_string()
                                                        } else {
                                                            "登录账号".to_string()
                                                        }
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(2.0))
                                    .p(px(2.0))
                                    .rounded(px(8.0))
                                    .bg(t.card_bg)
                                    .border_1()
                                    .border_color(t.border_subtle)
                                    .flex_shrink_0()
                                    .child(
                                        div()
                                            .id("sidebar-theme-btn")
                                            .size(px(26.0))
                                            .rounded(px(6.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .text_color(t.text_muted)
                                            .hover(|s| s.text_color(t.text_primary).bg(t.card_hover))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                    this.toggle_theme(cx);
                                                }),
                                            )
                                            .child(
                                                svg()
                                                    .path(if is_dark {
                                                        "icons/sun.svg"
                                                    } else {
                                                        "icons/moon.svg"
                                                    })
                                                    .size(px(14.0))
                                                    .text_color(t.text_secondary),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id("sidebar-settings-btn")
                                            .size(px(26.0))
                                            .rounded(px(6.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .text_color(t.text_muted)
                                            .hover(|s| s.text_color(t.text_primary).bg(t.card_hover))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                    this.close_popovers();
                                                    this.is_settings_open = true;
                                                    cx.notify();
                                                }),
                                            )
                                            .child(
                                                svg()
                                                    .path("icons/settings.svg")
                                                    .size(px(14.0))
                                                    .text_color(t.text_secondary),
                                            ),
                                    ),
                            )
                            // Account Menu Popover
                            .when(self.is_account_menu_open, |el| {
                                if let Some((nick, uid, _)) = user_info.as_ref() {
                                    el.child(
                                        deferred(
                                            div()
                                                .id("account-menu-popover")
                                                .absolute()
                                                .bottom(px(38.0))
                                                .left_0()
                                                .right_0()
                                                .p(px(6.0))
                                                .rounded(px(10.0))
                                                .bg(t.popover_bg)
                                                .border_1()
                                                .border_color(t.border)
                                                .shadow_lg()
                                                .flex()
                                                .flex_col()
                                                .gap(px(4.0))
                                                .on_mouse_down_out(cx.listener(
                                                    |this, ev: &MouseDownEvent, _, cx| {
                                                        if !this
                                                            .account_btn_bounds
                                                            .get()
                                                            .contains(&ev.position)
                                                            && this.is_account_menu_open
                                                        {
                                                            this.is_account_menu_open = false;
                                                            cx.notify();
                                                        }
                                                    },
                                                ))
                                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                    cx.stop_propagation();
                                                })
                                                .child(
                                                    div()
                                                        .px(px(8.0))
                                                        .py(px(6.0))
                                                        .border_b_1()
                                                        .border_color(t.border_subtle)
                                                        .child(
                                                            div()
                                                                .text_size(px(12.0))
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(t.text_primary)
                                                                .child(nick.clone()),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(10.0))
                                                                .text_color(t.text_muted)
                                                                .child(format!("ID {}", uid)),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .id("logout-btn")
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(8.0))
                                                        .px(px(8.0))
                                                        .py(px(6.0))
                                                        .rounded(px(6.0))
                                                        .cursor_pointer()
                                                        .text_size(px(12.0))
                                                        .text_color(t.accent)
                                                        .hover(|s| s.bg(t.accent_soft))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                                this.logout(cx);
                                                                cx.stop_propagation();
                                                            }),
                                                        )
                                                        .child(
                                                            svg()
                                                                .path("icons/logout.svg")
                                                                .size(px(14.0))
                                                                .text_color(t.accent),
                                                        )
                                                        .child("退出登录"),
                                                ),
                                        )
                                        .with_priority(10),
                                    )
                                } else {
                                    el
                                }
                            }),
                    ),
            )
    }
}
