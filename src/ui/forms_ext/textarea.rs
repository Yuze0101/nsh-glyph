//! A hard-edged multiline text field.

use nsh_core::prelude::*;

use super::paste::PasteEventPayload;
use crate::cn::cn;
use crate::ui::foundation::motion::Refusal;
use crate::ui::input::InputAutoFill;

const TEXTAREA: &str = "flex min-h-16 w-full shrink rounded-none border border-input \
    bg-card p-3 font-mono text-[13px] leading-relaxed text-foreground outline-none \
    placeholder:text-muted-foreground focus-visible:border-primary focus-visible:ring-2 \
    focus-visible:ring-ring disabled:pointer-events-none";
const INVALID: &str = "border-destructive focus-visible:border-destructive \
    focus-visible:ring-destructive";
const INVALID_INK: &str = "border-destructive focus-visible:border-destructive \
    focus-visible:ring-destructive";
const DISABLED: &str = "border-border bg-muted text-muted-foreground";
const READONLY: &str = "border-border bg-muted text-foreground";

/// Props for [`Textarea`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TextareaProps {
    /// Controlled text.
    pub value: Prop<Option<SharedString>>,
    /// Initial text when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Shown while empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Whether editing is blocked.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Whether the text can be selected but not edited.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Whether the app's checks reject the value.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// The maximum number of characters.
    pub max_length: Prop<Option<u32>>,
    /// What the value is for autofill and system suggestions.
    #[prop(default)]
    pub auto_fill: Prop<InputAutoFill>,
    /// Automatic capitalization.
    #[prop(default)]
    pub auto_capitalize: Prop<AutoCapitalize>,
    /// Enables spelling and system text corrections.
    #[prop(default = true)]
    pub auto_correct: Prop<bool>,
    /// The software keyboard layout.
    #[prop(default)]
    pub keyboard_type: Prop<KeyboardType>,
    /// The return key's label.
    #[prop(default)]
    pub return_key_type: Prop<ReturnKeyType>,
    /// What Return does: adds a line by default, or submits.
    #[prop(default = SubmitBehavior::Newline)]
    pub submit_behavior: Prop<SubmitBehavior>,
    /// Whether a paste inserts its text or only reports it.
    #[prop(default)]
    pub paste_behavior: Prop<PasteBehavior>,
    /// The largest pasted file read, in bytes; larger files reach `onPaste`
    /// in `tooLarge` with only their name, MIME type and size. Default: every
    /// file is read.
    #[prop(default = u64::MAX)]
    pub paste_max_size: Prop<u64>,
    /// Focuses the field when it appears.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Selects all text when the field takes focus.
    #[prop(default)]
    pub select_text_on_focus: Prop<bool>,
    /// Draws the caret.
    #[prop(default = true)]
    pub caret: Prop<bool>,
    /// Spoken label when no visible label is associated.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// What editing the field does, for screen readers.
    pub accessibility_hint: Prop<Option<SharedString>>,
}

/// Events emitted by [`Textarea`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TextareaEvent {
    /// The text changed.
    #[args(value)]
    Change(SharedString),
    /// Return was pressed with `submitBehavior="submit"`.
    #[args(value)]
    Submit(SharedString),
    /// The selection or caret moved, in UTF-16 code units.
    #[args(start, end)]
    SelectionChange(u32, u32),
    /// Text, files and local `file:` URLs pasted into the field.
    #[args(event)]
    Paste(PasteEventPayload),
    /// A key was pressed.
    #[args(key)]
    KeyPress(SharedString),
    /// The field took keyboard focus.
    Focus,
    /// The field lost keyboard focus.
    Blur,
}

/// The methods of a [`Textarea`]'s ref.
pub struct TextareaApi {
    field: ElementRef,
    disabled: Prop<bool>,
}

#[methods]
impl TextareaApi {
    /// Takes the keyboard focus into the field. A disabled field stays
    /// unfocused.
    pub fn focus(&self) {
        if !self.disabled.get_untracked() {
            self.field.focus();
        }
    }

