use crate::app::CloudMusicApp;
use crate::models::{PlayMode, VinylTab, format_count_short, format_time_secs};
use gpui::{
    Context, FontWeight, MouseButton, MouseDownEvent, ObjectFit, ScrollWheelEvent, canvas,
    deferred, div, img, prelude::*, px, relative, rgba, svg,
};

impl CloudMusicApp {
    pub fn render_player_bar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let current_song = self.current_song.clone();
        let cover_url = current_song
            .as_ref()
            .map(|s| s.al.pic_url.clone())
            .unwrap_or_default();
        let cover_img = self.image_for(&cover_url, cx);

        let song_name = current_song
            .as_ref()
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "云音乐".to_string());
        let song_artists = current_song
            .as_ref()
            .map(|s| s.artist_names())
            .unwrap_or_else(|| "让音乐陪你慢下来".to_string());
        let song_id = current_song.as_ref().map(|s| s.id);
        let is_liked = song_id.map(|id| self.is_liked(id)).unwrap_or(false);

        let progress_ratio = if self.is_dragging_progress {
            self.drag_progress_ratio.clamp(0.0, 1.0)
        } else if self.duration > 0.0 {
            (self.current_time / self.duration).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let displayed_time = if self.is_dragging_progress {
            self.drag_progress_ratio * self.duration
        } else {
            self.current_time
        };

        let effective_vol_pct = if self.is_muted {
            0.0
        } else {
            (self.volume * 100.0).clamp(0.0, 100.0)
        };

        let progress_bounds = self.progress_bounds.clone();
        let volume_bounds = self.volume_bounds.clone();
        let quality_btn_bounds = self.quality_btn_bounds.clone();
        let volume_btn_bounds = self.volume_btn_bounds.clone();
        let queue_btn_bounds = self.queue_btn_bounds.clone();

        let play_mode_icon = match self.play_mode {
            PlayMode::Sequence => "icons/repeat.svg",
            PlayMode::Loop => "icons/repeat-one.svg",
            PlayMode::Shuffle => "icons/shuffle.svg",
        };
        let play_mode_color = match self.play_mode {
            PlayMode::Sequence => t.text_secondary,
            PlayMode::Loop | PlayMode::Shuffle => t.accent,
        };

        let vol_icon = if self.is_muted || self.volume <= 0.0 {
            "icons/volume-mute.svg"
        } else {
            "icons/volume.svg"
        };

        let comment_badge = format_count_short(self.comment_count);
        let qualities = self.available_qualities.clone();

        div()
            .id("player-bar")
            .h(px(80.0))
            .w_full()
            .px(px(20.0))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .border_t_1()
            .border_color(t.player_border)
            .bg(t.player_bg)
            .relative()
            .flex_shrink_0()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, _cx| {
                    if !this.root_focus.is_focused(window) {
                        this.root_focus.focus(window);
                    }
                }),
            )
            // ==================== Left: Track Info ====================
            .child(
                div()
                    .w(px(230.0))
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .min_w_0()
                    .flex_shrink_0()
                    .child(
                        div()
                            .id("player-cover-btn")
                            .size(px(50.0))
                            .rounded(px(10.0))
                            .overflow_hidden()
                            .border_1()
                            .border_color(t.border)
                            .shadow_xs()
                            .flex_shrink_0()
                            .cursor_pointer()
                            .hover(|s| s.border_color(t.accent_border))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    this.open_vinyl_with_tab(VinylTab::Lyrics, cx);
                                }),
                            )
                            .child(img(cover_img).size_full().object_fit(ObjectFit::Cover)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(3.0))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .id("player-title-btn")
                                            .text_size(px(12.5))
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(t.text_primary)
                                            .hover(|s| s.text_color(t.accent))
                                            .cursor_pointer()
                                            .overflow_hidden()
                                            .whitespace_nowrap()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                    this.open_vinyl_with_tab(VinylTab::Lyrics, cx);
                                                }),
                                            )
                                            .child(song_name),
                                    )
                                    .when_some(song_id, |el, id| {
                                        el.child(
                                            div()
                                                .id("player-like-btn")
                                                .flex_shrink_0()
                                                .cursor_pointer()
                                                .text_color(if is_liked {
                                                    t.heart
                                                } else {
                                                    t.text_muted
                                                })
                                                .hover(|s| s.text_color(t.heart))
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                        this.toggle_like(id, None, cx);
                                                    }),
                                                )
                                                .child(
                                                    svg()
                                                        .path(if is_liked {
                                                            "icons/heart-filled.svg"
                                                        } else {
                                                            "icons/heart.svg"
                                                        })
                                                        .size(px(14.0))
                                                        .text_color(if is_liked {
                                                            t.heart
                                                        } else {
                                                            t.text_muted
                                                        }),
                                                ),
                                        )
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(t.text_muted)
                                    .overflow_hidden()
                                    .whitespace_nowrap()
                                    .child(song_artists),
                            ),
                    ),
            )
            // ==================== Center: Transport & Scrubber ====================
            .child(
                div()
                    .flex_1()
                    .max_w(px(520.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.0))
                    // Transport Buttons
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(18.0))
                            .child(
                                div()
                                    .id("player-mode-btn")
                                    .size(px(28.0))
                                    .rounded(px(999.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .text_color(play_mode_color)
                                    .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.toggle_play_mode(cx);
                                        }),
                                    )
                                    .child(svg().path(play_mode_icon).size(px(15.0)).text_color(play_mode_color)),
                            )
                            .child(
                                div()
                                    .id("player-prev-btn")
                                    .size(px(28.0))
                                    .rounded(px(999.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .text_color(t.text_secondary)
                                    .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.prev_track(cx);
                                        }),
                                    )
                                    .child(svg().path("icons/skip-back.svg").size(px(16.0)).text_color(t.text_secondary)),
                            )
                            .child(
                                div()
                                    .id("player-play-btn")
                                    .size(px(38.0))
                                    .rounded(px(999.0))
                                    .bg(t.accent)
                                    .text_color(t.accent_text)
                                    .shadow_sm()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .hover(|s| s.bg(t.accent_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.toggle_play(cx);
                                        }),
                                    )
                                    .child(
                                        svg()
                                            .path(if self.is_loading_audio {
                                                "icons/refresh.svg"
                                            } else if self.is_playing {
                                                "icons/pause.svg"
                                            } else {
                                                "icons/play.svg"
                                            })
                                            .size(px(16.5))
                                            .text_color(t.accent_text),
                                    ),
                            )
                            .child(
                                div()
                                    .id("player-next-btn")
                                    .size(px(28.0))
                                    .rounded(px(999.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .text_color(t.text_secondary)
                                    .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.next_track(cx);
                                        }),
                                    )
                                    .child(svg().path("icons/skip-forward.svg").size(px(16.0)).text_color(t.text_secondary)),
                            )
                            .child(
                                div()
                                    .id("player-vinyl-btn")
                                    .size(px(28.0))
                                    .rounded(px(999.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .bg(if self.is_vinyl_open {
                                        t.accent_soft
                                    } else {
                                        rgba(0x00000000).into()
                                    })
                                    .text_color(if self.is_vinyl_open {
                                        t.accent
                                    } else {
                                        t.text_secondary
                                    })
                                    .hover(|s| s.bg(t.card_hover).text_color(t.text_primary))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.open_vinyl_with_tab(VinylTab::Lyrics, cx);
                                        }),
                                    )
                                    .child(svg().path("icons/disc.svg").size(px(16.0)).text_color(
                                        if self.is_vinyl_open {
                                            t.accent
                                        } else {
                                            t.text_secondary
                                        },
                                    )),
                            ),
                    )
                    // Progress Bar Scrubber
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .items_center()
                            .gap(px(10.0))
                            .text_size(px(11.0))
                            .text_color(t.text_muted)
                            .child(
                                div()
                                    .w(px(36.0))
                                    .text_right()
                                    .flex_shrink_0()
                                    .child(format_time_secs(displayed_time)),
                            )
                            .child(
                                div()
                                    .id("player-progress-track")
                                    .relative()
                                    .flex_1()
                                    .h(px(16.0))
                                    .flex()
                                    .items_center()
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, event: &MouseDownEvent, _, cx| {
                                            if this.current_song.is_none() || this.duration <= 0.0 {
                                                return;
                                            }
                                            let b = this.progress_bounds.get();
                                            if f32::from(b.size.width) > 1.0 {
                                                let ratio = ((f32::from(event.position.x)
                                                    - f32::from(b.origin.x))
                                                    / f32::from(b.size.width))
                                                .clamp(0.0, 1.0)
                                                    as f64;
                                                this.is_dragging_progress = true;
                                                this.drag_progress_ratio = ratio;
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .child(
                                        canvas(
                                            move |bounds, _, _| {
                                                progress_bounds.set(bounds);
                                            },
                                            |_, _, _, _| {},
                                        )
                                        .absolute()
                                        .inset_0(),
                                    )
                                    .child(
                                        div()
                                            .relative()
                                            .w_full()
                                            .h(px(4.5))
                                            .rounded(px(99.0))
                                            .bg(t.card_hover)
                                            .child(
                                                div()
                                                    .h_full()
                                                    .w(relative(progress_ratio as f32))
                                                    .rounded(px(99.0))
                                                    .bg(t.accent),
                                            )
                                            .child(
                                                div()
                                                    .absolute()
                                                    .top(px(-3.0))
                                                    .left(relative(progress_ratio as f32))
                                                    .ml(px(-5.0))
                                                    .size(px(10.5))
                                                    .rounded(px(999.0))
                                                    .bg(t.accent)
                                                    .border_2()
                                                    .border_color(rgba(0xffffffff))
                                                    .shadow_xs(),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(36.0))
                                    .flex_shrink_0()
                                    .child(format_time_secs(self.duration)),
                            ),
                    ),
            )
            // ==================== Right: Quality, Volume, Desktop Lyrics, Comments, Queue ====================
            .child(
                div()
                    .min_w(px(286.0))
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap(px(8.0))
                    .flex_shrink_0()
                    // Quality Switcher
                    .child(
                        div()
                            .relative()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .id("player-quality-btn")
                                    .relative()
                                    .whitespace_nowrap()
                                    .h(px(28.0))
                                    .px(px(9.0))
                                    .rounded(px(7.0))
                                    .flex()
                                    .items_center()
                                    .bg(t.card_bg)
                                    .border_1()
                                    .border_color(t.border)
                                    .text_size(px(10.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.accent)
                                    .hover(|s| s.bg(t.card_hover).border_color(t.accent_border))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            let next = !this.is_quality_menu_open;
                                            this.close_popovers();
                                            this.is_quality_menu_open = next;
                                            cx.notify();
                                        }),
                                    )
                                    .child(
                                        canvas(
                                            move |bounds, _, _| {
                                                quality_btn_bounds.set(bounds);
                                            },
                                            |_, _, _, _| {},
                                        )
                                        .absolute()
                                        .inset_0(),
                                    )
                                    .child(format!("{} ▾", self.quality.badge())),
                            )
                            .when(self.is_quality_menu_open, |el| {
                                el.child(
                                    deferred(
                                        div()
                                            .id("quality-popover")
                                            .absolute()
                                            .bottom(px(32.0))
                                            .left(px(-48.0))
                                            .w(px(164.0))
                                            .p(px(6.0))
                                            .rounded(px(10.0))
                                            .bg(t.popover_bg)
                                            .border_1()
                                            .border_color(t.border)
                                            .shadow_lg()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .on_mouse_down_out(cx.listener(
                                                |this, ev: &MouseDownEvent, _, cx| {
                                                    if !this
                                                        .quality_btn_bounds
                                                        .get()
                                                        .contains(&ev.position)
                                                        && this.is_quality_menu_open
                                                    {
                                                        this.is_quality_menu_open = false;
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
                                                    .pb(px(5.0))
                                                    .mb(px(2.0))
                                                    .border_b_1()
                                                    .border_color(t.border_subtle)
                                                    .text_size(px(10.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(t.text_muted)
                                                    .child("切换音质"),
                                            )
                                            .children(qualities.into_iter().enumerate().map(|(idx, opt)| {
                                                let selected = self.quality == opt.level;
                                                let level = opt.level;
                                                let avail = opt.available;
                                                div()
                                                    .id(("qual-opt", idx))
                                                    .w_full()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .px(px(8.0))
                                                    .py(px(5.0))
                                                    .rounded(px(7.0))
                                                    .bg(if selected {
                                                        t.accent_soft
                                                    } else {
                                                        rgba(0x00000000).into()
                                                    })
                                                    .text_color(if selected {
                                                        t.accent
                                                    } else if !avail {
                                                        t.text_subtle
                                                    } else {
                                                        t.text_secondary
                                                    })
                                                    .when(avail, |d| {
                                                        d.cursor_pointer()
                                                            .hover(|s| {
                                                                s.bg(t.card_hover)
                                                                    .text_color(t.text_primary)
                                                            })
                                                            .on_mouse_down(
                                                                MouseButton::Left,
                                                                cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                                                                    this.set_quality(level, cx);
                                                                    cx.stop_propagation();
                                                                }),
                                                            )
                                                    })
                                                    .child(
                                                        div()
                                                            .flex()
                                                            .items_center()
                                                            .gap(px(5.0))
                                                            .child(
                                                                div()
                                                                    .text_size(px(11.5))
                                                                    .font_weight(if selected {
                                                                        FontWeight::SEMIBOLD
                                                                    } else {
                                                                        FontWeight::NORMAL
                                                                    })
                                                                    .child(opt.label),
                                                            )
                                                            .child(
                                                                div()
                                                                    .px(px(4.0))
                                                                    .py(px(0.5))
                                                                    .rounded(px(4.0))
                                                                    .bg(if selected {
                                                                        t.accent_soft
                                                                    } else {
                                                                        t.card_hover
                                                                    })
                                                                    .text_size(px(8.5))
                                                                    .text_color(if selected {
                                                                        t.accent
                                                                    } else {
                                                                        t.text_muted
                                                                    })
                                                                    .child(opt.badge),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(10.5))
                                                            .font_weight(FontWeight::BOLD)
                                                            .child(if selected {
                                                                "✓"
                                                            } else if !avail {
                                                                "—"
                                                            } else {
                                                                ""
                                                            }),
                                                    )
                                            })),
                                    )
                                    .with_priority(10),
                                )
                            }),
                    )
                    // Volume Control (Click to open/close slider, Right-click or button to mute, Wheel to adjust)
                    .child(
                        div()
                            .id("volume-wrap")
                            .relative()
                            .on_scroll_wheel(cx.listener(|this, ev: &ScrollWheelEvent, _, cx| {
                                let delta_y = match ev.delta {
                                    gpui::ScrollDelta::Lines(p) => p.y,
                                    gpui::ScrollDelta::Pixels(p) => f32::from(p.y) / 30.0,
                                };
                                let step = if delta_y > 0.0 { 0.05 } else { -0.05 };
                                this.set_volume(this.volume + step, cx);
                            }))
                            .child(
                                div()
                                    .id("player-volume-btn")
                                    .relative()
                                    .size(px(30.0))
                                    .rounded(px(7.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .text_color(if self.is_muted || self.volume <= 0.0 {
                                        t.accent
                                    } else {
                                        t.text_muted
                                    })
                                    .hover(|s| s.text_color(t.text_primary).bg(t.card_hover))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            let next = !this.is_volume_open;
                                            this.close_popovers();
                                            this.is_volume_open = next;
                                            cx.notify();
                                        }),
                                    )
                                    .on_mouse_down(
                                        MouseButton::Right,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.toggle_mute(cx);
                                        }),
                                    )
                                    .child(
                                        canvas(
                                            move |bounds, _, _| {
                                                volume_btn_bounds.set(bounds);
                                            },
                                            |_, _, _, _| {},
                                        )
                                        .absolute()
                                        .inset_0(),
                                    )
                                    .child(svg().path(vol_icon).size(px(16.0)).text_color(
                                        if self.is_muted || self.volume <= 0.0 {
                                            t.accent
                                        } else {
                                            t.text_secondary
                                        },
                                    )),
                            )
                            .when(self.is_volume_open, |el| {
                                let knob_bottom = (effective_vol_pct / 100.0 * 76.0 - 5.0).clamp(0.0, 66.0);
                                el.child(
                                    deferred(
                                        div()
                                            .id("volume-popover")
                                            .absolute()
                                            .bottom(px(38.0))
                                            .left(px(-6.0))
                                            .w(px(42.0))
                                            .py(px(10.0))
                                            .px(px(6.0))
                                            .rounded(px(11.0))
                                            .bg(t.popover_bg)
                                            .border_1()
                                            .border_color(t.border)
                                            .shadow_lg()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(8.0))
                                            .on_mouse_down_out(cx.listener(
                                                |this, ev: &MouseDownEvent, _, cx| {
                                                    if !this
                                                        .volume_btn_bounds
                                                        .get()
                                                        .contains(&ev.position)
                                                        && this.is_volume_open
                                                    {
                                                        this.is_volume_open = false;
                                                        cx.notify();
                                                    }
                                                },
                                            ))
                                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                                cx.stop_propagation();
                                            })
                                            .on_scroll_wheel(cx.listener(
                                                |this, ev: &ScrollWheelEvent, _, cx| {
                                                    let delta_y = match ev.delta {
                                                        gpui::ScrollDelta::Lines(p) => p.y,
                                                        gpui::ScrollDelta::Pixels(p) => {
                                                            f32::from(p.y) / 30.0
                                                        }
                                                    };
                                                    let step = if delta_y > 0.0 { 0.05 } else { -0.05 };
                                                    this.set_volume(this.volume + step, cx);
                                                },
                                            ))
                                            .child(
                                                div()
                                                    .text_size(px(10.0))
                                                    .font_weight(FontWeight::BOLD)
                                                    .text_color(t.accent)
                                                    .child(format!("{}%", effective_vol_pct.round() as u32)),
                                            )
                                            .child(
                                                div()
                                                    .id("volume-slider-track")
                                                    .relative()
                                                    .w(px(20.0))
                                                    .h(px(76.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                                                            let b = this.volume_bounds.get();
                                                            if f32::from(b.size.height) > 1.0 {
                                                                let ratio = (1.0
                                                                    - (f32::from(ev.position.y)
                                                                        - f32::from(b.origin.y))
                                                                        / f32::from(b.size.height))
                                                                .clamp(0.0, 1.0);
                                                                this.is_dragging_volume = true;
                                                                this.set_volume(ratio, cx);
                                                            }
                                                            cx.stop_propagation();
                                                        }),
                                                    )
                                                    .child(
                                                        canvas(
                                                            move |bounds, _, _| {
                                                                volume_bounds.set(bounds);
                                                            },
                                                            |_, _, _, _| {},
                                                        )
                                                        .absolute()
                                                        .inset_0(),
                                                    )
                                                    .child(
                                                        div()
                                                            .relative()
                                                            .w(px(4.0))
                                                            .h_full()
                                                            .rounded(px(99.0))
                                                            .bg(t.card_hover)
                                                            .overflow_hidden()
                                                            .child(
                                                                div()
                                                                    .absolute()
                                                                    .bottom_0()
                                                                    .left_0()
                                                                    .right_0()
                                                                    .h(relative(
                                                                        effective_vol_pct / 100.0,
                                                                    ))
                                                                    .bg(t.accent),
                                                            ),
                                                    )
                                                    .child(
                                                        div()
                                                            .absolute()
                                                            .left(px(5.0))
                                                            .bottom(px(knob_bottom))
                                                            .size(px(10.0))
                                                            .rounded(px(999.0))
                                                            .bg(t.accent)
                                                            .border_1()
                                                            .border_color(rgba(0xffffffff)),
                                                    ),
                                            ),
                                    )
                                    .with_priority(10),
                                )
                            }),
                    )
                    // Desktop Lyrics Toggle ("词" + clickable lock badge when locked)
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(4.0))
                            .flex_shrink_0()
                            .child(
                                div()
                                    .id("player-desktop-lyrics-btn")
                                    .h(px(28.0))
                                    .px(px(8.0))
                                    .rounded(px(7.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .border_1()
                                    .border_color(if self.is_desktop_lyrics_open {
                                        t.accent_border
                                    } else {
                                        t.border_subtle
                                    })
                                    .bg(if self.is_desktop_lyrics_open {
                                        t.accent_soft
                                    } else {
                                        t.card_bg
                                    })
                                    .text_size(px(11.5))
                                    .font_weight(if self.is_desktop_lyrics_open {
                                        FontWeight::BOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(if self.is_desktop_lyrics_open {
                                        t.accent
                                    } else {
                                        t.text_secondary
                                    })
                                    .hover(|s| s.bg(t.card_hover).border_color(t.border))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.toggle_desktop_lyrics(cx);
                                        }),
                                    )
                                    .on_mouse_down(
                                        MouseButton::Right,
                                        cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                            this.toggle_desktop_lyrics_lock(cx);
                                        }),
                                    )
                                    .child("词"),
                            )
                            .when(self.is_desktop_lyrics_open && self.desktop_lyrics_locked, |el| {
                                el.child(
                                    div()
                                        .id("player-desktop-lyrics-unlock")
                                        .size(px(26.0))
                                        .rounded(px(7.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .bg(t.accent_soft)
                                        .border_1()
                                        .border_color(t.accent_border)
                                        .hover(|s| s.bg(t.card_hover))
                                        .on_mouse_down(
                                            MouseButton::Left,
                                            cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                                this.toggle_desktop_lyrics_lock(cx);
                                            }),
                                        )
                                        .child(
                                            svg()
                                                .path("icons/lock.svg")
                                                .size(px(13.0))
                                                .text_color(t.accent),
                                        ),
                                )
                            }),
                    )
                    // Comments Button (Clean inline studio pill with non-wrapping count)
                    .child(
                        div()
                            .id("player-comments-btn")
                            .h(px(28.0))
                            .px(px(if comment_badge.is_empty() { 7.0 } else { 8.0 }))
                            .rounded(px(7.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .gap(px(5.0))
                            .flex_shrink_0()
                            .cursor_pointer()
                            .border_1()
                            .border_color(
                                if self.is_vinyl_open && self.vinyl_tab == VinylTab::Comments {
                                    t.accent_border
                                } else if !comment_badge.is_empty() {
                                    t.border_subtle
                                } else {
                                    rgba(0x00000000).into()
                                },
                            )
                            .bg(if self.is_vinyl_open && self.vinyl_tab == VinylTab::Comments {
                                t.accent_soft
                            } else if !comment_badge.is_empty() {
                                t.card_bg
                            } else {
                                rgba(0x00000000).into()
                            })
                            .hover(|s| s.bg(t.card_hover).border_color(t.border))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    if this.is_vinyl_open && this.vinyl_tab == VinylTab::Comments {
                                        this.is_vinyl_open = false;
                                        cx.notify();
                                    } else {
                                        this.open_vinyl_with_tab(VinylTab::Comments, cx);
                                    }
                                }),
                            )
                            .child(
                                svg()
                                    .path("icons/comment.svg")
                                    .size(px(14.5))
                                    .flex_shrink_0()
                                    .text_color(
                                        if self.is_vinyl_open
                                            && self.vinyl_tab == VinylTab::Comments
                                        {
                                            t.accent
                                        } else {
                                            t.text_secondary
                                        },
                                    ),
                            )
                            .when(!comment_badge.is_empty(), |el| {
                                el.child(
                                    div()
                                        .whitespace_nowrap()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(
                                            if self.is_vinyl_open
                                                && self.vinyl_tab == VinylTab::Comments
                                            {
                                                t.accent
                                            } else {
                                                t.text_secondary
                                            },
                                        )
                                        .child(comment_badge),
                                )
                            }),
                    )
                    // Queue Button
                    .child(
                        div()
                            .id("player-queue-btn")
                            .relative()
                            .size(px(30.0))
                            .rounded(px(7.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .bg(if self.is_queue_open {
                                t.accent_soft
                            } else {
                                rgba(0x00000000).into()
                            })
                            .text_color(if self.is_queue_open {
                                t.accent
                            } else {
                                t.text_muted
                            })
                            .hover(|s| s.text_color(t.text_primary).bg(t.card_hover))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _: &MouseDownEvent, _, cx| {
                                    this.is_queue_open = !this.is_queue_open;
                                    cx.notify();
                                }),
                            )
                            .child(
                                canvas(
                                    move |bounds, _, _| {
                                        queue_btn_bounds.set(bounds);
                                    },
                                    |_, _, _, _| {},
                                )
                                .absolute()
                                .inset_0(),
                            )
                            .child(svg().path("icons/queue.svg").size(px(16.0)).text_color(
                                if self.is_queue_open {
                                    t.accent
                                } else {
                                    t.text_secondary
                                },
                            )),
                    ),
            )
    }
}
