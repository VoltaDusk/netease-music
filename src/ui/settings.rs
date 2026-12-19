use crate::app::CloudMusicApp;
use crate::models::{ApiMode, SongQuality};
use crate::theme::ThemeMode;
use gpui::{Context, FontWeight, MouseButton, MouseDownEvent, div, prelude::*, px, rgba, svg};

impl CloudMusicApp {
    pub fn render_settings_modal(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let api_mode = self.api_mode;
        let test_status = self.test_status;
        let test_msg = self.test_message.clone();
        let cur_quality = self.quality;
        let cur_theme = self.theme.mode;
        let light_cover_theme = self.light_cover_theme;

        div()
            .id("settings-modal-backdrop")
            .absolute()
            .inset_0()
            .bg(t.modal_overlay)
            .flex()
            .items_center()
            .justify_center()
            .p(px(16.0))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                    this.is_settings_open = false;
                    cx.notify();
                }),
            )
            .child(
                div()
                    .id("settings-modal-card")
                    .w(px(510.0))
                    .rounded(px(16.0))
                    .bg(t.card_bg)
                    .border_1()
                    .border_color(t.border)
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    // Header
                    .child(
                        div()
                            .h(px(54.0))
                            .px(px(22.0))
                            .border_b_1()
                            .border_color(t.border)
                            .bg(t.elevated_bg)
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
                                            .path("icons/server.svg")
                                            .size(px(16.0))
                                            .text_color(t.accent),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text_primary)
                                            .child("系统与服务设置"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("settings-close-btn")
                                    .p(px(6.0))
                                    .rounded(px(7.0))
                                    .text_color(t.text_muted)
                                    .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.is_settings_open = false;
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
                    )
                    // Body
                    .child(
                        div()
                            .p(px(22.0))
                            .flex()
                            .flex_col()
                            .gap(px(22.0))
                            // 1. API Service Mode
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(10.0))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child("API 服务模式"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .gap(px(10.0))
                                            .child(
                                                div()
                                                    .id("settings-mode-builtin")
                                                    .flex_1()
                                                    .p(px(12.0))
                                                    .rounded(px(10.0))
                                                    .border_1()
                                                    .bg(if api_mode == ApiMode::Builtin {
                                                        t.card_active
                                                    } else {
                                                        t.elevated_bg
                                                    })
                                                    .border_color(if api_mode == ApiMode::Builtin {
                                                        t.border_hover
                                                    } else {
                                                        t.border
                                                    })
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.select_api_mode(ApiMode::Builtin, cx);
                                                        }),
                                                    )
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(5.0))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(6.0))
                                                            .child(
                                                                svg()
                                                                    .path("icons/server.svg")
                                                                    .size(px(14.0))
                                                                    .text_color(
                                                                        if api_mode == ApiMode::Builtin {
                                                                            t.accent
                                                                        } else {
                                                                            t.text_muted
                                                                        },
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_size(px(12.0))
                                                                    .font_weight(FontWeight::SEMIBOLD)
                                                                    .text_color(t.text_primary)
                                                                    .child("内置原生直连"),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(11.0))
                                                            .text_color(t.text_muted)
                                                            .child("直连网易云接口，无需启动本地服务"),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id("settings-mode-custom")
                                                    .flex_1()
                                                    .p(px(12.0))
                                                    .rounded(px(10.0))
                                                    .border_1()
                                                    .bg(if api_mode == ApiMode::Custom {
                                                        t.card_active
                                                    } else {
                                                        t.elevated_bg
                                                    })
                                                    .border_color(if api_mode == ApiMode::Custom {
                                                        t.border_hover
                                                    } else {
                                                        t.border
                                                    })
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.select_api_mode(ApiMode::Custom, cx);
                                                        }),
                                                    )
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(5.0))
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(6.0))
                                                            .child(
                                                                svg()
                                                                    .path("icons/globe.svg")
                                                                    .size(px(14.0))
                                                                    .text_color(
                                                                        if api_mode == ApiMode::Custom {
                                                                            t.accent
                                                                        } else {
                                                                            t.text_muted
                                                                        },
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_size(px(12.0))
                                                                    .font_weight(FontWeight::SEMIBOLD)
                                                                    .text_color(t.text_primary)
                                                                    .child("自定义服务"),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(11.0))
                                                            .text_color(t.text_muted)
                                                            .child("连接私有部署的 api-enhanced 地址"),
                                                    ),
                                            ),
                                    )
                                    .child(if api_mode == ApiMode::Builtin {
                                        div()
                                            .p(px(12.0))
                                            .rounded(px(10.0))
                                            .bg(t.card_hover)
                                            .border_1()
                                            .border_color(t.border)
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .gap(px(10.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(2.0))
                                                    .child(
                                                        div()
                                                            .text_size(px(12.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(t.text_primary)
                                                            .child("网易云音乐官方原生集群"),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(10.5))
                                                            .text_color(t.text_muted)
                                                            .child("interfacepc.music.163.com (纯 Rust 直连)"),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id("settings-test-btn")
                                                    .px(px(14.0))
                                                    .py(px(6.0))
                                                    .rounded(px(8.0))
                                                    .bg(t.accent)
                                                    .text_color(t.accent_text)
                                                    .text_size(px(12.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .cursor_pointer()
                                                    .hover(|s| s.bg(t.accent_hover))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            if this.test_status != "testing" {
                                                                this.test_api_connection(cx);
                                                            }
                                                        }),
                                                    )
                                                    .child(if test_status == "testing" {
                                                        "测试中..."
                                                    } else {
                                                        "测试连接"
                                                    }),
                                            )
                                            .into_any_element()
                                    } else {
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.0))
                                            .child(div().flex_1().child(self.api_url_input.clone()))
                                            .child(
                                                div()
                                                    .id("settings-save-test-btn")
                                                    .h(px(36.0))
                                                    .px(px(14.0))
                                                    .rounded(px(8.0))
                                                    .bg(t.accent)
                                                    .text_color(t.accent_text)
                                                    .flex()
                                                    .items_center()
                                                    .text_size(px(12.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .cursor_pointer()
                                                    .hover(|s| s.bg(t.accent_hover))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            if this.test_status != "testing" {
                                                                this.test_api_connection(cx);
                                                            }
                                                        }),
                                                    )
                                                    .child(if test_status == "testing" {
                                                        "测试中..."
                                                    } else {
                                                        "保存并测试"
                                                    }),
                                            )
                                            .into_any_element()
                                    })
                                    .when(test_status == "success" || test_status == "error", |el| {
                                        let ok = test_status == "success";
                                        el.child(
                                            div()
                                                .p(px(10.0))
                                                .rounded(px(9.0))
                                                .bg(if ok {
                                                    t.accent_soft
                                                } else {
                                                    rgba(0xec41411a).into()
                                                })
                                                .border_1()
                                                .border_color(if ok {
                                                    t.accent_border
                                                } else {
                                                    rgba(0xec41414d).into()
                                                })
                                                .flex()
                                                .items_center()
                                                .gap(px(8.0))
                                                .text_size(px(11.5))
                                                .text_color(t.accent)
                                                .child(
                                                    svg()
                                                        .path(if ok {
                                                            "icons/check.svg"
                                                        } else {
                                                            "icons/alert.svg"
                                                        })
                                                        .size(px(15.0))
                                                        .text_color(t.accent),
                                                )
                                                .child(test_msg),
                                        )
                                    }),
                            )
                            // 2. Default Audio Quality (2 rows x 3 cols)
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child("默认播放音质等级"),
                                    )
                                    .children(SongQuality::all_settings_order().chunks(3).enumerate().map(
                                        |(r_idx, chunk)| {
                                            div().flex().gap(px(8.0)).children(
                                                chunk.iter().enumerate().map(|(c_idx, &q)| {
                                                    let selected = cur_quality == q;
                                                    div()
                                                        .id(("set-q", r_idx * 3 + c_idx))
                                                        .flex_1()
                                                        .py(px(9.0))
                                                        .px(px(8.0))
                                                        .rounded(px(9.0))
                                                        .border_1()
                                                        .bg(if selected {
                                                            t.accent_soft
                                                        } else {
                                                            t.card_hover
                                                        })
                                                        .border_color(if selected {
                                                            t.accent
                                                        } else {
                                                            t.border
                                                        })
                                                        .text_color(if selected {
                                                            t.accent
                                                        } else {
                                                            t.text_secondary
                                                        })
                                                        .font_weight(if selected {
                                                            FontWeight::BOLD
                                                        } else {
                                                            FontWeight::NORMAL
                                                        })
                                                        .text_size(px(11.0))
                                                        .flex()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .hover(|s| s.text_color(t.text_primary))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(
                                                                move |this, _: &MouseDownEvent, _, cx| {
                                                                    this.set_quality(q, cx);
                                                                },
                                                            ),
                                                        )
                                                        .child(q.short_label())
                                                }),
                                            )
                                        },
                                    )),
                            )
                            // 3. Appearance Theme
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child("界面外观主题"),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .gap(px(10.0))
                                            .child(
                                                div()
                                                    .id("settings-theme-dark")
                                                    .flex_1()
                                                    .p(px(12.0))
                                                    .rounded(px(9.0))
                                                    .border_1()
                                                    .bg(if cur_theme == ThemeMode::Dark {
                                                        t.card_active
                                                    } else {
                                                        t.elevated_bg
                                                    })
                                                    .border_color(if cur_theme == ThemeMode::Dark {
                                                        t.border_hover
                                                    } else {
                                                        t.border
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.set_theme_mode(ThemeMode::Dark, cx);
                                                        }),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(8.0))
                                                            .text_size(px(12.0))
                                                            .text_color(t.text_primary)
                                                            .child(
                                                                svg()
                                                                    .path("icons/moon.svg")
                                                                    .size(px(15.0))
                                                                    .text_color(t.text_secondary),
                                                            )
                                                            .child("深色模式"),
                                                    )
                                                    .when(cur_theme == ThemeMode::Dark, |d| {
                                                        d.child(div().text_color(t.accent).child("✓"))
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .id("settings-theme-light")
                                                    .flex_1()
                                                    .p(px(12.0))
                                                    .rounded(px(9.0))
                                                    .border_1()
                                                    .bg(if cur_theme == ThemeMode::Light {
                                                        t.card_active
                                                    } else {
                                                        t.elevated_bg
                                                    })
                                                    .border_color(if cur_theme == ThemeMode::Light {
                                                        t.border_hover
                                                    } else {
                                                        t.border
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.set_theme_mode(ThemeMode::Light, cx);
                                                        }),
                                                    )
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(8.0))
                                                            .text_size(px(12.0))
                                                            .text_color(t.text_primary)
                                                            .child(
                                                                svg()
                                                                    .path("icons/sun.svg")
                                                                    .size(px(15.0))
                                                                    .text_color(t.text_secondary),
                                                            )
                                                            .child("浅色模式"),
                                                    )
                                                    .when(cur_theme == ThemeMode::Light, |d| {
                                                        d.child(div().text_color(t.accent).child("✓"))
                                                    }),
                                            ),
                                    )
                                    // Light-mode cover color adaptation toggle
                                    .child(
                                     div()
                                         .id("settings-light-cover-theme")
                                         .mt(px(2.0))
                                         .px(px(12.0))
                                         .py(px(10.0))
                                         .rounded(px(9.0))
                                         .border_1()
                                         .bg(t.elevated_bg)
                                         .border_color(if light_cover_theme {
                                             t.border_hover
                                         } else {
                                             t.border
                                         })
                                         .flex()
                                         .items_center()
                                         .justify_between()
                                         .gap(px(12.0))
                                         .cursor_pointer()
                                         .hover(|s| s.bg(t.card_hover))
                                         .on_mouse_down(
                                             MouseButton::Left,
                                             cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                 this.set_light_cover_theme(!light_cover_theme, cx);
                                             }),
                                         )
                                         .child(
                                             div()
                                                 .flex()
                                                 .flex_col()
                                                 .gap(px(2.0))
                                                 .child(
                                                     div()
                                                         .flex()
                                                         .items_center()
                                                         .gap(px(6.0))
                                                         .child(
                                                             div()
                                                                 .text_size(px(12.0))
                                                                 .font_weight(FontWeight::MEDIUM)
                                                                 .text_color(t.text_primary)
                                                                 .child("浅色模式适配封面主题色"),
                                                         )
                                                         .when_some(t.cover_tint, |el, tint| {
                                                             el.child(
                                                                 div()
                                                                     .size(px(8.0))
                                                                     .rounded_full()
                                                                     .bg(tint),
                                                             )
                                                         }),
                                                 )
                                                 .child(
                                                     div()
                                                         .text_size(px(10.5))
                                                         .text_color(t.text_muted)
                                                         .child("浅色模式下全局背景与歌词界面随当前封面平滑变色"),
                                                 ),
                                         )
                                        .child(
                                            div()
                                                .w(px(36.0))
                                                .h(px(20.0))
                                                .rounded_full()
                                                .p(px(2.0))
                                                .flex()
                                                .items_center()
                                                .justify_end()
                                                .when(!light_cover_theme, |el| el.justify_start())
                                                .bg(if light_cover_theme {
                                                    t.accent
                                                } else {
                                                    t.card_active
                                                })
                                                .flex_shrink_0()
                                                .child(
                                                    div()
                                                        .size(px(16.0))
                                                        .rounded_full()
                                                        .bg(rgba(0xffffffff))
                                                        .shadow_xs(),
                                                ),
                                        ),
                                ),
                            ),
                    )
                    // Footer
                    .child(
                        div()
                            .h(px(52.0))
                            .px(px(22.0))
                            .border_t_1()
                            .border_color(t.border)
                            .bg(t.elevated_bg)
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(t.text_muted)
                                    .child("云音乐 · Pure GPUI Native v0.1.0 · 零 WebView2 引擎"),
                            )
                            .child(
                                div()
                                    .id("settings-done-btn")
                                    .px(px(16.0))
                                    .py(px(6.0))
                                    .rounded(px(8.0))
                                    .bg(t.card_hover)
                                    .hover(|s| s.bg(t.card_active))
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.text_primary)
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.is_settings_open = false;
                                            cx.notify();
                                        }),
                                    )
                                    .child("完成"),
                            ),
                    ),
            )
    }
}
