//! A prompt composer composed from the native multiline field.

use std::time::Duration;

use nsh_core::LiveRegion;
use nsh_core::keymap::When;
use nsh_core::prelude::*;

use super::super::button::{ButtonSize, ButtonVariant, button};
use super::paste::PasteEventPayload;
use super::textarea::{Textarea, TextareaApi, textarea};
use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::Refusal;
use crate::ui::foundation::style::sx;
use crate::ui::kbd::kbd;

const ROOT: &str = sx![
    "flex w-full min-w-0 flex-col",
    square,
    "border",
    input_line,
    card_bg,
    mono,
    focus_within_ring
];
const INVALID: &str = sx![
    danger_line,
    focus_within_border_danger,
    focus_within_ring_danger_ink
];
const INVALID_INK: &str = sx![
    danger_line,
    focus_within_border_danger,
    focus_within_ring_danger_ink
];
const DISABLED: &str = sx![line, muted_bg, muted_ink];
const WAITING_EDGE: &str = sx![signal_rule];
const ROW: &str = "flex min-w-0 flex-row items-start gap-2 px-3 pt-3";
const PROMPT: &str = sx![
    "shrink-0 pt-1",
    mono,
    body,
    "font-bold",
    muted_ink,
    "select-none"
];
const FIELD: &str = sx![
    "min-h-16 flex-1 border-0",
    clear_bg,
    "p-0",
    body,
    "shadow-none outline-none",
    focus_ring_none
];
const FIELD_WRAP: &str = "relative min-h-16 min-w-0 flex-1";
const TOOLBAR: &str = "flex flex-row flex-wrap items-center justify-between gap-2 px-3 py-2";
const HINT: &str = sx!["min-w-0 flex-1", mono, meta, muted_ink];
const ERROR: &str = sx!["min-w-0 flex-1", mono, meta, "font-bold", danger_ink];
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-2";
const TRAILING: &str = "flex shrink-0 flex-row items-center gap-2";
const FOOTER: &str = sx![
    "flex w-full min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-2",
    mono,
    meta,
    muted_ink
];
const HEADER_ROW: &str = sx![
    "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-1.5",
    mono,
    meta
];
const HEADER_SLOT: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const QUEUE_ROW: &str = "min-w-0 px-3 py-2";
const CHIPS_ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-2";
const MODE_BADGE: &str = sx![
    "shrink-0 border",
    ink_line,
    ink_bg,
    "px-1.5 py-0.5",
    mono,
    meta,
    "font-bold",
    on_ink
];
const MODE_WAIT: &str = sx![
    "shrink-0 border",
    signal_line,
    "px-1.5 py-0.5",
    mono,
    meta,
    "font-bold",
    signal_ink
];
const MODE_INVALID: &str = sx![
    "shrink-0 border",
    danger_line,
    "px-1.5 py-0.5",
    mono,
    meta,
    "font-bold",
    danger_ink
];
const GHOST: &str = sx![
    "pointer-events-none absolute left-0 right-0 top-0 truncate border-b border-dashed",
    line,
    "pb-px",
    mono,
    body,
    muted_ink,
];
const GHOST_ROW: &str = sx![
    "flex min-w-0 flex-row items-center gap-1 px-3 py-1",
    mono,
    meta,
    muted_ink
];
const MODE_HINT_ROW: &str = sx![
    "flex w-full min-w-0 flex-row flex-wrap items-center gap-1.5 border-t",
    line,
    "px-3 py-2",
    mono,
    meta,
    muted_ink,
];
const DISABLED_REASON: &str = sx![
    "flex w-full min-w-0 flex-row items-center gap-1 px-3 pb-2",
    mono,
    meta,
    muted_ink
];

/// The interaction mode of a [`Composer`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ComposerMode {
    /// Ordinary prompt input.
    #[default]
    Normal,
    /// Shell command input.
    Shell,
    /// Waiting for a host question to be answered.
    Waiting,
    /// The current draft is invalid.
    Invalid,
}

