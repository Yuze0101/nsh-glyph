//! A field with inline or block addons.

use nsh_core::prelude::*;

use super::super::button::{ButtonSize, ButtonVariant, button};
use super::super::input::{InputEvent, InputProps, input};
use crate::cn::cn;
use crate::ui::foundation::motion::Refusal;
use crate::ui::foundation::style::sx;

const GROUP: &str = sx![
    "flex w-full min-w-0 items-center border",
    input_line,
    card_bg,
    focus_within_ring_accent
];
const GROUP_INVALID: &str = sx![
    danger_line,
    focus_within_border_danger,
    focus_within_ring_danger_ink
];
const GROUP_INVALID_INK: &str = sx![
    danger_line,
    focus_within_border_danger,
    focus_within_ring_danger_ink
];
const CONTROL: &str = sx![
    "h-full flex-1 border-0",
    clear_bg,
    "px-2 shadow-none outline-none",
    focus_ring_none
];
const CONTROL_TEXTAREA: &str = sx![
    "flex-1 border-0",
    clear_bg,
    "px-2 shadow-none outline-none",
    focus_ring_none
];
const ADDON: &str = sx![
    "flex shrink-0 items-center gap-2",
    mono,
    meta,
    "font-bold",
    muted_ink
];
const TEXT: &str = sx!["flex items-center gap-2", mono, body, muted_ink];
const BUTTON: &str = sx!["px-2", meta];

/// Where an addon sits in a [`InputGroup`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum InputGroupAddonAlign {
    /// Before the control.
    #[default]
    InlineStart,
    /// After the control.
    InlineEnd,
    /// Above the control.
    BlockStart,
    /// Below the control.
    BlockEnd,
}

impl InputGroupAddonAlign {
    fn classes(self) -> &'static str {
        match self {
            InputGroupAddonAlign::InlineStart => "h-full pl-3",
            InputGroupAddonAlign::InlineEnd => "h-full pr-3",
            InputGroupAddonAlign::BlockStart => "w-full justify-start px-3 pt-2",
            InputGroupAddonAlign::BlockEnd => "w-full justify-start px-3 pb-2",
        }
    }
}

#[derive(Clone, Copy)]
struct InputGroupContext {
    block: Signal<bool>,
}

/// Props for [`InputGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupProps {
    /// The field fails the app's checks.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Addons and the control.
    pub children: Prop<Children>,
}

/// A native field with addons inside its border.
#[component]
pub fn InputGroup(props: InputGroupProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let block = signal(false);
    let refusal = Refusal::new();
    refusal.watch(move || props.invalid.get());
    provide_context(InputGroupContext { block });
    view()
        .role(AccessibilityRole::Group)
        .app_class(move || {
            let layout = if block.get() {
                "h-auto flex-col"
            } else {
                "h-9 flex-row"
            };
            let invalid = props.invalid.get();
            let state = if invalid {
                if refusal.heating() {
                    GROUP_INVALID_INK
                } else {
                    GROUP_INVALID
                }
            } else {
                ""
            };
            let nudge = if invalid { refusal.nudge() } else { "" };
            Some(cn([GROUP, layout, state, nudge]))
        })
        .child(props.children)
}

/// Props for [`InputGroupAddon`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupAddonProps {
    /// Where the addon sits.
    #[prop(default)]
    pub align: Prop<InputGroupAddonAlign>,
    /// Content inside the addon.
    pub children: Prop<Children>,
}

/// An icon or text addon inside a [`InputGroup`].
#[component]
pub fn InputGroupAddon(props: InputGroupAddonProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let align = props.align;
    if let Some(group) = use_context::<InputGroupContext>() {
        effect(move || {
            let block = matches!(
                align.get(),
                InputGroupAddonAlign::BlockStart | InputGroupAddonAlign::BlockEnd
            );
            untracked(|| group.block.set(block));
        });
    }
    view()
        .app_class(move || {
            Some(SharedString::from(format!(
                "{ADDON} {}",
                align.get().classes()
            )))
        })
        .child(props.children)
}

impl InputGroupAddonElement {
    /// `.align(InputGroupAddonAlign::InlineEnd)`.
    pub fn inline_end(self) -> Self {
        self.align(InputGroupAddonAlign::InlineEnd)
    }

    /// `.align(InputGroupAddonAlign::BlockStart)`.
    pub fn block_start(self) -> Self {
        self.align(InputGroupAddonAlign::BlockStart)
    }

    /// `.align(InputGroupAddonAlign::BlockEnd)`.
    pub fn block_end(self) -> Self {
        self.align(InputGroupAddonAlign::BlockEnd)
    }
}

/// Props for [`InputGroupText`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupTextProps {
    /// The visible text.
    pub label: Prop<Option<SharedString>>,
}

/// Muted text inside an input-group addon.
#[component]
pub fn InputGroupText(props: InputGroupTextProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    view()
        .app_class(Some(SharedString::from(TEXT)))
        .child(dynamic(move || {
            label.get().map(|label| text(label).into_element())
        }))
}

/// Props for [`InputGroupButton`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct InputGroupButtonProps {
    /// The visible label.
    pub label: Prop<Option<SharedString>>,
    /// The button variant.
    #[prop(default = ButtonVariant::Ghost)]
    pub variant: Prop<ButtonVariant>,
    /// The button size.
    #[prop(default)]
    pub size: Prop<InputGroupButtonSize>,
    /// Blocks presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken label when the visible label is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The size of an [`InputGroupButton`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum InputGroupButtonSize {
    /// 24 points high.
    #[default]
    Xs,
    /// 32 points high.
    Sm,
}

