use crate::app::CloudMusicApp;
use gpui::{
    Context, FontWeight, Hsla, MouseButton, Render, WeakEntity, Window, WindowControlArea, div,
    prelude::*, px, relative, rgba, svg,
};
use std::sync::{Arc, Mutex};

pub const DESKTOP_LYRICS_WIDTH: f32 = 860.0;
pub const DESKTOP_LYRICS_HEIGHT: f32 = 116.0;

#[derive(Clone, Copy)]
pub struct DesktopLyricsPalette {
    pub name: &'static str,
    pub sung: Hsla,
    pub unsung: Hsla,
    pub swatch: Hsla,
}

pub fn desktop_lyrics_palette(scheme: u8) -> DesktopLyricsPalette {
    match scheme % 4 {
        0 => DesktopLyricsPalette {
            name: "流光暖金",
            sung: rgba(0xffe28aff).into(),
            unsung: rgba(0xffffffff).into(),
            swatch: rgba(0xffd970ff).into(),
        },
        1 => DesktopLyricsPalette {
            name: "云音绯樱",
            sung: rgba(0xff9da2ff).into(),
            unsung: rgba(0xfff8f8ff).into(),
            swatch: rgba(0xff7880ff).into(),
        },
        2 => DesktopLyricsPalette {
            name: "翠竹流光",
            sung: rgba(0x7ef7dcff).into(),
            unsung: rgba(0xf5fffdff).into(),
            swatch: rgba(0x52e6c6ff).into(),
        },
        _ => DesktopLyricsPalette {
            name: "纯净冰晶",
            sung: rgba(0xffffffff).into(),
            unsung: rgba(0xd0daecf2).into(),
            swatch: rgba(0xf0f5ffff).into(),
        },
    }
}

#[derive(Clone)]
pub struct DesktopLyricsSnapshot {
    pub visible: bool,
    pub title: String,
    pub artist: String,
    pub primary_lyric: String,
    pub line_progress: f32,
    pub has_song: bool,
    pub is_playing: bool,
    pub locked: bool,
    pub font_size: f32,
    pub scheme: u8,
    pub backdrop: bool,
    pub accent: Hsla,
    pub origin: Option<(f32, f32)>,
}

impl Default for DesktopLyricsSnapshot {
    fn default() -> Self {
        Self {
            visible: true,
            title: "网易云音乐".to_string(),
            artist: "准备播放".to_string(),
            primary_lyric: "网易云音乐 · 聆听心动瞬间".to_string(),
            line_progress: 1.0,
            has_song: false,
            is_playing: false,
            locked: false,
            font_size: 28.0,
            scheme: 0,
            backdrop: false,
            accent: rgba(0xf04d52ff).into(),
            origin: None,
        }
    }
}

/// Checks directly via Win32 screen coordinates whether the cursor is still inside this window.
/// Immune to GPUI's `WM_NCMOUSELEAVE` false-negative when crossing from `HTCAPTION` (drag lyric)
/// into `HTCLIENT` (toolbar buttons).
#[cfg(target_os = "windows")]
fn is_cursor_inside_window(window: &Window) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    #[repr(C)]
    #[derive(Default)]
    struct WinPoint {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct WinRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetCursorPos(lp_point: *mut WinPoint) -> i32;
        fn GetWindowRect(hwnd: isize, lp_rect: *mut WinRect) -> i32;
        fn IsWindowVisible(hwnd: isize) -> i32;
    }

    let Ok(handle) = <Window as HasWindowHandle>::window_handle(window) else {
        return window.is_window_hovered();
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return window.is_window_hovered();
    };
    let hwnd = win32.hwnd.get();

    unsafe {
        if IsWindowVisible(hwnd) == 0 {
            return false;
        }
        let mut pt = WinPoint::default();
        let mut rc = WinRect::default();
        if GetCursorPos(&mut pt) != 0 && GetWindowRect(hwnd, &mut rc) != 0 {
            pt.x >= rc.left && pt.x < rc.right && pt.y >= rc.top && pt.y < rc.bottom
        } else {
            window.is_window_hovered()
        }
    }
}

#[cfg(not(target_os = "windows"))]
fn is_cursor_inside_window(window: &Window) -> bool {
    window.is_window_hovered()
}

