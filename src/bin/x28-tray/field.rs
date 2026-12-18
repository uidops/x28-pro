//! A one-line text field: a label, a character buffer with a cursor, and the
//! focus handle that routes keystrokes to it.
//!
//! gpui 0.2 has no text input element, so the app draws its own. The panel's
//! settings fields and the popover's cell-lock entries share this code; each
//! view keeps its own `Field` values and calls `handle_key` from its root
//! `on_key_down` handler.

use gpui::prelude::*;
use gpui::{
    div, px, Context, Div, ElementId, FocusHandle, KeyDownEvent, MouseButton, Window,
};

use crate::theme::Theme;

pub(crate) struct Field {
    pub(crate) label: &'static str,
    pub(crate) chars: Vec<char>,
    pub(crate) cursor: usize,
    pub(crate) focus: FocusHandle,
    masked: bool,
    /// Accepts digits only.
    numeric: bool,
}

impl Field {
    pub(crate) fn new<T: 'static>(label: &'static str, value: &str, masked: bool, cx: &mut Context<T>) -> Self {
        let chars: Vec<char> = value.chars().collect();
        Self {
            label,
            cursor: chars.len(),
            chars,
            focus: cx.focus_handle(),
            masked,
            numeric: false,
        }
    }

    pub(crate) fn numeric(mut self) -> Self {
        self.numeric = true;
        self
    }

    pub(crate) fn set(&mut self, value: &str) {
        self.chars = value.chars().collect();
        self.cursor = self.chars.len();
    }

    pub(crate) fn value(&self) -> String {
        self.chars.iter().collect()
    }

    pub(crate) fn display(&self) -> String {
        if self.masked && !self.chars.is_empty() {
            "•".repeat(self.chars.len())
        } else {
            self.value()
        }
    }

    pub(crate) fn is_focused(&self, window: &Window) -> bool {
        self.focus.is_focused(window)
    }

    /// Route one keystroke into the buffer. Callers only pass events while
    /// this field has focus.
    pub(crate) fn handle_key<T: 'static>(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<T>,
    ) {
        let stroke = &event.keystroke;
        let command = stroke.modifiers.platform || stroke.modifiers.control;

        match stroke.key.as_str() {
            "backspace" => {
                if command {
                    // cmd-backspace clears the field
                    self.chars.clear();
                    self.cursor = 0;
                } else if self.cursor > 0 {
                    self.cursor -= 1;
                    self.chars.remove(self.cursor);
                }
            }
            "delete" => {
                if self.cursor < self.chars.len() {
                    self.chars.remove(self.cursor);
                }
            }
            "left" => self.cursor = self.cursor.saturating_sub(1),
            "right" => self.cursor = (self.cursor + 1).min(self.chars.len()),
            "home" | "up" => self.cursor = 0,
            "end" | "down" => self.cursor = self.chars.len(),
            "escape" => window.blur(),
            "tab" | "enter" => {} // handled by the caller
            _ => {
                if !command {
                    if let Some(ch) = stroke.key_char.as_deref() {
                        let allowed = |c: char| !c.is_control() && (!self.numeric || c.is_ascii_digit());
                        if ch.chars().all(allowed) {
                            let insertion: Vec<char> = ch.chars().collect();
                            let added = insertion.len();
                            let at = self.cursor;
                            self.chars.splice(at..at, insertion);
                            self.cursor = at + added;
                        }
                    }
                }
            }
        }
        cx.notify();
    }
}

/// One Material outlined text field: overline label above the input box,
/// with a caret at the cursor while focused.
pub(crate) fn field_cell<T: 'static>(
    field: &Field,
    t: &Theme,
    id: impl Into<ElementId>,
    window: &Window,
    cx: &mut Context<T>,
) -> Div {
    let shown: Vec<char> = field.display().chars().collect();
    let focused = field.focus.is_focused(window);
    let focus_handle = field.focus.clone();
    let entity = cx.entity_id();

    let content = if shown.is_empty() && !focused {
        div()
            .text_sm()
            .text_color(t.outline)
            .child(if field.masked { "••••••" } else { "—" })
    } else if focused {
        // Masked text has one bullet per char, so the cursor index holds.
        let cursor = field.cursor.min(shown.len());
        let before: String = shown[..cursor].iter().collect();
        let after: String = shown[cursor..].iter().collect();
        div()
            .flex()
            .flex_row()
            .items_center()
            .text_sm()
            .text_color(t.on_surface)
            .child(before)
            .child(div().w(px(2.)).h(px(16.)).rounded_full().bg(t.primary))
            .child(after)
    } else {
        div()
            .text_sm()
            .text_color(t.on_surface)
            .truncate()
            .child(shown.into_iter().collect::<String>())
    };

    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(
            t.overline(&field.label.to_uppercase())
                .text_color(if focused { t.primary } else { t.on_surface_variant }),
        )
        .child(
            t.field_box(focused)
                .id(id)
                .track_focus(&focus_handle)
                .cursor_text()
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    window.focus(&focus_handle);
                    cx.notify(entity);
                })
                .child(content),
        )
}