/// Props for [`Composer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ComposerProps {
    /// Controlled text.
    pub value: Prop<Option<SharedString>>,
    /// Initial text when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Shown while empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Prompt before the field; `>` by default.
    pub prompt: Prop<Option<SharedString>>,
    /// Label of the submit button; `Send` by default.
    pub submit_label: Prop<Option<SharedString>>,
    /// Label of the running-state stop button; `Stop` by default.
    pub stop_label: Prop<Option<SharedString>>,
    /// Persistent hint below the field.
    pub hint: Prop<Option<SharedString>>,
    /// A validation or send error below the field.
    pub error: Prop<Option<SharedString>>,
    /// An action is running: the toolbar offers Stop instead of Send.
    #[prop(default)]
    pub running: Prop<bool>,
    /// A cancellation is in progress: Stop is disabled and the state is
    /// announced while the field stays editable unless `disabled` is set.
    #[prop(default)]
    pub cancelling: Prop<bool>,
    /// Blocks editing and both actions.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The current value fails the app's checks.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// Spoken name of the field.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Extra controls rendered in the action row before the built-in
    /// Send/Stop button. The app owns their labels, state and events.
    pub trailing: Prop<Option<Slot>>,
    /// Content rendered below the toolbar, such as shortcut hints. The app
    /// owns its content and interactive controls.
    pub footer: Prop<Option<Slot>>,
    /// Test identity forwarded to the inner native multiline field, so tests
    /// can target it by `id:<fieldTestID>` instead of its accessibility label.
    #[prop(rename = "fieldTestID")]
    pub field_test_id: Prop<Option<SharedString>>,
    /// Content above the field for mode tags or reference chips.
    pub header: Prop<Option<Slot>>,
    /// A chip row below the input and above the actions.
    pub toolbar: Prop<Option<Slot>>,
    /// Queued follow-up content shown above the input row.
    pub queue: Prop<Option<Slot>>,
    /// Normal, shell, waiting or invalid.
    #[prop(default)]
    pub mode: Prop<ComposerMode>,
    /// A muted inline suggestion accepted with Tab or Right arrow.
    pub ghost_suggestion: Prop<Option<SharedString>>,
    /// Continues `-`, `*`, `+`, numbered and task list markers after an
    /// inserted newline on Shift+Enter. Default true; set false for plain
    /// newlines only.
    #[prop(default = true)]
    pub list_continuation: Prop<bool>,
    /// Why the composer is disabled, shown as a quiet muted note.
    pub disabled_reason: Prop<Option<SharedString>>,
    /// Earlier submitted prompts available with Up/Down.
    #[prop(default)]
    pub history: Prop<Vec<SharedString>>,
    /// Enables Up/Down history navigation.
    #[prop(default)]
    pub history_search: Prop<bool>,
    /// Whether a paste inserts its text (`insert`, default) or only reports
    /// it (`report`); files and images are never inserted as text.
    #[prop(default)]
    pub paste_behavior: Prop<PasteBehavior>,
    /// The largest pasted file read, in bytes; larger files reach `onPaste`
    /// in `tooLarge` with only their name, MIME type and size. Default: every
    /// file is read.
    #[prop(default = u64::MAX)]
    pub paste_max_size: Prop<u64>,
    /// Allows submitting while the field is empty, for prompts that carry
    /// their payload elsewhere, such as staged attachments.
    #[prop(default)]
    pub allow_empty_submit: Prop<bool>,
}

/// Events emitted by [`Composer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ComposerEvent {
    /// The text changed.
    #[args(value)]
    Change(SharedString),
    /// The user submitted the current text.
    #[args(value)]
    Submit(SharedString),
    /// The user pressed Stop while `running`.
    Stop,
    /// The effective mode changed, including automatic `!` shell entry and Esc exit.
    #[args(mode)]
    ModeChange(ComposerMode),
    /// The user submitted text while in `Waiting` mode; this is an answer, not a new task.
    #[args(value)]
    Answer(SharedString),
    /// The user asked for shell completion and no local history matched.
    #[args(value)]
    Complete(SharedString),
    /// The user pressed the background key in shell mode.
    #[args(value)]
    Background(SharedString),
    /// The user pasted into the field: text, images/files as `File`s, local
    /// `file:` URLs, or files too large for `pasteMaxSize`. Reported before
    /// the `onChange` of inserted text; images and files are never inserted.
    #[args(event)]
    Paste(PasteEventPayload),
}

/// A list continuation applied to the value after an inserted newline.
struct ListEdit {
    value: String,
    caret_utf16: u32,
}