#[cfg(target_os = "windows")]
pub fn configure_desktop_lyrics_native_window(window: &Window, click_through: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowPos(
            hwnd: isize,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn GetWindowLongW(hwnd: isize, index: i32) -> i32;
        fn SetWindowLongW(hwnd: isize, index: i32, new_long: i32) -> i32;
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            dw_attribute: u32,
            pv_attribute: *const c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    const HWND_TOPMOST: isize = -1;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TRANSPARENT: i32 = 0x0000_0020;

    // Eliminate Windows 11 DWM 1px outer frame border & outer window shadow box
    const DWMWA_NCRENDERING_POLICY: u32 = 2;
    const DWMNCRP_DISABLED: u32 = 1;
    const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
    const DWMWCP_DONOTROUND: u32 = 1;
    const DWMWA_BORDER_COLOR: u32 = 34;
    const DWMWA_COLOR_NONE: u32 = 0xFFFF_FFFE;

    let Ok(handle) = <Window as HasWindowHandle>::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = win32.hwnd.get();

    unsafe {
        let nc_disabled = DWMNCRP_DISABLED;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_NCRENDERING_POLICY,
            &nc_disabled as *const u32 as *const c_void,
            4,
        );
        let no_round = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &no_round as *const u32 as *const c_void,
            4,
        );
        let no_border = DWMWA_COLOR_NONE;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &no_border as *const u32 as *const c_void,
            4,
        );

        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
        let next_ex = if click_through {
            ex_style | WS_EX_TRANSPARENT
        } else {
            ex_style & !WS_EX_TRANSPARENT
        };
        if next_ex != ex_style {
            SetWindowLongW(hwnd, GWL_EXSTYLE, next_ex);
        }
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}

#[cfg(not(target_os = "windows"))]
pub fn configure_desktop_lyrics_native_window(_window: &Window, _click_through: bool) {}

#[cfg(target_os = "windows")]
pub fn set_desktop_lyrics_window_visible(window: &Window, visible: bool, click_through: bool) {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn ShowWindow(hwnd: isize, cmd_show: i32) -> i32;
        fn SetWindowPos(
            hwnd: isize,
            hwnd_insert_after: isize,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn GetWindowLongW(hwnd: isize, index: i32) -> i32;
        fn SetWindowLongW(hwnd: isize, index: i32, new_long: i32) -> i32;
    }

    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: isize,
            dw_attribute: u32,
            pv_attribute: *const c_void,
            cb_attribute: u32,
        ) -> i32;
    }

    const SW_HIDE: i32 = 0;
    const SW_SHOWNOACTIVATE: i32 = 4;
    const HWND_TOPMOST: isize = -1;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    const SWP_HIDEWINDOW: u32 = 0x0080;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TRANSPARENT: i32 = 0x0000_0020;
    const DWMWA_CLOAK: u32 = 13;

    let Ok(handle) = <Window as HasWindowHandle>::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(win32) = handle.as_raw() else {
        return;
    };
    let hwnd = win32.hwnd.get();

    unsafe {
        if visible {
            let cloak: u32 = 0;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_CLOAK,
                &cloak as *const u32 as *const c_void,
                4,
            );
            ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        } else {
            let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE);
            if (ex_style & WS_EX_TRANSPARENT) == 0 {
                SetWindowLongW(hwnd, GWL_EXSTYLE, ex_style | WS_EX_TRANSPARENT);
            }
            let cloak: u32 = 1;
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_CLOAK,
                &cloak as *const u32 as *const c_void,
                4,
            );
            SetWindowPos(
                hwnd,
                0,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_HIDEWINDOW,
            );
            ShowWindow(hwnd, SW_HIDE);
        }
    }

    if visible {
        configure_desktop_lyrics_native_window(window, click_through);
    }
}

#[cfg(not(target_os = "windows"))]
pub fn set_desktop_lyrics_window_visible(_window: &Window, _visible: bool, _click_through: bool) {}

