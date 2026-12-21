//! A masked credential field that never exposes its value in labels or logs.

use nsh_core::prelude::*;
use nsh_core::{Checked, LiveRegion};

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;

const ROOT: &str = "flex w-full min-w-0 flex-col gap-1.5 font-mono text-foreground";
const LABEL_LINE: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2";
const LABEL: &str = "shrink-0 font-mono text-[11px] font-bold tracking-wide text-foreground";
const ENV_TAG: &str = "shrink-0 border border-primary px-1 font-mono text-[11px] font-bold \
    text-accent-foreground";
const WRAPPER: &str = "flex h-9 w-full min-w-0 flex-row items-stretch border border-input \
    bg-card focus-within:border-primary focus-within:ring-2 focus-within:ring-ring";
const WRAPPER_TERMINAL: &str = "flex h-12 w-full min-w-0 flex-row items-stretch border \
    border-input bg-card focus-within:border-primary focus-within:ring-2 \
    focus-within:ring-ring";
const WRAPPER_INVALID: &str = "border-destructive focus-within:border-destructive \
    focus-within:ring-destructive";
const WRAPPER_OFF: &str = "border-border bg-muted text-muted-foreground";
const PREFIX: &str = "flex shrink-0 items-center border-r border-border bg-secondary px-2.5 \
    font-mono text-[11px] font-bold tracking-wide text-secondary-foreground";
const PREFIX_ENV: &str = "flex shrink-0 items-center border-r border-border bg-background \
    px-2.5 font-mono text-[11px] font-bold text-muted-foreground";
const FIELD: &str = "h-full min-w-0 flex-1 border-0 bg-transparent px-3 font-mono text-[13px] \
    text-foreground outline-none placeholder:text-muted-foreground focus-visible:ring-0 \
    disabled:bg-muted disabled:text-muted-foreground";
const REVEAL: &str = "flex shrink-0 cursor-pointer items-center justify-center border-0 \
    border-l border-border bg-card px-3 font-mono text-[11px] font-bold text-foreground \
    hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const STATUS_OK: &str = "min-h-4 font-mono text-[11px] font-bold text-accent-foreground";
const STATUS_ERR: &str = "min-h-4 font-mono text-[11px] font-bold text-destructive";
const STATUS_MUTED: &str = "min-h-4 font-mono text-[11px] text-muted-foreground";

/// Validation lifecycle of a [`SecretField`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum SecretFieldStatus {
    /// No validation has run.
    #[default]
    Idle,
    /// The value was saved; the field remains masked.
    Saved,
    /// A connection or format check is in progress.
    Validating,
    /// The value passed validation.
    Valid,
    /// The value failed validation; the draft stays editable.
    Invalid,
}

/// Props for [`SecretField`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SecretFieldProps {
    /// Controlled secret value.
    pub value: Prop<Option<SharedString>>,
    /// Initial value when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Prefix label such as `API KEY` or `TOKEN`.
    pub label: Prop<Option<SharedString>>,
    /// Placeholder shown while empty.
    pub placeholder: Prop<Option<SharedString>>,
    /// Current validation state.
    #[prop(default)]
    pub status: Prop<SecretFieldStatus>,
    /// Concrete validation failure reason.
    pub error: Prop<Option<SharedString>>,
    /// Environment variable backing this secret. When set the field is
    /// read-only and displays only the variable name.
    pub env_var: Prop<Option<SharedString>>,
    /// Masks the visible characters.
    #[prop(default = true)]
    pub masked: Prop<bool>,
    /// Controlled reveal state.
    pub show_secret: Prop<Option<bool>>,
    /// Starts revealed when uncontrolled.
    #[prop(default)]
    pub default_revealed: Prop<bool>,
    /// Blocks editing, revealing and submission.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Keeps the value selectable but not editable.
    #[prop(default)]
    pub readonly: Prop<bool>,
    /// Focuses the field when it appears.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Show-reveal button copy.
    pub show_label: Prop<Option<SharedString>>,
    /// Hide-reveal button copy.
    pub hide_label: Prop<Option<SharedString>>,
    /// Spoken field label. Never include the secret value here.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`SecretField`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SecretFieldEvent {
    /// The secret text changed.
    #[args(value)]
    Change(SharedString),
    /// Return was pressed in the field.
    #[args(value)]
    Submit(SharedString),
    /// Reveal state changed.
    #[args(revealed)]
    RevealChange(bool),
    /// Focus entered the field.
    Focus,
    /// Focus left the field.
    Blur,
}

