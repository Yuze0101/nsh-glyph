//! A human-first error state with redacted details, receipt copy and safe retry.

use std::time::Duration;

use nsh_core::LiveRegion;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::document::code_text::code_text;

const ROOT: &str = "flex w-full min-w-0 flex-col rounded-none border-l-2 bg-card font-mono \
    text-foreground";
const ROOT_DANGER: &str = "border-l-destructive";
const ROOT_ACCENT: &str = "border-l-primary";
const HEADER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-2";
const CODE: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums";
const BODY: &str = "flex min-w-0 flex-col gap-2 p-3";
const MESSAGE: &str = "font-mono text-[13px] leading-relaxed text-foreground";
const DETAIL_TOGGLE: &str = "w-fit cursor-pointer border-0 bg-transparent p-0 font-mono \
    text-[11px] font-bold text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const DETAILS: &str = "min-w-0 bg-background px-2 py-1.5";
const COUNTDOWN: &str = "font-mono text-[11px] tabular-nums text-accent-foreground";
const RECOVERED: &str = "flex min-h-7 w-full min-w-0 flex-row items-center gap-2 \
    bg-card px-3 py-1.5 font-mono text-[13px] text-accent-foreground";
const RECOVERED_NOTE: &str = "min-w-0 truncate text-muted-foreground";
const ACTIONS: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-2";
const RECEIPT: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const HINT: &str = "font-mono text-[11px] text-muted-foreground";

/// High-level category of an [`ErrorState`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ErrorTone {
    /// A connection or network failure.
    #[default]
    Network,
    /// A rate limit with an optional retry countdown.
    RateLimit,
    /// A server-side failure.
    Server,
    /// Response parsing or format failure.
    Parse,
    /// Authentication or credential failure.
    Auth,
}

impl ErrorTone {
    fn word(self) -> &'static str {
        match self {
            ErrorTone::Network => "NETWORK",
            ErrorTone::RateLimit => "RATE LIMIT",
            ErrorTone::Server => "SERVER",
            ErrorTone::Parse => "PARSE",
            ErrorTone::Auth => "AUTH",
        }
    }

    fn destructive(self) -> bool {
        matches!(self, ErrorTone::Parse | ErrorTone::Auth | ErrorTone::Server)
    }
}

/// Props for [`ErrorState`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ErrorStateProps {
    /// Stable error code shown in monospace.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// Error category.
    #[prop(default)]
    pub tone: Prop<ErrorTone>,
    /// One plain-language sentence explaining what happened.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// Raw response, stack or diagnostic output.
    pub details: Prop<Option<SharedString>>,
    /// Controlled details expansion.
    pub details_open: Prop<Option<bool>>,
    /// Starts with details expanded when uncontrolled.
    #[prop(default)]
    pub default_details_open: Prop<bool>,
    /// A retry is already in flight.
    #[prop(default)]
    pub retrying: Prop<bool>,
    /// Countdown before retry is allowed.
    pub retry_after_ms: Prop<Option<f64>>,
    /// A retry cooldown label; `Retry in {seconds}s` by default.
    pub countdown_label: Prop<Option<SharedString>>,
    /// When set, the error collapsed to a recovered confirmation line.
    pub recovered: Prop<Option<SharedString>>,
    /// Blocks all actions.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Retry action copy; set to `null` to hide.
    pub retry_label: Prop<Option<SharedString>>,
    /// Switch-model action copy; shown when set.
    pub switch_label: Prop<Option<SharedString>>,
    /// Copy-details action copy; set to `null` to hide.
    pub copy_label: Prop<Option<SharedString>>,
    /// Copy receipt copy.
    pub copied_label: Prop<Option<SharedString>>,
    /// Edit-last-prompt action copy; shown when set.
    pub edit_label: Prop<Option<SharedString>>,
    /// Spoken name for the error.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ErrorState`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ErrorStateEvent {
    /// Retry was requested once.
    Retry,
    /// Switching models was requested.
    SwitchModel,
    /// Sanitized details were copied and placed on the clipboard.
    Copy,
    /// Editing the last prompt was requested.
    Edit,
    /// Details expanded or collapsed.
    #[args(open)]
    DetailsChange(bool),
}