fn render_karaoke_primary(
    text: &str,
    font_size: f32,
    progress: f32,
    palette: &DesktopLyricsPalette,
) -> impl IntoElement {
    let owned = text.to_string();
    let clamped = progress.clamp(0.0, 1.0);
    let contour: Hsla = rgba(0x06080ee8).into();
    let soft_shadow: Hsla = rgba(0x0000008a).into();

    let contour_offsets: [(f32, f32); 6] = [
        (-1.2, 0.0),
        (1.2, 0.0),
        (0.0, -1.2),
        (0.0, 1.2),
        (-0.85, -0.85),
        (0.85, 0.85),
    ];

    let mut root = div()
        .relative()
        .text_size(px(font_size))
        .font_weight(FontWeight::BOLD)
        // Soft ambient drop shadows for depth over bright wallpapers
        .child(
            div()
                .absolute()
                .left(px(0.0))
                .top(px(2.4))
                .text_color(soft_shadow)
                .whitespace_nowrap()
                .child(owned.clone()),
        )
        .child(
            div()
                .absolute()
                .left(px(0.9))
                .top(px(1.8))
                .text_color(soft_shadow)
                .whitespace_nowrap()
                .child(owned.clone()),
        );

    for (dx, dy) in contour_offsets {
        root = root.child(
            div()
                .absolute()
                .left(px(dx))
                .top(px(dy))
                .text_color(contour)
                .whitespace_nowrap()
                .child(owned.clone()),
        );
    }

    // In-flow base unsung text (establishes exact natural width & height)
    root = root.child(
        div()
            .whitespace_nowrap()
            .text_color(palette.unsung)
            .child(owned.clone()),
    );

    // Sub-pixel karaoke sung highlight sweep
    if clamped > 0.002 {
        root = root.child(
            div()
                .absolute()
                .left_0()
                .top_0()
                .bottom_0()
                .w(relative(clamped))
                .flex()
                .justify_start()
                .overflow_hidden()
                .child(
                    div()
                        .flex_shrink_0()
                        .whitespace_nowrap()
                        .text_color(palette.sung)
                        .child(owned),
                ),
        );
    }

    root
}

pub struct DesktopLyricsView {
    app: WeakEntity<CloudMusicApp>,
    state: Arc<Mutex<DesktopLyricsSnapshot>>,
    is_hovered: bool,
    hover_watch_active: bool,
}

impl DesktopLyricsView {
    pub fn new(
        app: WeakEntity<CloudMusicApp>,
        state: Arc<Mutex<DesktopLyricsSnapshot>>,
    ) -> Self {
        Self {
            app,
            state,
            is_hovered: false,
            hover_watch_active: false,
        }
    }

    fn ensure_hover_watcher(&mut self, cx: &mut Context<Self>) {
        if self.hover_watch_active {
            return;
        }
        self.hover_watch_active = true;
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(120))
                    .await;
                let keep_watching = this
                    .update(cx, |view, cx| {
                        if view.is_hovered {
                            cx.notify();
                            true
                        } else {
                            view.hover_watch_active = false;
                            false
                        }
                    })
                    .unwrap_or(false);
                if !keep_watching {
                    break;
                }
            }
        })
        .detach();
    }
}

