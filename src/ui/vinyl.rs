use crate::app::CloudMusicApp;
use crate::audio::SPECTRUM_BARS;
use crate::models::{SpectrumMode, VinylTab, format_count_short};
use gpui::{
    Bounds, Context, Corners, FontWeight, Hsla, MouseButton, MouseDownEvent, ObjectFit,
    ScrollWheelEvent, Window, WindowControlArea, canvas, div, fill, img, point, prelude::*, px,
    rgba, size, svg,
};
use std::time::{Duration, Instant};

impl CloudMusicApp {
    pub fn render_vinyl_player(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.theme;
        let current_song = self.current_song.clone();
        let cover_url = current_song
            .as_ref()
            .map(|s| s.al.pic_url.clone())
            .unwrap_or_default();
        let cover_img = self.vinyl_cover_image(&cover_url, window, cx);

        let song_name = current_song
            .as_ref()
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "未知音乐".to_string());
        let artist_names = current_song
            .as_ref()
            .map(|s| s.artist_names())
            .unwrap_or_else(|| "云音乐".to_string());
        let album_name = current_song
            .as_ref()
            .map(|s| s.al.name.clone())
            .unwrap_or_else(|| "未知专辑".to_string());
        let song_id = current_song.as_ref().map(|s| s.id);
        let is_liked = song_id.map(|id| self.is_liked(id)).unwrap_or(false);

        let is_playing = self.is_playing;
        let active_tab = self.vinyl_tab;
        let lyrics = self.lyrics.clone();
        let active_lyric_idx = self.current_lyric_index;
        let focus_t = self.lyric_focus_progress.clamp(0.0, 1.0);
        let focus_ease = 1.0 - (1.0 - focus_t).powi(3);
        let comment_badge = format_count_short(self.comment_count);
        let angle_rad = self.vinyl_angle_deg.to_radians();

        let bars = self.spectrum_bars;
        let peaks = self.spectrum_peaks;
        let spec_mode = self.spectrum_mode;
        let is_dark = t.is_dark();