fn marker_at(text: &str, marker: &str) -> Option<usize> {
    text.find(marker)
}

fn is_secret_delimiter(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '"' | '\'' | ',' | ';' | '&' | ')' | ']' | '}')
}

/// Redacts common token forms before any diagnostic text is rendered or copied.
pub fn redact_secrets(input: &str) -> String {
    const PREFIXES: [&str; 8] = [
        "Bearer ",
        "sk-",
        "sk_",
        "ghp_",
        "gho_",
        "github_pat_",
        "xoxb-",
        "AKIA",
    ];
    let mut out = String::with_capacity(input.len());
    let mut remaining = input;
    loop {
        let mut next: Option<(usize, usize)> = None;
        for prefix in PREFIXES {
            if let Some(at) = marker_at(remaining, prefix) {
                let start = at + prefix.len();
                if next.is_none_or(|(best, _)| at < best) {
                    next = Some((at, start));
                }
            }
        }
        let Some((_at, secret_start)) = next else {
            out.push_str(remaining);
            break;
        };
        out.push_str(&remaining[..secret_start]);
        let tail = &remaining[secret_start..];
        let end = tail
            .char_indices()
            .find_map(|(index, ch)| is_secret_delimiter(ch).then_some(index))
            .unwrap_or(tail.len());
        if end > 0 {
            out.push_str("[REDACTED]");
        }
        remaining = &tail[end..];
    }
    redact_key_values(&out)
}

fn redact_key_values(input: &str) -> String {
    const KEYS: [&str; 7] = [
        "token=",
        "token:",
        "api_key=",
        "api_key:",
        "apikey=",
        "password=",
        "secret=",
    ];
    let lower = input.to_lowercase();
    let mut cuts: Vec<(usize, usize)> = Vec::new();
    for needle in KEYS {
        let mut from = 0;
        while let Some(relative) = lower[from..].find(needle) {
            let at = from + relative;
            let value_start = at + needle.len();
            let tail = &input[value_start..];
            let trimmed = tail.len() - tail.trim_start_matches([' ', '"', '\'']).len();
            let start = value_start + trimmed;
            let after = &input[start..];
            let len = after
                .char_indices()
                .find_map(|(index, ch)| is_secret_delimiter(ch).then_some(index))
                .unwrap_or(after.len());
            if len > 0 {
                cuts.push((start, start + len));
            }
            from = value_start;
            if from >= lower.len() {
                break;
            }
        }
    }
    if cuts.is_empty() {
        return input.to_owned();
    }
    cuts.sort_unstable();
    let mut out = String::with_capacity(input.len());
    let mut cursor = 0;
    for (start, end) in cuts {
        if start < cursor {
            continue;
        }
        out.push_str(&input[cursor..start]);
        out.push_str("[REDACTED]");
        cursor = end;
    }
    out.push_str(&input[cursor..]);
    out
}