/// After `before` became `after` by inserting one newline, continue an
/// open bullet, numbered or task list item, unless the line is inside a
/// fenced code block.
fn list_continuation(before: &str, after: &str) -> Option<ListEdit> {
    let mut prefix = before
        .bytes()
        .zip(after.bytes())
        .take_while(|(left, right)| left == right)
        .count();
    while prefix > 0 && (!before.is_char_boundary(prefix) || !after.is_char_boundary(prefix)) {
        prefix -= 1;
    }
    let max_suffix = before.len().min(after.len()).saturating_sub(prefix);
    let mut suffix = 0;
    while suffix < max_suffix
        && before.as_bytes()[before.len() - 1 - suffix]
            == after.as_bytes()[after.len() - 1 - suffix]
    {
        suffix += 1;
    }
    while suffix > 0
        && (!before.is_char_boundary(before.len() - suffix)
            || !after.is_char_boundary(after.len() - suffix))
    {
        suffix -= 1;
    }
    if &after[prefix..after.len() - suffix] != "\n" {
        return None;
    }
    let before_newline = &after[..prefix];
    let line_start = before_newline.rfind('\n').map_or(0, |index| index + 1);
    if inside_fence(&before_newline[..line_start]) {
        return None;
    }
    let line = &before_newline[line_start..];
    let marker = list_marker(line)?;
    let insert_at = prefix + 1;
    let mut value = String::with_capacity(after.len() + marker.len());
    value.push_str(&after[..insert_at]);
    value.push_str(&marker);
    value.push_str(&after[insert_at..]);
    let caret = value[..insert_at + marker.len()].encode_utf16().count() as u32;
    Some(ListEdit {
        value,
        caret_utf16: caret,
    })
}

fn inside_fence(prefix: &str) -> bool {
    let mut fence: Option<(char, usize)> = None;
    for line in prefix.lines() {
        let trimmed = line.trim_start();
        match fence {
            Some((ch, len)) => {
                let run = trimmed.chars().take_while(|&c| c == ch).count();
                if run >= len && trimmed[run..].trim().is_empty() {
                    fence = None;
                }
            }
            None => {
                for ch in ['`', '~'] {
                    let run = trimmed.chars().take_while(|&c| c == ch).count();
                    if run >= 3 {
                        fence = Some((ch, run));
                        break;
                    }
                }
            }
        }
    }
    fence.is_some()
}

fn list_marker(line: &str) -> Option<String> {
    let indent_len = line.len() - line.trim_start_matches([' ', '\t']).len();
    let indent = &line[..indent_len];
    let rest = &line[indent_len..];
    let bytes = rest.as_bytes();
    if bytes.len() >= 2 && matches!(bytes[0], b'-' | b'*' | b'+') && bytes[1] == b' ' {
        let after_bullet = &rest[2..];
        for checkbox in ["[ ] ", "[x] ", "[X] "] {
            if let Some(content) = after_bullet.strip_prefix(checkbox) {
                if content.trim().is_empty() {
                    return None;
                }
                return Some(format!("{indent}{} [ ] ", &rest[..1]));
            }
        }
        if after_bullet.trim().is_empty() {
            return None;
        }
        return Some(format!("{indent}{} ", &rest[..1]));
    }
    let digits = bytes.iter().take_while(|b| b.is_ascii_digit()).count();
    if digits > 0
        && bytes.get(digits).is_some_and(|b| matches!(b, b'.' | b')'))
        && bytes.get(digits + 1) == Some(&b' ')
    {
        let content = &rest[digits + 2..];
        if content.trim().is_empty() {
            return None;
        }
        let number: u64 = rest[..digits].parse().ok()?;
        let next = number.checked_add(1)?;
        return Some(format!("{indent}{next}{} ", &rest[digits..digits + 1],));
    }
    None
}

/// The methods of a [`Composer`]'s ref.
pub struct ComposerApi {
    field: ComponentRef<Textarea>,
    disabled: Prop<bool>,
}

#[methods]
impl ComposerApi {
    /// Takes the keyboard focus into the prompt field. A disabled composer
    /// stays unfocused.
    pub fn focus(&self) {
        if self.disabled.get_untracked() {
            return;
        }
        if let Some(api) = self.field.api::<TextareaApi>() {
            api.focus();
        }
    }
}

