//! A prompt composer composed from the native multiline field.

use nsh_core::LiveRegion;
use nsh_core::keymap::When;
use nsh_core::prelude::*;

use super::super::button::{ButtonSize, ButtonVariant, button};
use super::textarea::{Textarea, TextareaApi, textarea};
use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::Refusal;

const ROOT: &str = "flex w-full min-w-0 flex-col rounded-none border border-input \
    bg-card font-mono focus-within:border-primary focus-within:ring-1 \
    focus-within:ring-ring";
const INVALID: &str = "border-destructive focus-within:border-destructive \
    focus-within:ring-destructive";
const INVALID_INK: &str = "border-primary focus-within:border-primary focus-within:ring-primary";
const DISABLED: &str = "border-border bg-muted";
const ROW: &str = "flex min-w-0 flex-row items-start gap-2 px-3 pt-3";
const PROMPT: &str = "shrink-0 pt-1 font-mono text-sm font-bold text-muted-foreground \
    select-none";
const FIELD: &str = "min-h-16 flex-1 border-0 bg-transparent p-0 shadow-none outline-none \
    focus-visible:ring-0";
const FIELD_WRAP: &str = "relative min-h-16 min-w-0 flex-1";
const TOOLBAR: &str = "flex flex-row flex-wrap items-center justify-between gap-2 \
    bg-background px-3 py-2";
const HINT: &str = "min-w-0 flex-1 font-mono text-[11px] text-muted-foreground";
const ERROR: &str = "min-w-0 flex-1 font-mono text-[11px] font-bold text-destructive";
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-2";
const TRAILING: &str = "flex shrink-0 flex-row items-center gap-2";
const FOOTER: &str = "flex w-full min-w-0 flex-row flex-wrap items-center gap-2 \
    bg-background px-3 py-2 font-mono text-[11px] \
    text-muted-foreground";
const HEADER_ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 \
    bg-background px-3 py-1.5 font-mono text-[11px]";
const HEADER_SLOT: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const QUEUE_ROW: &str = "min-w-0 bg-background px-3 py-2";
const CHIPS_ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 \
    bg-background px-3 py-2";
const MODE_BADGE: &str = "shrink-0 border border-foreground bg-foreground px-1.5 py-0.5 \
    font-mono text-[10px] font-bold text-background";
const MODE_WAIT: &str = "shrink-0 border border-primary px-1.5 py-0.5 font-mono \
    text-[10px] font-bold text-primary";
const MODE_INVALID: &str = "shrink-0 border border-destructive px-1.5 py-0.5 font-mono \
    text-[10px] font-bold text-destructive";
const GHOST: &str = "pointer-events-none absolute left-0 right-0 top-0 truncate \
    border-b border-dashed border-border pb-px font-mono text-sm \
    text-muted-foreground opacity-70";