/// A readable error state with collapsible sanitized details and a guarded retry.
#[component]
pub fn ErrorState(props: ErrorStateProps, cx: Scope<ErrorStateEvent>) -> impl IntoElement {
    let initial_open = props.default_details_open.get_untracked();
    let own_open = signal(initial_open);
    let open = computed(move || props.details_open.get().unwrap_or_else(|| own_open.get()));
    let initial_countdown = props.retry_after_ms.get_untracked().unwrap_or(0.0).max(0.0);
    let countdown = signal(initial_countdown);
    let copied = signal(false);
    let retry_pending = signal(false);

    effect(move || {
        if !retry_pending.get() {
            return;
        }
        let task = set_timeout(Duration::from_millis(300), move || {
            untracked(|| retry_pending.set(false));
        });
        cleanup(move || task.cancel());
    });

    effect(move || {
        let remaining = props.retry_after_ms.get().unwrap_or(0.0).max(0.0);
        untracked(|| countdown.set(remaining));
        if remaining <= 0.0 {
            return;
        }
        let task = set_interval(Duration::from_millis(1000), move || {
            untracked(|| {
                countdown.update(|value| {
                    *value = (*value - 1000.0).max(0.0);
                });
            });
        });
        cleanup(move || task.cancel());
    });
    effect(move || {
        if !copied.get() {
            return;
        }
        let task = set_timeout(Duration::from_millis(2000), move || {
            untracked(|| copied.set(false));
        });
        cleanup(move || task.cancel());
    });

    view()
        .role(AccessibilityRole::Alert)
        .optional_label(props.accessibility_label)
        .accessibility_live_region(|| LiveRegion::Assertive)
        .app_class(move || {
            props
                .recovered
                .get()
                .is_some()
                .then(|| SharedString::from(RECOVERED))
        })
        .child(dynamic(move || {
            if let Some(recovered) = props.recovered.get() {
                return Some(
                    view()
                        .flex_row()
                        .min_w_0()
                        .items_center()
                        .gap_1()
                        .child(
                            text("[OK] Recovered")
                                .app_class(Some(SharedString::from("text-accent-foreground"))),
                        )
                        .child(
                            text(format!("· {recovered}"))
                                .app_class(Some(SharedString::from(RECOVERED_NOTE))),
                        )
                        .into_element(),
                );
            }
            let tone = props.tone.get();
            let code = props.code.get();
            let code_line = if code.is_empty() {
                format!("[ERR] {}", tone.word())
            } else {
                format!("[ERR] {code} · {}", tone.word())
            };
            let header_class = if tone.destructive() {
                cn([CODE, "text-destructive"])
            } else {
                cn([CODE, "text-accent-foreground"])
            };
            let mut root = view()
                .app_class(Some(cn([
                    ROOT,
                    if tone.destructive() {
                        ROOT_DANGER
                    } else {
                        ROOT_ACCENT
                    },
                ])))
                .child(
                    view()
                        .app_class(Some(SharedString::from(HEADER)))
                        .child(text(code_line).app_class(Some(header_class)))
                        .child(
                            view().flex_1().min_w_0().child(
                                text(redact_secrets(props.message.get().as_str()))
                                    .app_class(Some(SharedString::from(MESSAGE))),
                            ),
                        ),
                );
            if let Some(details) = props.details.get() {
                let clean = redact_secrets(details.as_str());
                let open_now = open.get();
                let mut body = view().app_class(Some(SharedString::from(BODY))).child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(if open_now {
                            "Hide error details"
                        } else {
                            "Show error details"
                        })
                        .focusable(!props.disabled.get())
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(open.get()),
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(DETAIL_TOGGLE)))
                        .on_press(move |_: &()| {
                            if untracked(|| props.disabled.get()) {
                                return;
                            }
                            let next = !open.get_untracked();
                            if props.details_open.get_untracked().is_none() {
                                untracked(|| own_open.set(next));
                            }
                            cx.emit(ErrorStateEvent::DetailsChange(next));
                        })
                        .child(text(if open_now {
                            "▾ Hide details"
                        } else {
                            "▸ Show details"
                        })),
                );
                if open_now {
                    body = body.child(
                        view().app_class(Some(SharedString::from(DETAILS))).child(
                            code_text()
                                .text(Some(SharedString::from(clean)))
                                .accessibility_label(Some(SharedString::from(
                                    "Sanitized error details",
                                ))),
                        ),
                    );
                }
                root = root.child(body);
            }
            let mut actions = view().app_class(Some(SharedString::from(ACTIONS)));
            let mut has_actions = false;
            let retrying = props.retrying.get() || retry_pending.get();
            let remaining = countdown.get();
            let waiting = remaining > 0.0;
            let disabled = props.disabled.get();
            if let Some(label) = props.retry_label.get() {
                let retry_disabled = disabled || retrying || waiting;
                has_actions = true;
                actions = actions.child(
                    button()
                        .label(Some(label))
                        .variant(ButtonVariant::Default)
                        .size(ButtonSize::Xs)
                        .loading(retrying)
                        .disabled(retry_disabled)
                        .on_press(move || {
                            if retry_disabled
                                || untracked(|| props.retrying.get())
                                || untracked(|| retry_pending.get())
                            {
                                return;
                            }
                            untracked(|| retry_pending.set(true));
                            cx.emit(ErrorStateEvent::Retry);
                        }),
                );
            }
            if let Some(label) = props.switch_label.get() {
                has_actions = true;
                actions = actions.child(
                    button()
                        .label(Some(label))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .disabled(disabled || retrying)
                        .on_press(move || cx.emit(ErrorStateEvent::SwitchModel)),
                );
            }
            if let Some(label) = props.edit_label.get() {
                has_actions = true;
                actions = actions.child(
                    button()
                        .label(Some(label))
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Xs)
                        .disabled(disabled || retrying)
                        .on_press(move || cx.emit(ErrorStateEvent::Edit)),
                );
            }
            if let Some(label) = props.copy_label.get() {
                has_actions = true;
                let copied_now = copied.get();
                let copy_label = if copied_now {
                    props
                        .copied_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("✓ Copied"))
                } else {
                    label
                };
                actions = actions.child(
                    button()
                        .label(Some(copy_label))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .disabled(disabled)
                        .on_press(move |_: &()| {
                            if untracked(|| props.disabled.get()) {
                                return;
                            }
                            let diagnostic = props
                                .details
                                .get_untracked()
                                .map(|value| redact_secrets(value.as_str()))
                                .unwrap_or_else(|| {
                                    redact_secrets(props.message.get_untracked().as_str())
                                });
                            drop(set_clipboard_text(diagnostic));
                            untracked(|| copied.set(true));
                            cx.emit(ErrorStateEvent::Copy);
                        }),
                );
                if copied_now {
                    actions = actions.child(
                        text("Receipt · copied sanitized")
                            .app_class(Some(SharedString::from(RECEIPT))),
                    );
                }
            }
            if waiting {
                let seconds = (remaining / 1000.0).ceil() as u32;
                let label = props
                    .countdown_label
                    .get()
                    .unwrap_or_else(|| SharedString::from(format!("Retry in {seconds}s")));
                actions = actions.child(text(label).app_class(Some(SharedString::from(COUNTDOWN))));
                has_actions = true;
            } else if retrying {
                actions =
                    actions.child(text("Retrying…").app_class(Some(SharedString::from(HINT))));
                has_actions = true;
            }
            if has_actions {
                root = root.child(actions);
            }
            Some(root.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ErrorState>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_tokens_are_redacted() {
        let raw = "Authorization: Bearer sk-live-12345 failed; token=abc123&x=1";
        let clean = redact_secrets(raw);
        assert!(!clean.contains("sk-live-12345"));
        assert!(!clean.contains("abc123"));
        assert!(clean.contains("[REDACTED]"));
    }

    #[test]
    fn github_and_aws_tokens_are_redacted() {
        let clean = redact_secrets("ghp_abcdef123456 and AKIAIOSFODNN7EXAMPLE");
        assert!(!clean.contains("abcdef123456"));
        assert!(!clean.contains("AKIAIOSFODNN7EXAMPLE"));
        assert_eq!(clean.matches("[REDACTED]").count(), 2);
    }

    #[test]
    fn ordinary_text_is_unchanged() {
        assert_eq!(
            redact_secrets("Request timed out after 30s"),
            "Request timed out after 30s"
        );
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            ROOT_DANGER,
            ROOT_ACCENT,
            HEADER,
            CODE,
            BODY,
            MESSAGE,
            DETAIL_TOGGLE,
            DETAILS,
            COUNTDOWN,
            RECOVERED,
            RECOVERED_NOTE,
            ACTIONS,
            RECEIPT,
            HINT,
            "text-destructive",
            "text-accent-foreground",
            RECOVERED,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