/// A prompt field with an ASCII prompt, submit/stop action and hint row.
///
/// Return submits and keeps focus; Shift+Return inserts a newline on desktop
/// and in the terminal. The field is the native multiline input, so selection,
/// paste, undo, IME and screen-reader editing stay on `nsh/base`.
#[component(methods = ComposerApi)]
pub fn Composer(props: ComposerProps, cx: Scope<ComposerEvent>) -> impl IntoElement {
    let field = component_ref::<Textarea>();
    cx.methods(ComposerApi {
        field,
        disabled: props.disabled,
    });
    let initial = props
        .value
        .get_untracked()
        .or_else(|| props.default_value.get_untracked())
        .unwrap_or_default();
    let draft = signal(initial);
    let controlled = props.value;
    effect(move || {
        if let Some(value) = controlled.get() {
            untracked(|| draft.set(value));
        }
    });
    let last_prop_mode = stored(props.mode.get_untracked());
    let mode_override = signal(None::<ComposerMode>);
    effect(move || {
        let next = props.mode.get();
        let was = last_prop_mode.replace(next);
        if was != next
            && mode_override
                .get_untracked()
                .is_some_and(|current| current != next)
        {
            untracked(|| mode_override.set(None));
        }
    });
    let mode = computed(move || mode_override.get().unwrap_or_else(|| props.mode.get()));
    let mode_for_invalid = mode;
    let is_invalid = move || props.invalid.get() || mode_for_invalid.get() == ComposerMode::Invalid;
    let refusal = Refusal::new();
    refusal.watch(is_invalid);
    let current = move || props.value.get().unwrap_or_else(|| draft.get()).to_string();
    let field_focused = signal(false);
    let ghost_dismissed = signal(false);
    let paste_guard = signal(false);
    let last_suggestion = stored(props.ghost_suggestion.get_untracked());
    effect(move || {
        let next = props.ghost_suggestion.get();
        if last_suggestion.replace(next.clone()) != next {
            untracked(|| ghost_dismissed.set(false));
        }
    });
    let history_index = signal(None::<usize>);
    let saved_draft = signal(SharedString::default());
    let field_handle = field;
    let apply_value = move |value: SharedString| {
        untracked(|| draft.set(value.clone()));
        cx.emit(ComposerEvent::Change(value));
    };
    let exit_shell = move || {
        untracked(|| mode_override.set(Some(ComposerMode::Normal)));
        cx.emit(ComposerEvent::ModeChange(ComposerMode::Normal));
    };
    let enter_shell = move || {
        untracked(|| mode_override.set(Some(ComposerMode::Shell)));
        cx.emit(ComposerEvent::ModeChange(ComposerMode::Shell));
    };
    let complete_shell = move || {
        if untracked(|| props.disabled.get()) {
            return;
        }
        let value = current();
        let next = props
            .history
            .get_untracked()
            .into_iter()
            .rev()
            .find(|entry| {
                entry.as_str().starts_with(value.as_str()) && entry.as_str() != value.as_str()
            });
        match next {
            Some(next) => {
                untracked(|| ghost_dismissed.set(true));
                untracked(|| draft.set(next.clone()));
                cx.emit(ComposerEvent::Change(next));
            }
            None => cx.emit(ComposerEvent::Complete(SharedString::from(value))),
        }
    };
    let step_history = move |delta: i32| {
        let history = props.history.get_untracked();
        if history.is_empty() {
            return;
        }
        let len = history.len();
        let index = history_index.get_untracked();
        let next = match (delta < 0, index) {
            (true, None) => Some(len - 1),
            (true, Some(0)) => Some(0),
            (true, Some(i)) => Some(i - 1),
            (false, Some(i)) if i + 1 < len => Some(i + 1),
            (false, _) => None,
        };
        if next == index {
            return;
        }
        if index.is_none() {
            untracked(|| saved_draft.set(SharedString::from(current())));
        }
        let value = match next {
            Some(i) => history[i].clone(),
            None => saved_draft.get_untracked(),
        };
        untracked(|| history_index.set(next));
        apply_value(value);
    };
    effect(move || {
        if !field_focused.get() || props.disabled.get() || !props.history_search.get() {
            return;
        }
        if props.history.get().is_empty() {
            return;
        }
        let options = KeyOptions {
            when: When::Always,
            repeat: true,
            ..KeyOptions::default()
        };
        on_key_with("up", options, move |_| step_history(-1));
        on_key_with("down", options, move |_| step_history(1));
    });
    let ghost_available = computed(move || {
        !props.disabled.get()
            && !ghost_dismissed.get()
            && mode.get() == ComposerMode::Normal
            && current().is_empty()
            && props
                .ghost_suggestion
                .get()
                .is_some_and(|value| !value.is_empty())
    });
    effect(move || {
        if !field_focused.get() || props.disabled.get() {
            return;
        }
        let mode_for_tab = mode;
        let complete = complete_shell;
        let accept = apply_value;
        on_key_with(
            "tab",
            KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            },
            move |_| {
                if mode_for_tab.get() == ComposerMode::Shell {
                    complete();
                    return;
                }
                if !ghost_available.get() {
                    return;
                }
                let Some(suggestion) = untracked(|| props.ghost_suggestion.get()) else {
                    return;
                };
                untracked(|| ghost_dismissed.set(true));
                accept(suggestion);
                if let Some(api) = field_handle.api::<TextareaApi>() {
                    api.focus();
                }
            },
        );
        let mode_for_right = mode;
        let ghost_for_right = ghost_available;
        on_key_with(
            "right",
            KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            },
            move |_| {
                if mode_for_right.get() != ComposerMode::Normal || !ghost_for_right.get() {
                    return;
                }
                let Some(suggestion) = untracked(|| props.ghost_suggestion.get()) else {
                    return;
                };
                untracked(|| ghost_dismissed.set(true));
                apply_value(suggestion);
                if let Some(api) = field_handle.api::<TextareaApi>() {
                    api.focus();
                }
            },
        );
    });
    let current_mode = move || mode_override.get().unwrap_or_else(|| props.mode.get());
    let can_submit = move || {
        current_mode() != ComposerMode::Waiting
            && !props.disabled.get()
            && !props.running.get()
            && !props.cancelling.get()
            && (props.allow_empty_submit.get() || !current().trim().is_empty())
    };
    let terminal = !Dialect::current().has_pixel();
    view()
        .role(AccessibilityRole::Group)
        .label("Message composer")
        .accessibility_state(move || AccessibilityState {
            disabled: props.disabled.get(),
            busy: props.running.get() || props.cancelling.get(),
            ..AccessibilityState::default()
        })
        .app_class({
            let mode_for_class = mode;
            move || {
                let state = if props.disabled.get() {
                    DISABLED
                } else if is_invalid() {
                    if refusal.heating() {
                        INVALID_INK
                    } else {
                        INVALID
                    }
                } else if mode_for_class.get() == ComposerMode::Waiting {
                    WAITING_EDGE
                } else {
                    ""
                };
                Some(cn([ROOT, state]))
            }
        })
        .on_key_down({
            let mode_for_keys = mode;
            move |event: &KeyEvent| {
                if event.is_composing || untracked(|| props.disabled.get()) {
                    return;
                }
                if event.modifiers.ctrl
                    && !event.modifiers.cmd
                    && !event.modifiers.alt
                    && event.key.as_str() == "b"
                    && mode_for_keys.get() == ComposerMode::Shell
                {
                    cx.emit(ComposerEvent::Background(SharedString::from(current())));
                } else if event.key.as_str() == "Escape"
                    && mode_for_keys.get() == ComposerMode::Shell
                {
                    exit_shell();
                }
            }
        })
        .child(when(
            {
                let mode_for_header = mode;
                move || {
                    mode_for_header.get() != ComposerMode::Normal || props.header.get().is_some()
                }
            },
            move || {
                let mode_for_badge = mode;
                view()
                    .app_class(Some(SharedString::from(HEADER_ROW)))
                    .child(dynamic(move || match mode_for_badge.get() {
                        ComposerMode::Normal => None,
                        ComposerMode::Shell => Some({
                            let mut badge = view().flex_row().items_center().gap_1().child(
                                text("! SHELL").app_class(Some(SharedString::from(MODE_BADGE))),
                            );
                            if props.running.get() {
                                badge = badge.child(
                                    text("●")
                                        .accessibility_elements_hidden(true)
                                        .app_class(Some(SharedString::from(sx![signal_ink]))),
                                );
                            }
                            badge.into_element()
                        }),
                        ComposerMode::Waiting => Some(
                            text("[~] WAITING")
                                .app_class(Some(SharedString::from(MODE_WAIT)))
                                .into_element(),
                        ),
                        ComposerMode::Invalid => Some(
                            text("[!] INVALID")
                                .app_class(Some(SharedString::from(MODE_INVALID)))
                                .into_element(),
                        ),
                    }))
                    .child(
                        props
                            .header
                            .place(|slot| slot.app_class(Some(SharedString::from(HEADER_SLOT)))),
                    )
            },
        ))
        .child(when(
            move || props.queue.get().is_some(),
            move || {
                view()
                    .app_class(Some(SharedString::from(QUEUE_ROW)))
                    .child(props.queue.place(|slot| slot))
            },
        ))
        .child({
            let mode_for_prompt = mode;
            let mode_for_placeholder = mode;
            let mode_for_hint = mode;
            let mode_for_change = mode;
            let mode_for_submit = mode;
            let mode_for_event = mode;
            let ghost_for_placeholder = ghost_available;
            let ghost_for_overlay = ghost_available;
            view()
                .app_class(Some(SharedString::from(ROW)))
                .child(dynamic(move || {
                    let prompt = if mode_for_prompt.get() == ComposerMode::Shell {
                        SharedString::from("!")
                    } else {
                        props
                            .prompt
                            .get()
                            .unwrap_or_else(|| SharedString::from(">"))
                    };
                    Some(
                        text(prompt)
                            .app_class(Some(SharedString::from(PROMPT)))
                            .into_element(),
                    )
                }))
                .child({
                    let ghost_placeholder = ghost_for_placeholder;
                    let placeholder = Prop::bind(move || {
                        if !terminal && ghost_placeholder.get() {
                            return None;
                        }
                        match mode_for_placeholder.get() {
                            ComposerMode::Shell => props
                                .placeholder
                                .get()
                                .or_else(|| Some(SharedString::from("! command"))),
                            ComposerMode::Waiting => props.placeholder.get().or_else(|| {
                                Some(SharedString::from("Answer the question above..."))
                            }),
                            ComposerMode::Normal | ComposerMode::Invalid => props.placeholder.get(),
                        }
                    });
                    let field_element = textarea()
                        .component_ref(&field)
                        .value(Prop::bind(move || {
                            Some(props.value.get().unwrap_or_else(|| draft.get()))
                        }))
                        .placeholder(placeholder)
                        .disabled(props.disabled)
                        .invalid(is_invalid)
                        .auto_correct(false)
                        .paste_behavior(props.paste_behavior)
                        .paste_max_size(props.paste_max_size)
                        .submit_behavior(SubmitBehavior::Submit)
                        .return_key_type(ReturnKeyType::Send)
                        .accessibility_label(props.accessibility_label)
                        .accessibility_hint(Prop::bind(move || match mode_for_hint.get() {
                            ComposerMode::Normal => None,
                            ComposerMode::Shell => Some(SharedString::from("Shell mode")),
                            ComposerMode::Waiting => {
                                Some(SharedString::from("Waiting for an answer"))
                            }
                            ComposerMode::Invalid => Some(SharedString::from("Invalid input")),
                        }))
                        .app_class(Some(SharedString::from(FIELD)))
                        .on_change(move |value: &SharedString| {
                            let before = current();
                            let pasted = untracked(|| {
                                let value = paste_guard.get();
                                paste_guard.set(false);
                                value
                            });
                            let enter_shell_now = before.is_empty()
                                && value.starts_with('!')
                                && mode_for_change.get() == ComposerMode::Normal
                                && !untracked(|| props.disabled.get());
                            if enter_shell_now {
                                let command = SharedString::from(value[1..].to_owned());
                                untracked(|| {
                                    draft.set(command.clone());
                                    history_index.set(None);
                                    ghost_dismissed.set(true);
                                    mode_override.set(Some(ComposerMode::Shell));
                                });
                                cx.emit(ComposerEvent::Change(command));
                                cx.emit(ComposerEvent::ModeChange(ComposerMode::Shell));
                                return;
                            }
                            let continued = if !pasted
                                && untracked(|| props.list_continuation.get())
                                && mode_for_change.get() == ComposerMode::Normal
                                && !untracked(|| props.disabled.get())
                            {
                                list_continuation(&before, value.as_str())
                            } else {
                                None
                            };
                            let (next, caret) = match continued {
                                Some(edit) => {
                                    (SharedString::from(edit.value), Some(edit.caret_utf16))
                                }
                                None => (value.clone(), None),
                            };
                            untracked(|| {
                                draft.set(next.clone());
                                history_index.set(None);
                                ghost_dismissed.set(false);
                            });
                            cx.emit(ComposerEvent::Change(next));
                            if let Some(caret) = caret {
                                let handle = field_handle;
                                set_timeout(Duration::from_millis(0), move || {
                                    if let Some(api) = handle.api::<TextareaApi>() {
                                        api.focus();
                                        api.set_selection(caret, caret);
                                    }
                                });
                            }
                        })
                        .on_submit(move |value: &SharedString| {
                            if untracked(|| props.disabled.get()) {
                                return;
                            }
                            if mode_for_submit.get() == ComposerMode::Waiting {
                                cx.emit(ComposerEvent::Answer(value.clone()));
                                return;
                            }
                            if untracked(can_submit) {
                                cx.emit(ComposerEvent::Submit(value.clone()));
                            }
                        })
                        .on_paste(move |event: &PasteEventPayload| {
                            if !untracked(|| props.disabled.get()) {
                                untracked(|| paste_guard.set(true));
                                let guard = paste_guard;
                                set_timeout(Duration::from_millis(0), move || {
                                    untracked(|| guard.set(false));
                                });
                                cx.emit(ComposerEvent::Paste(event.clone()));
                            }
                        })
                        .on_key_press(move |key: &SharedString| {
                            if key.as_str() == "Escape" && !untracked(|| props.disabled.get()) {
                                if mode_for_event.get() == ComposerMode::Shell {
                                    exit_shell();
                                } else {
                                    untracked(|| ghost_dismissed.set(true));
                                }
                            }
                        })
                        .on_focus(move || untracked(|| field_focused.set(true)))
                        .on_blur(move || {
                            untracked(|| {
                                field_focused.set(false);
                                ghost_dismissed.set(true);
                            })
                        });
                    let field_element = match props.field_test_id.get_untracked() {
                        Some(id) => field_element.test_id(id.as_str()),
                        None => field_element,
                    };
                    if terminal {
                        field_element.into_element()
                    } else {
                        view()
                            .app_class(Some(SharedString::from(FIELD_WRAP)))
                            .child(field_element)
                            .child(dynamic(move || {
                                if !ghost_for_overlay.get() {
                                    return None;
                                }
                                let suggestion = props.ghost_suggestion.get()?;
                                Some(
                                    text(suggestion)
                                        .app_class(Some(SharedString::from(GHOST)))
                                        .into_element(),
                                )
                            }))
                            .into_element()
                    }
                })
        })
        .child(dynamic(move || {
            if !terminal || !ghost_available.get() {
                return None;
            }
            let suggestion = props.ghost_suggestion.get()?;
            Some(
                view()
                    .app_class(Some(SharedString::from(GHOST_ROW)))
                    .child(text("Tab"))
                    .child(text("→"))
                    .child(text(suggestion))
                    .into_element(),
            )
        }))
        .child(when(
            move || props.toolbar.get().is_some(),
            move || {
                view()
                    .app_class(Some(SharedString::from(CHIPS_ROW)))
                    .child(props.toolbar.place(|slot| slot))
            },
        ))
        .child(
            view()
                .app_class(Some(SharedString::from(TOOLBAR)))
                .child(dynamic(move || {
                    let error = props.error.get();
                    let hint = props.hint.get();
                    let running = props.running.get();
                    let cancelling = props.cancelling.get();
                    let content = if let Some(error) = error {
                        text(error).app_class(Some(SharedString::from(ERROR)))
                    } else if cancelling {
                        text("Cancelling. Stop is unavailable.")
                            .accessibility_live_region(|| LiveRegion::Polite)
                            .app_class(Some(SharedString::from(HINT)))
                    } else if running {
                        text(hint.unwrap_or_else(|| {
                            SharedString::from("Running. Press Stop to cancel.")
                        }))
                        .app_class(Some(SharedString::from(HINT)))
                    } else {
                        text(hint.unwrap_or_default()).app_class(Some(SharedString::from(HINT)))
                    };
                    Some(content.into_element())
                }))
                .child(
                    view()
                        .app_class(Some(SharedString::from(ACTIONS)))
                        .child(
                            props
                                .trailing
                                .place(|slot| slot.app_class(Some(SharedString::from(TRAILING)))),
                        )
                        .child(dynamic(move || {
                            if props.running.get() {
                                let label = props
                                    .stop_label
                                    .get()
                                    .unwrap_or_else(|| SharedString::from("Stop"));
                                return Some(
                                    button()
                                        .label(Some(label))
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .disabled(move || {
                                            props.disabled.get() || props.cancelling.get()
                                        })
                                        .on_press(move || {
                                            if !untracked(|| props.disabled.get())
                                                && !untracked(|| props.cancelling.get())
                                            {
                                                cx.emit(ComposerEvent::Stop);
                                            }
                                        })
                                        .into_element(),
                                );
                            }
                            let label = props
                                .submit_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("Send"));
                            Some(
                                button()
                                    .label(Some(label))
                                    .variant(ButtonVariant::Default)
                                    .size(ButtonSize::Sm)
                                    .disabled(move || !can_submit())
                                    .on_press(move || {
                                        if can_submit() {
                                            cx.emit(ComposerEvent::Submit(SharedString::from(
                                                current(),
                                            )));
                                        }
                                    })
                                    .into_element(),
                            )
                        })),
                ),
        )
        .child(dynamic(move || {
            if props.disabled.get() {
                return None;
            }
            let row = match mode.get() {
                ComposerMode::Shell => view()
                    .app_class(Some(SharedString::from(MODE_HINT_ROW)))
                    .child(kbd().label(Some(SharedString::from("Tab"))))
                    .child(text("complete"))
                    .child(text("·"))
                    .child(kbd().label(Some(SharedString::from("Ctrl+B"))))
                    .child(text("background"))
                    .child(text("·"))
                    .child(kbd().label(Some(SharedString::from("Esc"))))
                    .child(text("exit")),
                ComposerMode::Waiting => view()
                    .app_class(Some(SharedString::from(MODE_HINT_ROW)))
                    .child(kbd().label(Some(SharedString::from("Enter"))))
                    .child(text("submit"))
                    .child(text("·"))
                    .child(kbd().label(Some(SharedString::from("Shift+Enter"))))
                    .child(text("newline")),
                ComposerMode::Normal | ComposerMode::Invalid => return None,
            };
            Some(row.into_element())
        }))
        .child(dynamic(move || {
            if !props.disabled.get() {
                return None;
            }
            let reason = props.disabled_reason.get()?;
            Some(
                view()
                    .app_class(Some(SharedString::from(DISABLED_REASON)))
                    .child(text(format!("[i] {reason}")))
                    .into_element(),
            )
        }))
        .child(
            props
                .footer
                .place(|slot| slot.app_class(Some(SharedString::from(FOOTER)))),
        )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Composer>();
}