impl InputGroupButtonSize {
    fn button_size(self) -> ButtonSize {
        match self {
            InputGroupButtonSize::Xs => ButtonSize::Xs,
            InputGroupButtonSize::Sm => ButtonSize::Sm,
        }
    }
}

/// Events emitted by [`InputGroupButton`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum InputGroupButtonEvent {
    /// The button was pressed.
    Press,
}

/// A compact action inside an input-group addon.
#[component]
pub fn InputGroupButton(
    props: InputGroupButtonProps,
    cx: Scope<InputGroupButtonEvent>,
) -> impl IntoElement {
    button()
        .label(props.label)
        .variant(props.variant)
        .size(move || props.size.get().button_size())
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(BUTTON)))
        .on_press(move || cx.emit(InputGroupButtonEvent::Press))
}

/// The input control of a [`InputGroup`].
#[component]
pub fn InputGroupInput(props: InputProps, cx: Scope<InputEvent>) -> impl IntoElement {
    input()
        .value(props.value)
        .default_value(props.default_value)
        .placeholder(props.placeholder)
        .disabled(props.disabled)
        .readonly(props.readonly)
        .invalid(props.invalid)
        .max_length(props.max_length)
        .auto_fill(props.auto_fill)
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .submit_behavior(props.submit_behavior)
        .paste_behavior(props.paste_behavior)
        .auto_focus(props.auto_focus)
        .select_text_on_focus(props.select_text_on_focus)
        .caret(props.caret)
        .accessibility_label(props.accessibility_label)
        .accessibility_hint(props.accessibility_hint)
        .app_class(Some(SharedString::from(CONTROL)))
        .on_change(move |value: &SharedString| cx.emit(InputEvent::Change(value.clone())))
        .on_submit(move |value: &SharedString| cx.emit(InputEvent::Submit(value.clone())))
        .on_selection_change(move |event: &InputEvent| {
            if let InputEvent::SelectionChange(start, end) = event {
                cx.emit(InputEvent::SelectionChange(*start, *end));
            }
        })
        .on_paste(move |text: &SharedString| cx.emit(InputEvent::Paste(text.clone())))
        .on_key_press(move |key: &SharedString| cx.emit(InputEvent::KeyPress(key.clone())))
        .on_focus(move || cx.emit(InputEvent::Focus))
        .on_blur(move || cx.emit(InputEvent::Blur))
}

/// A multiline control inside the group's border.
#[component]
pub fn InputGroupTextarea(
    props: super::textarea::TextareaProps,
    cx: Scope<super::textarea::TextareaEvent>,
) -> impl IntoElement {
    super::textarea::textarea()
        .value(props.value)
        .default_value(props.default_value)
        .placeholder(props.placeholder)
        .disabled(props.disabled)
        .readonly(props.readonly)
        .invalid(props.invalid)
        .max_length(props.max_length)
        .auto_fill(props.auto_fill)
        .auto_capitalize(props.auto_capitalize)
        .auto_correct(props.auto_correct)
        .keyboard_type(props.keyboard_type)
        .return_key_type(props.return_key_type)
        .submit_behavior(props.submit_behavior)
        .paste_behavior(props.paste_behavior)
        .paste_max_size(props.paste_max_size)
        .auto_focus(props.auto_focus)
        .select_text_on_focus(props.select_text_on_focus)
        .caret(props.caret)
        .accessibility_label(props.accessibility_label)
        .accessibility_hint(props.accessibility_hint)
        .app_class(Some(SharedString::from(CONTROL_TEXTAREA)))
        .on_change(move |value: &SharedString| {
            cx.emit(super::textarea::TextareaEvent::Change(value.clone()))
        })
        .on_submit(move |value: &SharedString| {
            cx.emit(super::textarea::TextareaEvent::Submit(value.clone()))
        })
        .on_selection_change(move |event: &super::textarea::TextareaEvent| {
            if let super::textarea::TextareaEvent::SelectionChange(start, end) = event {
                cx.emit(super::textarea::TextareaEvent::SelectionChange(
                    *start, *end,
                ));
            }
        })
        .on_paste(move |event: &super::paste::PasteEventPayload| {
            cx.emit(super::textarea::TextareaEvent::Paste(event.clone()))
        })
        .on_key_press(move |key: &SharedString| {
            cx.emit(super::textarea::TextareaEvent::KeyPress(key.clone()))
        })
        .on_focus(move || cx.emit(super::textarea::TextareaEvent::Focus))
        .on_blur(move || cx.emit(super::textarea::TextareaEvent::Blur))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<InputGroup>();
    registry.register::<InputGroupAddon>();
    registry.register::<InputGroupText>();
    registry.register::<InputGroupButton>();
    registry.register::<InputGroupInput>();
    registry.register::<InputGroupTextarea>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let mut all = format!(
            "{GROUP} {GROUP_INVALID} {GROUP_INVALID_INK} {CONTROL} {CONTROL_TEXTAREA} \
             {ADDON} {TEXT} {BUTTON}"
        );
        for align in [
            InputGroupAddonAlign::InlineStart,
            InputGroupAddonAlign::InlineEnd,
            InputGroupAddonAlign::BlockStart,
            InputGroupAddonAlign::BlockEnd,
        ] {
            all.push(' ');
            all.push_str(align.classes());
        }
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