impl Render for DesktopLyricsView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let origin = window.bounds().origin;
        let snap = {
            let mut st = self.state.lock().unwrap();
            if st.visible {
                st.origin = Some((f32::from(origin.x), f32::from(origin.y)));
            }
            st.clone()
        };

        if !snap.visible {
            self.is_hovered = false;
            return div()
                .id("desktop-lyrics-hidden")
                .size_full()
                .bg(rgba(0x00000000));
        }

        let cursor_in_win = is_cursor_inside_window(window);
        if !cursor_in_win {
            self.is_hovered = false;
        }

        let palette = desktop_lyrics_palette(snap.scheme);
        let show_controls = self.is_hovered && cursor_in_win && !snap.locked;

        // Single-line stage backdrop: pure floating by default, subtle glass pill on hover, or compact mist pill if backdrop enabled
        let (stage_bg, stage_border, stage_shadow): (Hsla, Hsla, bool) = if show_controls {
            (rgba(0x10131c7c).into(), rgba(0xffffff24).into(), false)
        } else if snap.backdrop {
            (rgba(0x0f121ab4).into(), rgba(0xffffff1c).into(), true)
        } else {
            (rgba(0x00000002).into(), rgba(0x00000000).into(), false)
        };

        // When controls are visible, expand the contiguous DWM hit-bridge over both toolbar and lyric stage
        // so moving from short lyrics up to any toolbar button never drops hover.
        let hover_zone_bg: Hsla = if show_controls {
            rgba(0x00000002).into()
        } else {
            rgba(0x00000000).into()
        };

        let app_prev = self.app.clone();
        let app_play = self.app.clone();
        let app_next = self.app.clone();
        let app_scheme = self.app.clone();
        let app_backdrop = self.app.clone();
        let app_smaller = self.app.clone();
        let app_larger = self.app.clone();
        let app_lock = self.app.clone();
        let app_close = self.app.clone();

        let icon_btn = |id: &'static str, icon: &'static str, size_px: f32| {
            div()
                .id(id)
                .size(px(24.0))
                .rounded_full()
                .flex()
                .items_center()
                .justify_center()
                .cursor_pointer()
                .hover(|s| s.bg(rgba(0xffffff24)))
                .child(
                    svg()
                        .path(icon)
                        .size(px(size_px))
                        .text_color(rgba(0xf4f6fbee)),
                )
        };

        div()
            .id("desktop-lyrics-root")
            .size_full()
            .bg(rgba(0x00000000))
            // Keep >= 10px top clearance so GPUI Windows never treats top pixels as HTTOP resize border
            .pt(px(10.0))
            .pb(px(4.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .font_family("Microsoft YaHei UI")
            .child(
                div()
                    .id("desktop-lyrics-hover-zone")
                    .min_w(px(600.0))
                    .max_w_full()
                    .px(px(14.0))
                    .py(px(4.0))
                    .rounded(px(26.0))
                    .bg(hover_zone_bg)
                    .flex()
                    .flex_col()
                    .items_center()
                    .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                        if this.is_hovered != *hovered {
                            this.is_hovered = *hovered;
                            if *hovered {
                                this.ensure_hover_watcher(cx);
                            }
                            cx.notify();
                        }
                    }))
                    // Reserved 38px top slot (34px pill + 4px bottom bridge, zero gap) so lyrics never jump vertically
                    .child(
                        div()
                            .h(px(38.0))
                            .pb(px(4.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(show_controls, |slot| {
                                slot.child(
                                    div()
                                        .id("desktop-lyrics-toolbar")
                                        .h(px(34.0))
                                        .px(px(12.0))
                                        .rounded_full()
                                        .bg(rgba(0x11141eec))
                                        .border_1()
                                        .border_color(rgba(0xffffff2a))
                                        .shadow_md()
                                        .flex()
                                        .items_center()
                                        .gap(px(7.0))
                                        // Draggable track badge
                                        .child(
                                            div()
                                                .id("desktop-lyrics-drag-header")
                                                .h_full()
                                                .max_w(px(195.0))
                                                .pr(px(3.0))
                                                .flex()
                                                .items_center()
                                                .gap(px(6.0))
                                                .overflow_hidden()
                                                .window_control_area(WindowControlArea::Drag)
                                                .child(
                                                    div()
                                                        .size(px(7.0))
                                                        .rounded_full()
                                                        .flex_shrink_0()
                                                        .bg(if snap.is_playing {
                                                            palette.swatch
                                                        } else {
                                                            rgba(0xffffff48).into()
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(11.5))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(rgba(0xeef1f8e4))
                                                        .overflow_hidden()
                                                        .whitespace_nowrap()
                                                        .child(if snap.has_song {
                                                            format!(
                                                                "{} · {}",
                                                                snap.title, snap.artist
                                                            )
                                                        } else {
                                                            "云音乐 · 桌面歌词".to_string()
                                                        }),
                                                ),
                                        )
                                        .child(div().w(px(1.0)).h(px(13.0)).bg(rgba(0xffffff1e)))
                                        // Center playback jewel cluster
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(3.0))
                                                .child(
                                                    icon_btn("dl-prev", "icons/skip-back.svg", 12.5)
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            move |_, window, cx| {
                                                                if let Some(app) =
                                                                    app_prev.upgrade()
                                                                {
                                                                    let _ =
                                                                        app.update(cx, |a, cx| {
                                                                            a.prev_track(cx);
                                                                        });
                                                                }
                                                                window.refresh();
                                                            },
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .id("dl-play")
                                                        .size(px(26.0))
                                                        .rounded_full()
                                                        .bg(rgba(0xf04d52ee))
                                                        .hover(|s| s.bg(rgba(0xff5d62ff)))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            move |_, window, cx| {
                                                                if let Some(app) =
                                                                    app_play.upgrade()
                                                                {
                                                                    let _ =
                                                                        app.update(cx, |a, cx| {
                                                                            a.toggle_play(cx);
                                                                        });
                                                                }
                                                                window.refresh();
                                                            },
                                                        )
                                                        .child(
                                                            svg()
                                                                .path(if snap.is_playing {
                                                                    "icons/pause.svg"
                                                                } else {
                                                                    "icons/play.svg"
                                                                })
                                                                .size(px(12.5))
                                                                .text_color(rgba(0xffffffff)),
                                                        ),
                                                )
                                                .child(
                                                    icon_btn(
                                                        "dl-next",
                                                        "icons/skip-forward.svg",
                                                        12.5,
                                                    )
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        move |_, window, cx| {
                                                            if let Some(app) = app_next.upgrade() {
                                                                let _ = app.update(cx, |a, cx| {
                                                                    a.next_track(cx);
                                                                });
                                                            }
                                                            window.refresh();
                                                        },
                                                    ),
                                                ),
                                        )
                                        .child(div().w(px(1.0)).h(px(13.0)).bg(rgba(0xffffff1e)))
                                        // Style & Typography cluster: Color Swatch + Backdrop Toggle + A-/A+
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(3.0))
                                                .child(
                                                    div()
                                                        .id("dl-scheme")
                                                        .h(px(24.0))
                                                        .px(px(7.0))
                                                        .rounded_full()
                                                        .flex()
                                                        .items_center()
                                                        .gap(px(4.0))
                                                        .cursor_pointer()
                                                        .hover(|s| s.bg(rgba(0xffffff24)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            move |_, window, cx| {
                                                                if let Some(app) =
                                                                    app_scheme.upgrade()
                                                                {
                                                                    let _ =
                                                                        app.update(cx, |a, cx| {
                                                                            a.cycle_desktop_lyrics_scheme(cx);
                                                                        });
                                                                }
                                                                window.refresh();
                                                            },
                                                        )
                                                        .child(
                                                            div()
                                                                .size(px(11.0))
                                                                .rounded_full()
                                                                .bg(palette.swatch)
                                                                .border_1()
                                                                .border_color(rgba(0xffffff88)),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(11.0))
                                                                .font_weight(FontWeight::MEDIUM)
                                                                .text_color(rgba(0xf0f2f8e8))
                                                                .child(palette.name),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .id("dl-backdrop")
                                                        .h(px(24.0))
                                                        .px(px(8.0))
                                                        .rounded_full()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .text_size(px(11.0))
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .bg(if snap.backdrop {
                                                            rgba(0xffffff2a)
                                                        } else {
                                                            rgba(0x00000000)
                                                        })
                                                        .text_color(if snap.backdrop {
                                                            rgba(0xffffffff)
                                                        } else {
                                                            rgba(0xe8ecf6d8)
                                                        })
                                                        .hover(|s| s.bg(rgba(0xffffff24)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            move |_, window, cx| {
                                                                if let Some(app) =
                                                                    app_backdrop.upgrade()
                                                                {
                                                                    let _ =
                                                                        app.update(cx, |a, cx| {
                                                                            a.toggle_desktop_lyrics_backdrop(cx);
                                                                        });
                                                                }
                                                                window.refresh();
                                                            },
                                                        )
                                                        .child("衬底"),
                                                )
                                                .child(
                                                    div()
                                                        .id("dl-font-minus")
                                                        .h(px(24.0))
                                                        .px(px(6.5))
                                                        .rounded_full()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .text_size(px(11.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgba(0xf0f2f8e8))
                                                        .hover(|s| s.bg(rgba(0xffffff24)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            move |_, window, cx| {
                                                                if let Some(app) =
                                                                    app_smaller.upgrade()
                                                                {
                                                                    let _ =
                                                                        app.update(cx, |a, cx| {
                                                                            a.adjust_desktop_lyrics_font(-2.0, cx);
                                                                        });
                                                                }
                                                                window.refresh();
                                                            },
                                                        )
                                                        .child("A-"),
                                                )
                                                .child(
                                                    div()
                                                        .id("dl-font-plus")
                                                        .h(px(24.0))
                                                        .px(px(6.5))
                                                        .rounded_full()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .text_size(px(11.0))
                                                        .font_weight(FontWeight::SEMIBOLD)
                                                        .text_color(rgba(0xf0f2f8e8))
                                                        .hover(|s| s.bg(rgba(0xffffff24)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            move |_, window, cx| {
                                                                if let Some(app) =
                                                                    app_larger.upgrade()
                                                                {
                                                                    let _ =
                                                                        app.update(cx, |a, cx| {
                                                                            a.adjust_desktop_lyrics_font(2.0, cx);
                                                                        });
                                                                }
                                                                window.refresh();
                                                            },
                                                        )
                                                        .child("A+"),
                                                ),
                                        )
                                        .child(div().w(px(1.0)).h(px(13.0)).bg(rgba(0xffffff1e)))
                                        // Lock & Close
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .gap(px(2.0))
                                                .child(
                                                    icon_btn("dl-lock", "icons/lock.svg", 12.5)
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(
                                                                move |this, _, window, cx| {
                                                                    this.is_hovered = false;
                                                                    configure_desktop_lyrics_native_window(
                                                                        window, true,
                                                                    );
                                                                    if let Some(app) =
                                                                        app_lock.upgrade()
                                                                    {
                                                                        let _ = app.update(
                                                                            cx,
                                                                            |a, cx| {
                                                                                a.toggle_desktop_lyrics_lock(cx);
                                                                            },
                                                                        );
                                                                    }
                                                                    cx.notify();
                                                                },
                                                            ),
                                                        ),
                                                )
                                                .child(
                                                    div()
                                                        .id("dl-close")
                                                        .size(px(24.0))
                                                        .rounded_full()
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .hover(|s| s.bg(rgba(0xf04d5248)))
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(
                                                                move |this, _, window, cx| {
                                                                    this.is_hovered = false;
                                                                    if let Ok(mut st) =
                                                                        this.state.lock()
                                                                    {
                                                                        st.visible = false;
                                                                    }
                                                                    set_desktop_lyrics_window_visible(
                                                                        window, false, true,
                                                                    );
                                                                    if let Some(app) =
                                                                        app_close.upgrade()
                                                                    {
                                                                        let _ = app.update(
                                                                            cx,
                                                                            |a, cx| {
                                                                                a.mark_desktop_lyrics_hidden(
                                                                                    true, cx,
                                                                                );
                                                                            },
                                                                        );
                                                                    }
                                                                    cx.notify();
                                                                },
                                                            ),
                                                        )
                                                        .child(
                                                            svg()
                                                                .path("icons/x.svg")
                                                                .size(px(13.0))
                                                                .text_color(rgba(0xf4f6fbee)),
                                                        ),
                                                ),
                                        ),
                                )
                            }),
                    )
                    // Single-Line Content-Hugging Floating Lyric Stage (Draggable when unlocked)
                    .child(
                        div()
                            .id("desktop-lyrics-stage")
                            .min_w(px(220.0))
                            .max_w(px(824.0))
                            .px(px(26.0))
                            .py(px(8.0))
                            .rounded_full()
                            .bg(if snap.locked && !snap.backdrop {
                                rgba(0x00000000).into()
                            } else {
                                stage_bg
                            })
                            .border_1()
                            .border_color(stage_border)
                            .when(stage_shadow, |d| d.shadow_md())
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(!snap.locked, |d| {
                                d.window_control_area(WindowControlArea::Drag)
                            })
                            .child(
                                div()
                                    .max_w_full()
                                    .px(px(4.0))
                                    .py(px(2.0))
                                    .flex()
                                    .justify_center()
                                    .child(render_karaoke_primary(
                                        &snap.primary_lyric,
                                        snap.font_size,
                                        snap.line_progress,
                                        &palette,
                                    )),
                            ),
                    ),
            )
    }
}