#[cfg(test)]
mod tests {
    use super::list_continuation;

    #[test]
    fn list_continuation_follows_bullets_numbers_tasks_and_skips_code() {
        let edit = list_continuation("- first", "- first\n").expect("bullet continues");
        assert_eq!(edit.value, "- first\n- ");
        assert_eq!(
            edit.caret_utf16,
            "- first\n- ".encode_utf16().count() as u32
        );

        let edit = list_continuation("1. first", "1. first\n").expect("number continues");
        assert_eq!(edit.value, "1. first\n2. ");

        let edit = list_continuation("  - [ ] task", "  - [ ] task\n").expect("task continues");
        assert_eq!(edit.value, "  - [ ] task\n  - [ ] ");

        let edit = list_continuation("1) one\n2) two", "1) one\n2) two\n")
            .expect("ordered continues at the end");
        assert_eq!(edit.value, "1) one\n2) two\n3) ");

        assert!(list_continuation("- ", "- \n").is_none());
        assert!(list_continuation("```\n- code", "```\n- code\n").is_none());
        assert!(list_continuation("plain", "plain\n").is_none());
        assert!(list_continuation("- first", "- first more").is_none());
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = crate::cn::cn([
            super::ROOT,
            super::INVALID,
            super::INVALID_INK,
            super::DISABLED,
            super::WAITING_EDGE,
            super::ROW,
            super::PROMPT,
            super::FIELD,
            super::FIELD_WRAP,
            super::TOOLBAR,
            super::HINT,
            super::ERROR,
            super::ACTIONS,
            super::TRAILING,
            super::FOOTER,
            super::HEADER_ROW,
            super::HEADER_SLOT,
            super::QUEUE_ROW,
            super::CHIPS_ROW,
            super::MODE_BADGE,
            super::MODE_WAIT,
            super::MODE_INVALID,
            super::GHOST,
            super::GHOST_ROW,
            super::MODE_HINT_ROW,
            super::DISABLED_REASON,
            "text-accent-foreground",
        ]);
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
