use crate::app::CloudMusicApp;
use crate::models::{LoginTab, QrStatus};
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, div, img, prelude::*, px, rgba,
    svg,
};

impl CloudMusicApp {
    pub fn render_login_modal(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let tab = self.login_tab;
        let qr_status = self.qr_status;
        let qr_img = self.qr_image.clone();
        let status_text = self.qr_status_text.clone();
        let cookie_err = self.cookie_error.clone();
        let is_verifying = self.is_verifying_cookie;

        div()
            .id("login-modal-backdrop")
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
                    this.close_login_modal(cx);
                }),
            )
            .child(
                div()
                    .id("login-modal-card")
                    .w(px(384.0))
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
                            .h(px(52.0))
                            .px(px(20.0))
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
                                        div()
                                            .size(px(24.0))
                                            .rounded(px(7.0))
                                            .bg(t.accent)
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                svg()
                                                    .path("icons/qr.svg")
                                                    .size(px(14.0))
                                                    .text_color(t.accent_text),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text_primary)
                                            .child("登录网易云音乐"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("login-close-btn")
                                    .p(px(6.0))
                                    .rounded(px(7.0))
                                    .text_color(t.text_muted)
                                    .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.close_login_modal(cx);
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
                    // Tabs
                    .child(
                        div()
                            .flex()
                            .border_b_1()
                            .border_color(t.border)
                            .child(
                                div()
                                    .id("login-tab-qr")
                                    .relative()
                                    .flex_1()
                                    .py(px(10.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(6.0))
                                    .text_size(px(12.0))
                                    .font_weight(if tab == LoginTab::Qr {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if tab == LoginTab::Qr {
                                        t.text_primary
                                    } else {
                                        t.text_muted
                                    })
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.login_tab = LoginTab::Qr;
                                            this.start_qr_login(cx);
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path("icons/qr.svg")
                                            .size(px(14.0))
                                            .text_color(if tab == LoginTab::Qr {
                                                t.text_primary
                                            } else {
                                                t.text_muted
                                            }),
                                    )
                                    .child("扫码登录")
                                    .when(tab == LoginTab::Qr, |el| {
                                        el.child(
                                            div()
                                                .absolute()
                                                .bottom_0()
                                                .left(px(40.0))
                                                .right(px(40.0))
                                                .h(px(2.0))
                                                .rounded(px(99.0))
                                                .bg(t.accent),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .id("login-tab-cookie")
                                    .relative()
                                    .flex_1()
                                    .py(px(10.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(6.0))
                                    .text_size(px(12.0))
                                    .font_weight(if tab == LoginTab::Cookie {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if tab == LoginTab::Cookie {
                                        t.text_primary
                                    } else {
                                        t.text_muted
                                    })
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.login_tab = LoginTab::Cookie;
                                            this.qr_poll_seq += 1;
                                            cx.notify();
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path("icons/key.svg")
                                            .size(px(14.0))
                                            .text_color(if tab == LoginTab::Cookie {
                                                t.text_primary
                                            } else {
                                                t.text_muted
                                            }),
                                    )
                                    .child("Cookie 凭据")
                                    .when(tab == LoginTab::Cookie, |el| {
                                        el.child(
                                            div()
                                                .absolute()
                                                .bottom_0()
                                                .left(px(40.0))
                                                .right(px(40.0))
                                                .h(px(2.0))
                                                .rounded(px(99.0))
                                                .bg(t.accent),
                                        )
                                    }),
                            ),
                    )
                    // Body
                    .child(if tab == LoginTab::Qr {
                        div()
                            .p(px(24.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(16.0))
                            .child(
                                div()
                                    .relative()
                                    .size(px(176.0))
                                    .rounded(px(14.0))
                                    .bg(rgba(0xffffffff))
                                    .p(px(10.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .overflow_hidden()
                                    .child(match qr_img {
                                        Some(im) => img(im)
                                            .size_full()
                                            .object_fit(ObjectFit::Contain)
                                            .into_any_element(),
                                        None => div()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(8.0))
                                            .text_color(rgba(0x333333ff))
                                            .child(
                                                svg()
                                                    .path("icons/refresh.svg")
                                                    .size(px(22.0))
                                                    .text_color(t.accent),
                                            )
                                            .child(div().text_size(px(11.0)).child("生成中..."))
                                            .into_any_element(),
                                    })
                                    .when(
                                        qr_status == QrStatus::Expired || qr_status == QrStatus::Error,
                                        |el| {
                                            el.child(
                                                div()
                                                    .id("qr-refresh-overlay")
                                                    .absolute()
                                                    .inset_0()
                                                    .bg(rgba(0x000000d9))
                                                    .flex()
                                                    .flex_col()
                                                    .items_center()
                                                    .justify_center()
                                                    .gap(px(8.0))
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.start_qr_login(cx);
                                                        }),
                                                    )
                                                    .child(
                                                        svg()
                                                            .path("icons/refresh.svg")
                                                            .size(px(24.0))
                                                            .text_color(t.accent),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(12.0))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(rgba(0xffffffff))
                                                            .child("点击刷新二维码"),
                                                    ),
                                            )
                                        },
                                    )
                                    .when(qr_status == QrStatus::Scanned, |el| {
                                        el.child(
                                            div()
                                                .absolute()
                                                .inset_0()
                                                .bg(rgba(0x000000d9))
                                                .flex()
                                                .flex_col()
                                                .items_center()
                                                .justify_center()
                                                .gap(px(6.0))
                                                .child(
                                                    svg()
                                                        .path("icons/check.svg")
                                                        .size(px(28.0))
                                                        .text_color(t.accent),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .font_weight(FontWeight::BOLD)
                                                        .text_color(rgba(0xffffffff))
                                                        .child("扫描成功"),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(10.5))
                                                        .text_color(rgba(0xd4d4d8ff))
                                                        .child("请在手机端确认授权"),
                                                ),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(t.text_muted)
                                    .child(status_text),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .pt(px(12.0))
                                    .border_t_1()
                                    .border_color(t.border)
                                    .child(
                                        div()
                                            .id("demo-login-btn")
                                            .w_full()
                                            .py(px(8.0))
                                            .rounded(px(8.0))
                                            .bg(t.card_hover)
                                            .border_1()
                                            .border_color(t.border)
                                            .hover(|s| s.bg(t.card_active))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(6.0))
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(t.text_primary)
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                    this.use_demo_login(cx);
                                                }),
                                            )
                                            .child(
                                                svg()
                                                    .path("icons/user.svg")
                                                    .size(px(14.0))
                                                    .text_color(t.text_muted),
                                            )
                                            .child("以体验账号登录"),
                                    ),
                            )
                            .into_any_element()
                    } else {
                        div()
                            .p(px(24.0))
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(t.text_primary)
                                            .child("网易云音乐 Cookie (MUSIC_U)"),
                                    )
                                    .child(self.cookie_input.clone())
                                    .when(!cookie_err.is_empty(), |el| {
                                        el.child(
                                            div()
                                                .text_size(px(11.0))
                                                .text_color(t.accent)
                                                .child(cookie_err),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .id("cookie-login-submit")
                                    .w_full()
                                    .py(px(10.0))
                                    .rounded(px(9.0))
                                    .bg(t.accent)
                                    .text_color(t.accent_text)
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::BOLD)
                                    .cursor_pointer()
                                    .hover(|s| s.bg(t.accent_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            if !this.is_verifying_cookie {
                                                this.handle_cookie_login(cx);
                                            }
                                        }),
                                    )
                                    .child(if is_verifying {
                                        "正在校验登录凭证..."
                                    } else {
                                        "登录"
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(t.text_muted)
                                    .child("提示：可在浏览器打开 music.163.com 登录后，从开发者工具 Cookies 中复制 MUSIC_U 的值（支持 Ctrl+V 粘贴）。"),
                            )
                            .into_any_element()
                    }),
            )
    }
}
