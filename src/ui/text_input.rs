use crate::theme::Theme;
use gpui::{
    App, Bounds, ClipboardItem, Context, ElementInputHandler, EntityInputHandler, EventEmitter,
    FocusHandle, Focusable, KeyDownEvent, MouseButton, MouseDownEvent, Pixels, Point, Render,
    SharedString, UTF16Selection, Window, canvas, div, prelude::*, px, svg,
};
use std::ops::Range;

#[derive(Debug, Clone)]
pub enum TextInputEvent {
    Change(String),
    Submit(String),
    Focus,
}

pub struct TextInput {
    pub value: String,
    pub placeholder: SharedString,
    pub focus_handle: FocusHandle,
    cursor: usize, // byte offset in `value`
    marked_range: Option<Range<usize>>,
    select_all: bool,
    show_search_icon: bool,
    height: f32,
    theme: Theme,
}

impl EventEmitter<TextInputEvent> for TextInput {}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextInput {
    pub fn new(
        placeholder: impl Into<SharedString>,
        show_search_icon: bool,
        height: f32,
        theme: Theme,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            value: String::new(),
            placeholder: placeholder.into(),
            focus_handle: cx.focus_handle(),
            cursor: 0,
            marked_range: None,
            select_all: false,
            show_search_icon,
            height,
            theme,
        }
    }

    pub fn set_theme(&mut self, theme: Theme, cx: &mut Context<Self>) {
        self.theme = theme;
        cx.notify();
    }

    pub fn set_value(&mut self, text: String, cx: &mut Context<Self>) {
        self.value = text;
        self.cursor = self.value.len();
        self.marked_range = None;
        self.select_all = false;
        cx.notify();
    }

    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.value.clear();
        self.cursor = 0;
        self.marked_range = None;
        self.select_all = false;
        cx.emit(TextInputEvent::Change(String::new()));
        cx.notify();
    }

    fn utf16_to_utf8_offset(&self, utf16_offset: usize) -> usize {
        let mut u16_count = 0;
        for (byte_idx, ch) in self.value.char_indices() {
            if u16_count >= utf16_offset {
                return byte_idx;
            }
            u16_count += ch.len_utf16();
        }
        self.value.len()
    }

    fn utf8_to_utf16_offset(&self, byte_offset: usize) -> usize {
        let clamped = byte_offset.min(self.value.len());
        self.value[..clamped].encode_utf16().count()
    }

    fn utf16_range_to_utf8(&self, range: Range<usize>) -> Range<usize> {
        self.utf16_to_utf8_offset(range.start)..self.utf16_to_utf8_offset(range.end)
    }

    fn utf8_range_to_utf16(&self, range: Range<usize>) -> Range<usize> {
        self.utf8_to_utf16_offset(range.start)..self.utf8_to_utf16_offset(range.end)
    }

    fn prev_char_boundary(&self, idx: usize) -> usize {
        if idx == 0 {
            return 0;
        }
        self.value[..idx.min(self.value.len())]
            .char_indices()
            .next_back()
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    fn next_char_boundary(&self, idx: usize) -> usize {
        if idx >= self.value.len() {
            return self.value.len();
        }
        self.value[idx..]
            .chars()
            .next()
            .map(|c| idx + c.len_utf8())
            .unwrap_or(self.value.len())
    }

    fn insert_text(&mut self, text: &str, cx: &mut Context<Self>) {
        if self.select_all {
            self.value.clear();
            self.cursor = 0;
            self.select_all = false;
        }
        let pos = self.cursor.min(self.value.len());
        self.value.insert_str(pos, text);
        self.cursor = pos + text.len();
        cx.emit(TextInputEvent::Change(self.value.clone()));
        cx.notify();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, _window: &mut Window, cx: &mut Context<Self>) {
        // While IME composition is active, let Windows IME handle navigation/commit keys natively.
        if self.marked_range.is_some() {
            return;
        }

        let key = event.keystroke.key.as_str();
        let mods = event.keystroke.modifiers;

        if (mods.control || mods.platform) && !mods.alt {
            match key {
                "a" => {
                    self.select_all = !self.value.is_empty();
                    self.cursor = self.value.len();
                    cx.notify();
                    cx.stop_propagation();
                    return;
                }
                "c" => {
                    if !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                    }
                    cx.stop_propagation();
                    return;
                }
                "x" => {
                    if !self.value.is_empty() {
                        cx.write_to_clipboard(ClipboardItem::new_string(self.value.clone()));
                        self.clear(cx);
                    }
                    cx.stop_propagation();
                    return;
                }
                "v" => {
                    if let Some(item) = cx.read_from_clipboard() {
                        if let Some(text) = item.text() {
                            let cleaned = text.replace(['\r', '\n'], " ");
                            self.insert_text(&cleaned, cx);
                        }
                    }
                    cx.stop_propagation();
                    return;
                }
                _ => return,
            }
        }

        match key {
            "enter" => {
                cx.emit(TextInputEvent::Submit(self.value.clone()));
                cx.stop_propagation();
            }
            "backspace" => {
                if self.select_all {
                    self.clear(cx);
                } else if self.cursor > 0 {
                    let prev = self.prev_char_boundary(self.cursor);
                    self.value.replace_range(prev..self.cursor, "");
                    self.cursor = prev;
                    cx.emit(TextInputEvent::Change(self.value.clone()));
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "delete" => {
                if self.select_all {
                    self.clear(cx);
                } else if self.cursor < self.value.len() {
                    let next = self.next_char_boundary(self.cursor);
                    self.value.replace_range(self.cursor..next, "");
                    cx.emit(TextInputEvent::Change(self.value.clone()));
                    cx.notify();
                }
                cx.stop_propagation();
            }
            "left" => {
                self.select_all = false;
                self.cursor = self.prev_char_boundary(self.cursor);
                cx.notify();
                cx.stop_propagation();
            }
            "right" => {
                self.select_all = false;
                self.cursor = self.next_char_boundary(self.cursor);
                cx.notify();
                cx.stop_propagation();
            }
            "home" => {
                self.select_all = false;
                self.cursor = 0;
                cx.notify();
                cx.stop_propagation();
            }
            "end" => {
                self.select_all = false;
                self.cursor = self.value.len();
                cx.notify();
                cx.stop_propagation();
            }
            // IMPORTANT: Do NOT call `cx.stop_propagation()` on printable keys (including "space")
            // or initial IME keystrokes! In GPUI on Windows, `stop_propagation()` marks `WM_KEYDOWN`
            // as handled and skips `TranslateMessage`, which suppresses `WM_CHAR` and IME composition.
            // Global shortcuts in `CloudMusicApp::on_global_key_down` check input focus instead.
            _ => {}
        }
    }
}

impl EntityInputHandler for TextInput {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        adjusted_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.utf16_range_to_utf8(range_utf16);
        adjusted_range.replace(self.utf8_range_to_utf16(range.clone()));
        Some(self.value[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        let range = if self.select_all {
            0..self.utf8_to_utf16_offset(self.value.len())
        } else {
            let pos = self.utf8_to_utf16_offset(self.cursor);
            pos..pos
        };
        Some(UTF16Selection {
            range,
            reversed: false,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|r| self.utf8_range_to_utf16(r.clone()))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.marked_range = None;
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .map(|r| self.utf16_range_to_utf8(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| {
                if self.select_all {
                    0..self.value.len()
                } else {
                    self.cursor..self.cursor
                }
            });

        let cleaned = new_text.replace(['\r', '\n'], " ");
        self.value.replace_range(range.clone(), &cleaned);
        self.cursor = range.start + cleaned.len();
        self.marked_range = None;
        self.select_all = false;
        cx.emit(TextInputEvent::Change(self.value.clone()));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .map(|r| self.utf16_range_to_utf8(r))
            .or_else(|| self.marked_range.clone())
            .unwrap_or_else(|| {
                if self.select_all {
                    0..self.value.len()
                } else {
                    self.cursor..self.cursor
                }
            });

        self.value.replace_range(range.clone(), new_text);
        self.select_all = false;
        if !new_text.is_empty() {
            self.marked_range = Some(range.start..range.start + new_text.len());
        } else {
            self.marked_range = None;
        }
        self.cursor = new_selected_range_utf16
            .map(|r| {
                let rel_end = new_text
                    .char_indices()
                    .scan(0usize, |acc, (i, ch)| {
                        let cur = *acc;
                        *acc += ch.len_utf16();
                        Some((cur, i + ch.len_utf8()))
                    })
                    .find(|(u16_pos, _)| *u16_pos >= r.end)
                    .map(|(_, byte_end)| byte_end)
                    .unwrap_or(new_text.len());
                range.start + rel_end
            })
            .unwrap_or(range.start + new_text.len());

        cx.emit(TextInputEvent::Change(self.value.clone()));
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        _range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        Some(element_bounds)
    }

    fn character_index_for_point(
        &mut self,
        _point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.utf8_to_utf16_offset(self.cursor))
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.theme;
        let is_focused = self.focus_handle.is_focused(window);
        let has_value = !self.value.is_empty();
        let focus_handle = self.focus_handle.clone();
        let entity = cx.entity().clone();

        let (before_cursor, after_cursor) = if is_focused {
            let split = self.cursor.min(self.value.len());
            (
                self.value[..split].to_string(),
                self.value[split..].to_string(),
            )
        } else {
            (self.value.clone(), String::new())
        };

        div()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::on_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    this.focus_handle.focus(window);
                    this.cursor = this.value.len();
                    this.select_all = false;
                    cx.emit(TextInputEvent::Focus);
                    cx.notify();
                    // Stop propagation so parent containers (e.g. main-scroll-area) don't steal focus back to root_focus!
                    cx.stop_propagation();
                }),
            )
            .relative()
            .w_full()
            .h(px(self.height))
            .px(px(11.0))
            .rounded(px(9.0))
            .bg(t.card_bg)
            .border_1()
            .border_color(if is_focused { t.accent_border } else { t.border })
            .when(!is_focused, |d| d.hover(|s| s.border_color(t.border_hover)))
            .flex()
            .items_center()
            .gap(px(8.0))
            .cursor_text()
            .child(
                // Hidden zero-layout canvas registers Windows IME InputHandler with accurate bounds
                canvas(
                    |_, _, _| {},
                    move |bounds, _, window, cx| {
                        window.handle_input(
                            &focus_handle,
                            ElementInputHandler::new(bounds, entity.clone()),
                            cx,
                        );
                    },
                )
                .absolute()
                .inset_0(),
            )
            .when(self.show_search_icon, |el| {
                el.child(
                    svg()
                        .path("icons/search.svg")
                        .size(px(14.0))
                        .text_color(if is_focused { t.accent } else { t.text_muted })
                        .flex_shrink_0(),
                )
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_size(px(12.5))
                    .flex()
                    .items_center()
                    .when(!has_value && !is_focused, |el| {
                        el.text_color(t.text_subtle)
                            .child(self.placeholder.clone())
                    })
                    .when(!has_value && is_focused, |el| {
                        el.child(
                            div()
                                .w(px(1.5))
                                .h(px(14.0))
                                .bg(t.accent)
                                .mr(px(2.0)),
                        )
                        .child(
                            div()
                                .text_color(t.text_subtle)
                                .child(self.placeholder.clone()),
                        )
                    })
                    .when(has_value, |el| {
                        el.text_color(t.text_primary)
                            .when(self.select_all, |d| d.bg(t.accent_soft).rounded(px(3.0)))
                            .child(before_cursor)
                            .when(is_focused && !self.select_all, |d| {
                                d.child(div().w(px(1.5)).h(px(14.0)).bg(t.accent))
                            })
                            .child(after_cursor)
                    }),
            )
            .when(has_value, |el| {
                el.child(
                    div()
                        .id("text-input-clear")
                        .size(px(18.0))
                        .rounded(px(4.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .text_color(t.text_muted)
                        .hover(|s| s.text_color(t.text_primary).bg(t.card_hover))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _: &MouseDownEvent, window, cx| {
                                this.focus_handle.focus(window);
                                this.clear(cx);
                                cx.stop_propagation();
                            }),
                        )
                        .child(svg().path("icons/x.svg").size(px(12.0)).text_color(t.text_muted)),
                )
            })
    }
}