fn status_mark(status: SecretFieldStatus) -> (&'static str, &'static str) {
    match status {
        SecretFieldStatus::Idle => ("", STATUS_MUTED),
        SecretFieldStatus::Saved => ("[OK]", STATUS_OK),
        SecretFieldStatus::Validating => ("⠋", STATUS_MUTED),
        SecretFieldStatus::Valid => ("[OK]", STATUS_OK),
        SecretFieldStatus::Invalid => ("[ERR]", STATUS_ERR),
    }
}

/// A masked credential input with textual reveal control and validation state.
#[component]
pub fn SecretField(props: SecretFieldProps, cx: Scope<SecretFieldEvent>) -> impl IntoElement {
    let initial = props
        .value
        .get_untracked()
        .or_else(|| props.default_value.get_untracked())
        .unwrap_or_default();
    let draft = signal(initial);
    effect(move || {
        if let Some(value) = props.value.get() {
            untracked(|| draft.set(value));
        }
    });
    let own_revealed = signal(props.default_revealed.get_untracked());
    let revealed = computed(move || {
        props
            .show_secret
            .get()
            .unwrap_or_else(|| own_revealed.get())
    });
    let current = move || props.value.get().unwrap_or_else(|| draft.get());
    let env_source = move || props.env_var.get().filter(|value| !value.is_empty());

    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            let kind = props
                .label
                .get()
                .unwrap_or_else(|| SharedString::from("API KEY"));
            let env = env_source();
            Some(
                view()
                    .app_class(Some(SharedString::from(LABEL_LINE)))
                    .child(text(kind).app_class(Some(SharedString::from(LABEL))))
                    .child(dynamic(move || {
                        env_source().map(|name| {
                            text(format!("[ENV] {name}"))
                                .app_class(Some(SharedString::from(ENV_TAG)))
                                .into_element()
                        })
                    }))
                    .into_element(),
            )
        }))
        .child(dynamic(move || {
            let status = props.status.get();
            let error = props.error.get();
            let invalid = status == SecretFieldStatus::Invalid || error.is_some();
            let disabled = props.disabled.get();
            let env = env_source();
            let is_readonly = env.is_some() || env.is_none() && props.readonly.get();
            let masked = props.masked.get();
            let shown = revealed.get();
            let value = current();
            let has_value = !value.trim().is_empty();
            let env_name = env.clone();
            let kind = props
                .label
                .get()
                .unwrap_or_else(|| SharedString::from("API KEY"));
            let field_label = props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from(format!("{kind} secret")));
            let placeholder = if let Some(env) = env.clone() {
                format!("Read from {env}")
            } else {
                props
                    .placeholder
                    .get()
                    .map_or_else(String::new, |value| value.to_string())
            };
            let show_label = if shown {
                props
                    .hide_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Hide"))
            } else {
                props
                    .show_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Show"))
            };
            let initial_value = if env.is_some() {
                String::new()
            } else {
                value.to_string()
            };
            let terminal = !Dialect::current().has_pixel();
            let mut wrapper = view().app_class(move || {
                Some(cn([
                    if terminal { WRAPPER_TERMINAL } else { WRAPPER },
                    if disabled {
                        WRAPPER_OFF
                    } else if invalid {
                        WRAPPER_INVALID
                    } else {
                        ""
                    },
                ]))
            });
            let prefix_label = if env.is_some() {
                SharedString::from("[ENV]")
            } else {
                kind
            };
            wrapper =
                wrapper
                    .child(text(prefix_label).app_class(Some(SharedString::from(
                        if env.is_some() { PREFIX_ENV } else { PREFIX },
                    ))))
                    .child(
                        nsh_base::input()
                            .value(move || initial_value.clone())
                            .placeholder(move || placeholder.clone())
                            .masked(move || masked && !revealed.get() && !is_readonly)
                            .auto_fill(move || nsh_core::AutoFill::Password)
                            .auto_correct(false)
                            .auto_capitalize(AutoCapitalize::None)
                            .disabled(disabled)
                            .readonly(is_readonly)
                            .auto_focus(props.auto_focus)
                            .label(field_label.clone())
                            .optional_hint(Some(SharedString::from(
                                "Secret value; use the Show button to reveal it.",
                            )))
                            .accessibility_state(move || AccessibilityState {
                                disabled,
                                invalid,
                                ..AccessibilityState::default()
                            })
                            .app_class(Some(SharedString::from(FIELD)))
                            .on_change(move |value: &str| {
                                if untracked(|| props.disabled.get()) || is_readonly {
                                    return;
                                }
                                let value = SharedString::from(value.to_owned());
                                untracked(|| draft.set(value.clone()));
                                cx.emit(SecretFieldEvent::Change(value));
                            })
                            .on_submit(move |value: &str| {
                                if !untracked(|| props.disabled.get()) && !is_readonly {
                                    cx.emit(SecretFieldEvent::Submit(SharedString::from(
                                        value.to_owned(),
                                    )));
                                }
                            })
                            .on_focus(move || cx.emit(SecretFieldEvent::Focus))
                            .on_blur(move || cx.emit(SecretFieldEvent::Blur)),
                    );
            if masked && env_name.is_none() {
                let can_reveal = has_value && !disabled;
                wrapper = wrapper.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(show_label.clone())
                        .disabled(!can_reveal)
                        .focusable(can_reveal)
                        .accessibility_state(move || AccessibilityState {
                            pressed: Some(if revealed.get() {
                                Checked::True
                            } else {
                                Checked::False
                            }),
                            disabled: !can_reveal,
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(REVEAL)))
                        .on_press(move |_: &()| {
                            if !can_reveal || untracked(|| props.disabled.get()) {
                                return;
                            }
                            let next = !revealed.get_untracked();
                            if props.show_secret.get_untracked().is_none() {
                                untracked(|| own_revealed.set(next));
                            }
                            cx.emit(SecretFieldEvent::RevealChange(next));
                        })
                        .child(text(show_label)),
                );
            }
            wrapper.into_element()
        }))
        .child(dynamic(move || {
            let env = env_source();
            if let Some(env) = env {
                return Some(
                    text(format!("[ENV] Read-only from environment: {env}"))
                        .app_class(Some(SharedString::from(STATUS_OK)))
                        .into_element(),
                );
            }
            let status = props.status.get();
            let error = props.error.get();
            let message = match status {
                SecretFieldStatus::Idle => None,
                SecretFieldStatus::Saved => Some("Saved · value remains masked".to_owned()),
                SecretFieldStatus::Validating => Some("Validating credential".to_owned()),
                SecretFieldStatus::Valid => Some("Verified".to_owned()),
                SecretFieldStatus::Invalid => Some(
                    error
                        .as_deref()
                        .filter(|value| !value.trim().is_empty())
                        .unwrap_or("Credential was rejected")
                        .to_owned(),
                ),
            };
            if message.is_none() {
                if let Some(reason) = error {
                    return Some(
                        text(format!("[!] {reason}"))
                            .app_class(Some(SharedString::from(STATUS_ERR)))
                            .into_element(),
                    );
                }
                return None;
            }
            let message = message.unwrap_or_default();
            let (mark, class) = status_mark(status);
            let line = if mark.is_empty() {
                message
            } else {
                format!("{mark} {message}")
            };
            Some(
                text(line)
                    .role(AccessibilityRole::Status)
                    .accessibility_live_region(|| LiveRegion::Polite)
                    .app_class(Some(SharedString::from(class)))
                    .into_element(),
            )
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<SecretField>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_status_has_a_textual_mark() {
        assert_eq!(status_mark(SecretFieldStatus::Valid).0, "[OK]");
        assert_eq!(status_mark(SecretFieldStatus::Invalid).0, "[ERR]");
        assert_eq!(status_mark(SecretFieldStatus::Validating).0, "⠋");
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            LABEL_LINE,
            LABEL,
            ENV_TAG,
            WRAPPER,
            WRAPPER_TERMINAL,
            WRAPPER_INVALID,
            WRAPPER_OFF,
            PREFIX,
            PREFIX_ENV,
            FIELD,
            REVEAL,
            STATUS_OK,
            STATUS_ERR,
            STATUS_MUTED,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