    /// Places the caret or selection (`start`, `end` in UTF-16 code units).
    pub fn set_selection(&self, start: u32, end: u32) {
        if !self.disabled.get_untracked() {
            self.field.set_selection(start, end);
        }
    }
}

/// A native multiline field with pixel edges.
#[component(methods = TextareaApi)]
pub fn Textarea(props: TextareaProps, cx: Scope<TextareaEvent>) -> impl IntoElement {
    let controlled = props.value;
    let invalid = props.invalid;
    let field_ref = element_ref();
    cx.methods(TextareaApi {
        field: field_ref,
        disabled: props.disabled,
    });
    let refusal = Refusal::new();
    refusal.watch(move || invalid.get());
    let field = nsh_core::element::input();
    let field = if props.max_length.get_untracked().is_some() {
        field.max_length(move || props.max_length.get().unwrap_or_default())
    } else {
        field
    };
    let field = field
        .multiline(true)
        .placeholder(move || {
            props
                .placeholder
                .get()
                .map(|value| value.to_string())
                .unwrap_or_default()
        })
        .disabled(props.disabled)
        .readonly(move || props.readonly.get() || props.disabled.get())
        .auto_fill(move || props.auto_fill.get().native())
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .submit_behavior(props.submit_behavior)
        .paste_behavior(props.paste_behavior)
        .paste_max_size(props.paste_max_size)
        .auto_focus(props.auto_focus)
        .select_text_on_focus(props.select_text_on_focus)
        .caret(move || props.caret.get() && !props.disabled.get())
        .optional_label(props.accessibility_label)
        .optional_hint(props.accessibility_hint)
        .accessibility_state(move || AccessibilityState {
            invalid: invalid.get(),
            ..AccessibilityState::default()
        })
        .app_class(move || {
            let state = if props.disabled.get() {
                DISABLED
            } else if invalid.get() {
                if refusal.heating() {
                    INVALID_INK
                } else {
                    INVALID
                }
            } else if props.readonly.get() {
                READONLY
            } else {
                ""
            };
            let nudge = if invalid.get() { refusal.nudge() } else { "" };
            Some(cn([TEXTAREA, state, nudge]))
        })
        .on_change(move |value: &str| {
            if !props.disabled.get_untracked() {
                cx.emit(TextareaEvent::Change(SharedString::from(value.to_owned())));
            }
        })
        .on_submit(move |value: &str| {
            if !props.disabled.get_untracked() {
                cx.emit(TextareaEvent::Submit(SharedString::from(value.to_owned())));
            }
        })
        .on_selection_change(move |selection: &Selection| {
            cx.emit(TextareaEvent::SelectionChange(
                selection.start,
                selection.end,
            ));
        })
        .__forward_paste(cx, move |event: &nsh_core::PasteEvent| {
            if props.disabled.get_untracked() {
                None
            } else {
                Some(TextareaEvent::Paste(PasteEventPayload::from_native(event)))
            }
        })
        .on_key_press(move |key: &str| {
            if !props.disabled.get_untracked() {
                cx.emit(TextareaEvent::KeyPress(SharedString::from(key.to_owned())));
            }
        })
        .on_focus(move || cx.emit(TextareaEvent::Focus))
        .on_blur(move || cx.emit(TextareaEvent::Blur))
        .element_ref(&field_ref);
    if controlled.get_untracked().is_some() {
        field.value(move || {
            controlled
                .get()
                .map(|value| value.to_string())
                .unwrap_or_default()
        })
    } else {
        field.default_value(
            props
                .default_value
                .get_untracked()
                .map(|value| value.to_string())
                .unwrap_or_default(),
        )
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Textarea>();
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!("{} {}", super::TEXTAREA, super::INVALID);
        let all = format!(
            "{all} {} {} {}",
            super::INVALID_INK,
            super::DISABLED,
            super::READONLY
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