        // Build right side content
        let right_content = if active_tab == VinylTab::Lyrics {
            let app_bg = t.app_bg;

            div()
                .relative()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(
                    div()
                        .id("vinyl-lyrics-scroll")
                        .track_scroll(&self.lyrics_scroll)
                        .size_full()
                        .overflow_y_scroll()
                        .px(px(16.0))
                        .pt(px(172.0))
                        .pb(px(210.0))
                        .flex()
                        .flex_col()
                        .gap(px(22.0))
                        .on_scroll_wheel(cx.listener(
                            |this, _: &ScrollWheelEvent, _, _cx| {
                                this.lyrics_manual_scroll_until =
                                    Some(Instant::now() + Duration::from_secs(3));
                            },
                        ))
                        .when(lyrics.is_empty(), |el| {
                            el.pt(px(0.0))
                                .pb(px(0.0))
                                .items_center()
                                .justify_center()
                                .child(
                                    svg()
                                        .path("icons/music.svg")
                                        .size(px(28.0))
                                        .text_color(t.text_subtle),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(t.text_muted)
                                        .child("纯音乐，请欣赏"),
                                )
                        })
                        .children(lyrics.into_iter().enumerate().map(|(idx, line)| {
                            let is_active = idx == active_lyric_idx;
                            let dist =
                                (idx as isize - active_lyric_idx as isize).unsigned_abs();
                            let seek_time = line.time;

                            let (font_sz, base_opacity) = if is_active {
                                (17.0 + 6.0 * focus_ease, 0.72 + 0.28 * focus_ease)
                            } else {
                                match dist {
                                    1 => (15.5, 0.56),
                                    2 => (14.5, 0.36),
                                    3 => (14.0, 0.23),
                                    _ => (13.5, 0.14),
                                }
                            };

                            let left_pad = if is_active {
                                10.0 + 6.0 * focus_ease
                            } else {
                                10.0
                            };

                            let accent_bar_h = 8.0 + 18.0 * focus_ease;

                            div()
                                .id(("lyric-line", idx))
                                .relative()
                                .pl(px(left_pad))
                                .py(px(if is_active { 4.0 } else { 1.0 }))
                                .flex()
                                .flex_col()
                                .gap(px(5.0))
                                .cursor_pointer()
                                .opacity(base_opacity)
                                .hover(|s| s.opacity(0.95))
                                .on_mouse_down(
                                    MouseButton::Left,
                                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                        this.seek(seek_time, cx);
                                    }),
                                )
                                // Animated crimson focus bar on the active line
                                .when(is_active, |el| {
                                    el.child(
                                        div()
                                            .absolute()
                                            .left_0()
                                            .top(px(7.0))
                                            .w(px(3.5))
                                            .h(px(accent_bar_h))
                                            .rounded_full()
                                            .bg(t.accent),
                                    )
                                })
                                .child(
                                    div()
                                        .text_size(px(font_sz))
                                        .font_weight(if is_active {
                                            FontWeight::BOLD
                                        } else {
                                            FontWeight::NORMAL
                                        })
                                        .text_color(if is_active {
                                            t.text_primary
                                        } else {
                                            t.text_secondary
                                        })
                                        .hover(|s| s.text_color(t.text_primary))
                                        .child(line.text),
                                )
                                .when_some(line.translation, |el, trans| {
                                    el.child(
                                        div()
                                            .text_size(px(if is_active { 13.0 } else { 11.5 }))
                                            .text_color(if is_active {
                                                t.text_secondary
                                            } else {
                                                t.text_subtle
                                            })
                                            .child(trans),
                                    )
                                })
                        })),
                )
                // Top soft fade vignette mask (click/scroll pass-through)
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _cx| {
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);
                            let ox = f32::from(bounds.origin.x);
                            let oy = f32::from(bounds.origin.y);
                            let steps = 16usize;
                            let strip_h = h / (steps as f32);
                            for s in 0..steps {
                                let t_frac = (s as f32) / (steps as f32);
                                let a = (1.0 - t_frac).powi(2);
                                let col = Hsla { a, ..app_bg };
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(px(ox), px(oy + (s as f32) * strip_h)),
                                        size(px(w), px(strip_h + 0.8)),
                                    ),
                                    col,
                                ));
                            }
                        },
                    )
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(64.0)),
                )
                // Bottom soft fade vignette mask (click/scroll pass-through)
                .child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _cx| {
                            let w = f32::from(bounds.size.width);
                            let h = f32::from(bounds.size.height);
                            let ox = f32::from(bounds.origin.x);
                            let oy = f32::from(bounds.origin.y);
                            let steps = 16usize;
                            let strip_h = h / (steps as f32);
                            for s in 0..steps {
                                let t_frac = ((s + 1) as f32) / (steps as f32);
                                let a = t_frac.powi(2);
                                let col = Hsla { a, ..app_bg };
                                window.paint_quad(fill(
                                    Bounds::new(
                                        point(px(ox), px(oy + (s as f32) * strip_h)),
                                        size(px(w), px(strip_h + 0.8)),
                                    ),
                                    col,
                                ));
                            }
                        },
                    )
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(76.0)),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .min_h_0()
                .p(px(12.0))
                .rounded(px(14.0))
                .bg(t.card_bg)
                .border_1()
                .border_color(t.border_subtle)
                .flex()
                .flex_col()
                .overflow_hidden()
                .child(self.render_song_comments(cx))
                .into_any_element()
        };

        div()
            .id("vinyl-player-root")
            .absolute()
            .inset_0()
            .bg(t.app_bg)
            .flex()
            .flex_col()
            .overflow_hidden()
            // Top Header Bar (Left Close | Center Native Drag | Right Like)
            .child(
                div()
                    .id("vinyl-header")
                    .relative()
                    .h(px(60.0))
                    .px(px(28.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_shrink_0()
                    // Close button (outside drag area)
                    .child(
                        div()
                            .id("vinyl-close-btn")
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .px(px(14.0))
                            .py(px(6.0))
                            .rounded(px(9.0))
                            .bg(t.card_bg)
                            .border_1()
                            .border_color(t.border)
                            .text_size(px(12.0))
                            .text_color(t.text_secondary)
                            .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                            .cursor_pointer()
                            .flex_shrink_0()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    this.is_vinyl_open = false;
                                    cx.notify();
                                    cx.stop_propagation();
                                }),
                            )
                            .child(
                                svg()
                                    .path("icons/chevron-down.svg")
                                    .size(px(15.0))
                                    .text_color(t.text_secondary),
                            )
                            .child("收起唱机"),
                    )
                    // Center Song Title & Artist (Native Windows Drag Area)
                    .child(
                        div()
                            .id("vinyl-drag-center")
                            .flex_1()
                            .h_full()
                            .px(px(16.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .overflow_hidden()
                            .window_control_area(WindowControlArea::Drag)
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(t.text_primary)
                                    .max_w(px(420.0))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(song_name),
                            )
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .text_color(t.text_muted)
                                    .max_w(px(420.0))
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(artist_names),
                            ),
                    )
                    // Right Desktop Lyrics + Like Buttons
                    .child(
                        div()
                            .w(px(108.0))
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .id("vinyl-desktop-lyrics-btn")
                                    .size(px(34.0))
                                    .rounded(px(999.0))
                                    .bg(if self.is_desktop_lyrics_open {
                                        t.accent_soft
                                    } else {
                                        t.card_bg
                                    })
                                    .border_1()
                                    .border_color(if self.is_desktop_lyrics_open {
                                        t.accent_border
                                    } else {
                                        t.border
                                    })
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(if self.is_desktop_lyrics_open {
                                        t.accent
                                    } else {
                                        t.text_muted
                                    })
                                    .hover(|s| s.bg(t.card_hover).text_color(t.accent))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.toggle_desktop_lyrics(cx);
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .on_mouse_down(
                                        MouseButton::Right,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.toggle_desktop_lyrics_lock(cx);
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .child("词"),
                            )
                            .when_some(song_id, |el, id| {
                                el.child(
                                    div()
                                        .id("vinyl-like-btn")
                                        .size(px(34.0))
                                        .rounded(px(999.0))
                                        .bg(t.card_bg)
                                        .border_1()
                                        .border_color(t.border)
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .text_color(if is_liked { t.heart } else { t.text_muted })
                                        .hover(|s| s.bg(t.card_hover).text_color(t.heart))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                this.toggle_like(id, None, cx);
                                                cx.stop_propagation();
                                            }),
                                        )
                                        .child(
                                            svg()
                                                .path(if is_liked {
                                                    "icons/heart-filled.svg"
                                                } else {
                                                    "icons/heart.svg"
                                                })
                                                .size(px(16.0))
                                                .text_color(if is_liked {
                                                    t.heart
                                                } else {
                                                    t.text_muted
                                                }),
                                        ),
                                )
                            }),
                    ),
            )
            // Main 2-column area: Left Turntable | Right Lyrics / Comments
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .px(px(40.0))
                    .py(px(8.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(48.0))
                    .overflow_hidden()
                    // Left Column: Turntable + Transport
                    .child(
                        div()
                            .relative()
                            .w(px(340.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            // Soft ambient cover-color aura behind the vinyl platter in light mode
                            .when_some(
                                if !is_dark { t.cover_tint } else { None },
                                |el, tint| {
                                    el.child(
                                        canvas(
                                            |_, _, _| {},
                                            move |bounds, _, window, _cx| {
                                                let cx_p = f32::from(bounds.origin.x)
                                                    + f32::from(bounds.size.width) * 0.5;
                                                let cy_p = f32::from(bounds.origin.y) + 154.0;
                                                for &(radius, alpha) in &[
                                                    (230.0_f32, 0.08_f32),
                                                    (196.0_f32, 0.11_f32),
                                                    (170.0_f32, 0.14_f32),
                                                ] {
                                                    let col = Hsla {
                                                        a: (alpha * tint.a).clamp(0.0, 1.0),
                                                        ..tint
                                                    };
                                                    let mut q = fill(
                                                        Bounds::new(
                                                            point(
                                                                px(cx_p - radius),
                                                                px(cy_p - radius),
                                                            ),
                                                            size(
                                                                px(radius * 2.0),
                                                                px(radius * 2.0),
                                                            ),
                                                        ),
                                                        col,
                                                    );
                                                    q.corner_radii = Corners::all(px(radius));
                                                    window.paint_quad(q);
                                                }
                                            },
                                        )
                                        .absolute()
                                        .inset_0(),
                                    )
                                },
                            )
                            .child(
                                // Machined Turntable Plinth Ring + Obsidian Vinyl Platter
                                div()
                                    .size(px(308.0))
                                    .rounded_full()
                                    .bg(t.card_bg)
                                    .border_1()
                                    .border_color(t.border)
                                    .shadow_lg()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .id("vinyl-platter")
                                            .relative()
                                            .size(px(290.0))
                                            .rounded(px(999.0))
                                            .bg(rgba(0x141418ff))
                                            .border_2()
                                            .border_color(rgba(0x2a2a33ff))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                    this.toggle_play(cx);
                                                }),
                                            )
                                            // Groove rings & rotating shimmer painted via GPUI canvas
                                            .child(
                                                canvas(
                                                    |_, _, _| {},
                                                    move |bounds, _, window, _cx| {
                                                        let cx_p = f32::from(bounds.origin.x)
                                                            + f32::from(bounds.size.width) * 0.5;
                                                        let cy_p = f32::from(bounds.origin.y)
                                                            + f32::from(bounds.size.height) * 0.5;

                                                        // Subtle vinyl sheen arc along outer grooves rotating in sync
                                                        for k in 0..2 {
                                                            let base_a = angle_rad
                                                                + (k as f32) * std::f32::consts::PI;
                                                            for step in -4_i32..=4_i32 {
                                                                let a =
                                                                    base_a + (step as f32) * 0.085;
                                                                let falloff = 1.0_f32
                                                                    - (step.abs() as f32 / 5.0);
                                                                for &(r, sz) in &[
                                                                    (114.0_f32, 3.0_f32),
                                                                    (126.0_f32, 2.5_f32),
                                                                ] {
                                                                    let mx = cx_p + a.cos() * r;
                                                                    let my = cy_p + a.sin() * r;
                                                                    let dot_bounds = Bounds::new(
                                                                        point(
                                                                            px(mx - sz * 0.5),
                                                                            px(my - sz * 0.5),
                                                                        ),
                                                                        size(px(sz), px(sz)),
                                                                    );
                                                                    let alpha = (0.04_f32
                                                                        + falloff * 0.10_f32)
                                                                        .min(0.16_f32);
                                                                    let col = Hsla {
                                                                        h: 0.0,
                                                                        s: 0.0,
                                                                        l: 1.0,
                                                                        a: alpha,
                                                                    };
                                                                    let mut q =
                                                                        fill(dot_bounds, col);
                                                                    q.corner_radii =
                                                                        Corners::all(px(99.0));
                                                                    window.paint_quad(q);
                                                                }
                                                            }
                                                        }
                                                    },
                                                )
                                                .absolute()
                                                .inset_0(),
                                            )
                                            // Inner Vinyl Rings
                                            .child(
                                                div()
                                                    .size(px(264.0))
                                                    .rounded(px(999.0))
                                                    .border_1()
                                                    .border_color(rgba(0xffffff14))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        div()
                                                            .size(px(234.0))
                                                            .rounded(px(999.0))
                                                            .border_1()
                                                            .border_color(rgba(0xffffff0f))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .child(
                                                                // Center Circular Rotating Album Cover
                                                                div()
                                                                    .relative()
                                                                    .size(px(184.0))
                                                                    .rounded_full()
                                                                    .overflow_hidden()
                                                                    .border_2()
                                                                    .border_color(rgba(0x0a0a0cff))
                                                                    .flex()
                                                                    .items_center()
                                                                    .justify_center()
                                                                    .child(
                                                                        img(cover_img)
                                                                            .size_full()
                                                                            .rounded_full()
                                                                            .object_fit(
                                                                                ObjectFit::Cover,
                                                                            ),
                                                                    )
                                                                    // Spindle Hole
                                                                    .child(
                                                                        div()
                                                                            .absolute()
                                                                            .size(px(24.0))
                                                                            .rounded_full()
                                                                            .bg(rgba(0x101114ff))
                                                                            .border_2()
                                                                            .border_color(rgba(
                                                                                0x3a3c46ff,
                                                                            ))
                                                                            .flex()
                                                                            .items_center()
                                                                            .justify_center()
                                                                            .child(
                                                                                div()
                                                                                    .size(px(6.0))
                                                                                    .rounded_full()
                                                                                    .bg(rgba(
                                                                                        0x050507ff,
                                                                                    )),
                                                                            ),
                                                                    ),
                                                            ),
                                                    ),
                                            ),
                                    ),
                            )
                            // Album Badge + Quick Transport Controls
                            .child(
                                div()
                                    .mt(px(20.0))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(t.text_muted)
                                            .max_w(px(280.0))
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .child(album_name),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(12.0))
                                            .child(
                                                div()
                                                    .id("vinyl-prev-btn")
                                                    .size(px(36.0))
                                                    .rounded(px(999.0))
                                                    .bg(t.card_bg)
                                                    .border_1()
                                                    .border_color(t.border)
                                                    .text_color(t.text_secondary)
                                                    .hover(|s| {
                                                        s.bg(t.card_hover).text_color(t.text_primary)
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.prev_track(cx);
                                                        }),
                                                    )
                                                    .child(
                                                        svg()
                                                            .path("icons/skip-back.svg")
                                                            .size(px(16.0))
                                                            .text_color(t.text_secondary),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id("vinyl-play-btn")
                                                    .size(px(44.0))
                                                    .rounded(px(999.0))
                                                    .bg(t.accent)
                                                    .text_color(t.accent_text)
                                                    .shadow_md()
                                                    .hover(|s| s.bg(t.accent_hover))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.toggle_play(cx);
                                                        }),
                                                    )
                                                    .child(
                                                        svg()
                                                            .path(if is_playing {
                                                                "icons/pause.svg"
                                                            } else {
                                                                "icons/play.svg"
                                                            })
                                                            .size(px(17.5))
                                                            .text_color(t.accent_text),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id("vinyl-next-btn")
                                                    .size(px(36.0))
                                                    .rounded(px(999.0))
                                                    .bg(t.card_bg)
                                                    .border_1()
                                                    .border_color(t.border)
                                                    .text_color(t.text_secondary)
                                                    .hover(|s| {
                                                        s.bg(t.card_hover).text_color(t.text_primary)
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.next_track(cx);
                                                        }),
                                                    )
                                                    .child(
                                                        svg()
                                                            .path("icons/skip-forward.svg")
                                                            .size(px(16.0))
                                                            .text_color(t.text_secondary),
                                                    ),
                                            ),
                                    ),
                            ),
                    )
                    // Right Column: Tab Switcher + Lyrics / Comments
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .max_h(px(480.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            // Tab Switcher
                            .child(
                                div()
                                    .flex()
                                    .items_center()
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
                                            .child(
                                                div()
                                                    .id("vinyl-tab-lyrics")
                                                    .px(px(14.0))
                                                    .py(px(6.0))
                                                    .rounded(px(6.0))
                                                    .bg(if active_tab == VinylTab::Lyrics {
                                                        t.card_active
                                                    } else {
                                                        rgba(0x00000000).into()
                                                    })
                                                    .text_size(px(12.0))
                                                    .font_weight(if active_tab == VinylTab::Lyrics {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .text_color(if active_tab == VinylTab::Lyrics {
                                                        t.text_primary
                                                    } else {
                                                        t.text_muted
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(6.0))
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.vinyl_tab = VinylTab::Lyrics;
                                                            this.lyrics_manual_scroll_until = None;
                                                            this.lyric_focus_progress = 0.0;
                                                            cx.notify();
                                                        }),
                                                    )
                                                    .child(
                                                        svg()
                                                            .path("icons/music.svg")
                                                            .size(px(13.0))
                                                            .text_color(if active_tab == VinylTab::Lyrics {
                                                                t.text_primary
                                                            } else {
                                                                t.text_muted
                                                            }),
                                                    )
                                                    .child("歌词"),
                                            )
                                            .child(
                                                div()
                                                    .id("vinyl-tab-comments")
                                                    .px(px(14.0))
                                                    .py(px(6.0))
                                                    .rounded(px(6.0))
                                                    .bg(if active_tab == VinylTab::Comments {
                                                        t.card_active
                                                    } else {
                                                        rgba(0x00000000).into()
                                                    })
                                                    .text_size(px(12.0))
                                                    .font_weight(if active_tab == VinylTab::Comments {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::MEDIUM
                                                    })
                                                    .text_color(if active_tab == VinylTab::Comments {
                                                        t.text_primary
                                                    } else {
                                                        t.text_muted
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(6.0))
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                            this.open_vinyl_with_tab(
                                                                VinylTab::Comments,
                                                                cx,
                                                            );
                                                        }),
                                                    )
                                                    .child(
                                                        svg()
                                                            .path("icons/comment.svg")
                                                            .size(px(13.0))
                                                            .text_color(if active_tab == VinylTab::Comments {
                                                                t.text_primary
                                                            } else {
                                                                t.text_muted
                                                            }),
                                                    )
                                                    .child("评论")
                                                    .when(!comment_badge.is_empty(), |d| {
                                                        d.child(
                                                            div()
                                                                .text_size(px(10.0))
                                                                .text_color(t.text_muted)
                                                                .child(comment_badge),
                                                        )
                                                    }),
                                            ),
                                    ),
                            )
                            .child(right_content),
                    ),
            )
            // Bottom Studio Audio Spectrum Visualizer (Layered Dynamic Canvas)
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(96.0))
                    .px(px(28.0))
                    .pb(px(10.0))
                    .flex_shrink_0()
                    .child(
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _cx| {
                                let w = f32::from(bounds.size.width);
                                let h = f32::from(bounds.size.height);
                                if w <= 24.0 || h <= 16.0 {
                                    return;
                                }
                                let ox = f32::from(bounds.origin.x);
                                let oy = f32::from(bounds.origin.y);

                                let accent = t.accent;
                                let step = w / (SPECTRUM_BARS as f32);
                                let bar_w = (step * 0.56).max(2.5);
                                let line_color: Hsla = if is_dark {
                                    rgba(0xffffff16).into()
                                } else {
                                    rgba(0x00000014).into()
                                };

                                match spec_mode {
                                    SpectrumMode::Bars => {
                                        let base_y = oy + h * 0.78;
                                        let max_up = h * 0.72;
                                        let max_refl = h * 0.20;

                                        // Subtle horizon baseline
                                        window.paint_quad(fill(
                                            Bounds::new(point(px(ox), px(base_y)), size(px(w), px(1.0))),
                                            line_color,
                                        ));

                                        for i in 0..SPECTRUM_BARS {
                                            let energy = bars[i].clamp(0.0, 1.0);
                                            let peak = peaks[i].clamp(0.0, 1.0);
                                            let bh = (energy * max_up).max(2.5);
                                            let bx = ox + (i as f32) * step + (step - bar_w) * 0.5;
                                            let by = base_y - bh;

                                            // Clean 2-strata studio bar (body + crimson peak tip) for half the draw quads
                                            let body_col: Hsla = if is_dark {
                                                Hsla {
                                                    h: accent.h,
                                                    s: (energy * 0.42).min(0.42),
                                                    l: 0.78,
                                                    a: (0.24 + energy * 0.56).min(0.84),
                                                }
                                            } else {
                                                Hsla {
                                                    h: accent.h,
                                                    s: (energy * 0.48).min(0.48),
                                                    l: 0.34,
                                                    a: (0.20 + energy * 0.54).min(0.78),
                                                }
                                            };
                                            let mut bq = fill(
                                                Bounds::new(point(px(bx), px(by)), size(px(bar_w), px(bh))),
                                                body_col,
                                            );
                                            bq.corner_radii = Corners {
                                                top_left: px(2.5),
                                                top_right: px(2.5),
                                                bottom_left: px(0.0),
                                                bottom_right: px(0.0),
                                            };
                                            window.paint_quad(bq);

                                            // Hot crimson tip on active energetic bars
                                            if energy > 0.36 && bh > 8.0 {
                                                let tip_h = (bh * 0.28).clamp(3.0, 14.0);
                                                let tip_col = Hsla {
                                                    a: (0.58 + energy * 0.38).min(0.96),
                                                    ..accent
                                                };
                                                let mut tq = fill(
                                                    Bounds::new(
                                                        point(px(bx), px(by)),
                                                        size(px(bar_w), px(tip_h)),
                                                    ),
                                                    tip_col,
                                                );
                                                tq.corner_radii = Corners {
                                                    top_left: px(2.5),
                                                    top_right: px(2.5),
                                                    bottom_left: px(0.0),
                                                    bottom_right: px(0.0),
                                                };
                                                window.paint_quad(tq);
                                            }

                                            // Glass-desk mirrored reflection below baseline
                                            let refl_h = (energy * max_refl).max(1.0);
                                            let refl_col = if energy > 0.45 {
                                                Hsla { a: 0.16, ..accent }
                                            } else if is_dark {
                                                rgba(0xf4f4f61a).into()
                                            } else {
                                                rgba(0x18181b16).into()
                                            };
                                            let mut rq = fill(
                                                Bounds::new(
                                                    point(px(bx), px(base_y + 1.5)),
                                                    size(px(bar_w), px(refl_h)),
                                                ),
                                                refl_col,
                                            );
                                            rq.corner_radii = Corners {
                                                top_left: px(0.0),
                                                top_right: px(0.0),
                                                bottom_left: px(2.0),
                                                bottom_right: px(2.0),
                                            };
                                            window.paint_quad(rq);

                                            // Floating crimson peak-hold cap
                                            if peak > 0.04 {
                                                let py = base_y - (peak * max_up).max(4.0) - 4.0;
                                                let mut pq = fill(
                                                    Bounds::new(
                                                        point(px(bx), px(py)),
                                                        size(px(bar_w), px(2.5)),
                                                    ),
                                                    Hsla { a: 0.95, ..accent },
                                                );
                                                pq.corner_radii = Corners::all(px(1.5));
                                                window.paint_quad(pq);
                                            }
                                        }
                                    }
                                    SpectrumMode::Mirror => {
                                        let mid_y = oy + h * 0.52;
                                        let max_half = h * 0.44;

                                        // Center horizon axis
                                        window.paint_quad(fill(
                                            Bounds::new(point(px(ox), px(mid_y)), size(px(w), px(1.0))),
                                            line_color,
                                        ));

                                        for i in 0..SPECTRUM_BARS {
                                            let energy = bars[i].clamp(0.0, 1.0);
                                            let peak = peaks[i].clamp(0.0, 1.0);
                                            let half_h = (energy * max_half).max(2.0);
                                            let bx = ox + (i as f32) * step + (step - bar_w) * 0.5;

                                            // Soft glow on energetic pulses
                                            if energy > 0.35 {
                                                let mut gq = fill(
                                                    Bounds::new(
                                                        point(px(bx - 2.0), px(mid_y - half_h - 2.0)),
                                                        size(px(bar_w + 4.0), px(half_h * 2.0 + 4.0)),
                                                    ),
                                                    Hsla {
                                                        a: ((energy - 0.35) * 0.24).min(0.18),
                                                        ..accent
                                                    },
                                                );
                                                gq.corner_radii = Corners::all(px(4.0));
                                                window.paint_quad(gq);
                                            }

                                            // Main mirrored bar
                                            let main_col: Hsla = if is_dark {
                                                Hsla {
                                                    h: accent.h,
                                                    s: (energy * 0.65).min(0.68),
                                                    l: 0.68 + energy * 0.14,
                                                    a: 0.35 + energy * 0.55,
                                                }
                                            } else {
                                                Hsla {
                                                    h: accent.h,
                                                    s: (energy * 0.72).min(0.75),
                                                    l: 0.36 + (1.0 - energy) * 0.16,
                                                    a: 0.30 + energy * 0.58,
                                                }
                                            };
                                            let mut q = fill(
                                                Bounds::new(
                                                    point(px(bx), px(mid_y - half_h)),
                                                    size(px(bar_w), px(half_h * 2.0)),
                                                ),
                                                main_col,
                                            );
                                            q.corner_radii = Corners::all(px(2.5));
                                            window.paint_quad(q);

                                            // Dual floating crimson peak dots
                                            if peak > 0.06 {
                                                let ph = (peak * max_half).max(4.0) + 3.0;
                                                let dot_col = Hsla { a: 0.92, ..accent };
                                                for sign in [-1.0_f32, 1.0_f32] {
                                                    let dy = mid_y + sign * ph - 1.25;
                                                    let mut dq = fill(
                                                        Bounds::new(
                                                            point(px(bx), px(dy)),
                                                            size(px(bar_w), px(2.5)),
                                                        ),
                                                        dot_col,
                                                    );
                                                    dq.corner_radii = Corners::all(px(99.0));
                                                    window.paint_quad(dq);
                                                }
                                            }
                                        }
                                    }
                                    SpectrumMode::Wave => {
                                        let base_y = oy + h * 0.82;
                                        let max_amp = h * 0.68;

                                        window.paint_quad(fill(
                                            Bounds::new(point(px(ox), px(base_y)), size(px(w), px(1.0))),
                                            line_color,
                                        ));

                                        // Subdivided smooth flowing multi-ribbon wave (3x denser points)
                                        let sub_steps = SPECTRUM_BARS * 3;
                                        let sub_w = w / (sub_steps as f32);
                                        for s in 0..sub_steps {
                                            let pos = (s as f32) / 3.0;
                                            let i0 = (pos.floor() as usize).min(SPECTRUM_BARS - 1);
                                            let i1 = (i0 + 1).min(SPECTRUM_BARS - 1);
                                            let frac = pos - pos.floor();
                                            // Cosine interpolation for silky wave curve
                                            let mu = (1.0 - (frac * std::f32::consts::PI).cos()) * 0.5;
                                            let val = bars[i0] * (1.0 - mu) + bars[i1] * mu;
                                            let val2 = peaks[i0] * (1.0 - mu) + peaks[i1] * mu;

                                            let sx = ox + (s as f32) * sub_w;
                                            let amp = (val * max_amp).max(2.0);
                                            let wy = base_y - amp;

                                            // Translucent energy curtain under primary wave
                                            window.paint_quad(fill(
                                                Bounds::new(
                                                    point(px(sx), px(wy)),
                                                    size(px(sub_w + 0.6), px(amp)),
                                                ),
                                                Hsla {
                                                    a: (0.06 + val * 0.16).min(0.24),
                                                    ..accent
                                                },
                                            ));

                                            // Secondary harmonic echo ribbon (peak envelope)
                                            let wy2 = base_y - (val2 * max_amp).max(2.5) - 3.0;
                                            let echo_col: Hsla = if is_dark {
                                                rgba(0xf4f4f644).into()
                                            } else {
                                                rgba(0x18181b35).into()
                                            };
                                            let mut eq = fill(
                                                Bounds::new(
                                                    point(px(sx), px(wy2)),
                                                    size(px(sub_w + 0.8), px(2.0)),
                                                ),
                                                echo_col,
                                            );
                                            eq.corner_radii = Corners::all(px(1.0));
                                            window.paint_quad(eq);

                                            // Primary luminous crimson wave crest
                                            let mut wq = fill(
                                                Bounds::new(
                                                    point(px(sx), px(wy - 1.5)),
                                                    size(px(sub_w + 0.8), px(3.2)),
                                                ),
                                                Hsla {
                                                    a: (0.60 + val * 0.40).min(1.0),
                                                    ..accent
                                                },
                                            );
                                            wq.corner_radii = Corners::all(px(2.0));
                                            window.paint_quad(wq);
                                        }
                                    }
                                }
                            },
                        )
                        .size_full(),
                    )
                    // Spectrum Mode Switcher Pill (bottom-right)
                    .child(
                        div()
                            .id("spectrum-mode-btn")
                            .absolute()
                            .right(px(28.0))
                            .top(px(0.0))
                            .px(px(8.0))
                            .py(px(3.0))
                            .rounded(px(6.0))
                            .bg(t.card_bg)
                            .border_1()
                            .border_color(t.border)
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .text_size(px(10.0))
                            .text_color(t.text_muted)
                            .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    this.spectrum_mode = this.spectrum_mode.next();
                                    this.persist();
                                    cx.notify();
                                }),
                            )
                            .child(
                                svg()
                                    .path(match spec_mode {
                                        SpectrumMode::Wave => "icons/wave.svg",
                                        _ => "icons/bars.svg",
                                    })
                                    .size(px(11.0))
                                    .text_color(t.text_muted),
                            )
                            .child(spec_mode.label()),
                    ),
            )
    }
}