const GHOST_ROW: &str = "flex min-w-0 flex-row items-center gap-1 bg-background px-3 py-1 \
    font-mono text-[11px] text-muted-foreground";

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
    /// A muted inline suggestion accepted with Tab.
    pub ghost_suggestion: Prop<Option<SharedString>>,
    /// Earlier submitted prompts available with Up/Down.
    #[prop(default)]
    pub history: Prop<Vec<SharedString>>,
    /// Enables Up/Down history navigation.
    #[prop(default)]
    pub history_search: Prop<bool>,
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
    let mode = props.mode;
    let is_invalid = move || props.invalid.get() || mode.get() == ComposerMode::Invalid;
    let refusal = Refusal::new();
    refusal.watch(is_invalid);
    let current = move || props.value.get().unwrap_or_else(|| draft.get()).to_string();
    let field_focused = signal(false);
    let history_index = signal(None::<usize>);
    let saved_draft = signal(SharedString::default());
    let field_handle = field;
    let apply_value = move |value: SharedString| {
        untracked(|| draft.set(value.clone()));
        cx.emit(ComposerEvent::Change(value));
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
    effect(move || {
        if !field_focused.get() || props.disabled.get() {
            return;
        }
        let Some(suggestion) = props.ghost_suggestion.get() else {
            return;
        };
        if !current().is_empty() {
            return;
        }
        on_key_with(
            "tab",
            KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            },
            move |_| {
                apply_value(suggestion.clone());
                if let Some(api) = field_handle.api::<TextareaApi>() {
                    api.focus();
                }
            },
        );
    });
    let can_submit = move || {
        props.mode.get() != ComposerMode::Waiting
            && !props.disabled.get()
            && !props.running.get()
            && !props.cancelling.get()
            && !current().trim().is_empty()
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
        .app_class(move || {
            let state = if props.disabled.get() {
                DISABLED
            } else if is_invalid() {
                if refusal.heating() {
                    INVALID_INK
                } else {
                    INVALID
                }
            } else {
                ""
            };
            Some(cn([ROOT, state]))
        })
        .child(when(
            move || mode.get() != ComposerMode::Normal || props.header.get().is_some(),
            move || {
                view()
                    .app_class(Some(SharedString::from(HEADER_ROW)))
                    .child(dynamic(move || match mode.get() {
                        ComposerMode::Normal => None,
                        ComposerMode::Shell => Some(
                            text("! SHELL")
                                .app_class(Some(SharedString::from(MODE_BADGE)))
                                .into_element(),
                        ),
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
        .child(
            view()
                .app_class(Some(SharedString::from(ROW)))
                .child(dynamic(move || {
                    let prompt = if mode.get() == ComposerMode::Shell {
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
                    let placeholder = if terminal {
                        props.placeholder
                    } else {
                        Prop::bind(move || {
                            if !props.disabled.get() && props.ghost_suggestion.get().is_some() {
                                None
                            } else {
                                props.placeholder.get()
                            }
                        })
                    };
                    let field_element = textarea()
                        .component_ref(&field)
                        .value(Prop::bind(move || {
                            Some(props.value.get().unwrap_or_else(|| draft.get()))
                        }))
                        .placeholder(placeholder)
                        .disabled(props.disabled)
                        .invalid(is_invalid)
                        .auto_correct(false)
                        .submit_behavior(SubmitBehavior::Submit)
                        .return_key_type(ReturnKeyType::Send)
                        .accessibility_label(props.accessibility_label)
                        .app_class(Some(SharedString::from(FIELD)))
                        .on_change(move |value: &SharedString| {
                            untracked(|| {
                                draft.set(value.clone());
                                history_index.set(None);
                            });
                            cx.emit(ComposerEvent::Change(value.clone()));
                        })
                        .on_submit(move |value: &SharedString| {
                            if untracked(can_submit) && !value.trim().is_empty() {
                                cx.emit(ComposerEvent::Submit(value.clone()));
                            }
                        })
                        .on_focus(move || untracked(|| field_focused.set(true)))
                        .on_blur(move || untracked(|| field_focused.set(false)));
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
                                if props.disabled.get() {
                                    return None;
                                }
                                let suggestion = props.ghost_suggestion.get()?;
                                if !current().is_empty() {
                                    return None;
                                }
                                Some(
                                    text(suggestion)
                                        .app_class(Some(SharedString::from(GHOST)))
                                        .into_element(),
                                )
                            }))
                            .into_element()
                    }
                }),
        )
        .child(dynamic(move || {
            if !terminal || props.disabled.get() {
                return None;
            }
            let suggestion = props.ghost_suggestion.get()?;
            if !current().is_empty() {
                return None;
            }
            Some(
                view()
                    .app_class(Some(SharedString::from(GHOST_ROW)))
                    .child(text("Tab"))
                    .child(text("↵"))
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
    #[test]
    fn every_class_is_known_to_nsh() {
        let all = crate::cn::cn([
            super::ROOT,
            super::INVALID,
            super::INVALID_INK,
            super::DISABLED,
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
        ]);
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
