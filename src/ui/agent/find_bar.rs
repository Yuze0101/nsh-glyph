//! An inline transcript find bar with case, regex, navigation and error states.

use nsh_core::prelude::*;
use nsh_core::{Checked, LiveRegion};

use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "flex w-full min-w-0 flex-col border-b border-border bg-background \
    font-mono text-foreground";
const ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 py-2";
const INPUT_WRAP: &str = "flex min-w-[180px] flex-1 flex-row items-center";
const INPUT: &str = "h-8 w-full min-w-0 border border-input bg-card px-2 font-mono text-[13px] \
    text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-primary focus-visible:ring-2 focus-visible:ring-ring";
const INPUT_BAD: &str = "h-8 w-full min-w-0 border border-destructive bg-card px-2 font-mono \
    text-[13px] text-foreground outline-none placeholder:text-muted-foreground \
    focus-visible:border-destructive focus-visible:ring-2 focus-visible:ring-destructive";
const COUNT: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const COUNT_BAD: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums \
    text-destructive";
const ICON_ACTION: &str = "flex size-8 shrink-0 cursor-pointer items-center justify-center \
    border border-border bg-card text-foreground hover:border-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:border-border disabled:bg-muted disabled:text-muted-foreground";
const TOGGLE: &str = "flex h-8 min-w-8 shrink-0 cursor-pointer items-center justify-center \
    border border-input bg-card px-1 font-mono text-[11px] font-bold text-foreground \
    hover:border-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const TOGGLE_ON: &str = "flex h-8 min-w-8 shrink-0 cursor-pointer items-center justify-center \
    border border-foreground bg-foreground px-1 font-mono text-[11px] font-bold text-background \
    hover:border-primary hover:bg-primary hover:text-primary-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const ERROR_ROW: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 px-3 pb-2 \
    font-mono text-[11px] text-destructive";
const SUGGESTION: &str = "px-3 pb-2 font-mono text-[11px] text-muted-foreground";

/// Props for [`FindBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct FindBarProps {
    /// Controlled query.
    pub query: Prop<Option<SharedString>>,
    /// Total matches; `None` hides the counter.
    pub match_count: Prop<Option<u32>>,
    /// One-based current match index.
    pub current_index: Prop<Option<u32>>,
    /// Case-sensitive matching is on.
    #[prop(default)]
    pub case_sensitive: Prop<bool>,
    /// Regular-expression matching is on.
    #[prop(default)]
    pub regex: Prop<bool>,
    /// Invalid-pattern reason.
    pub error: Prop<Option<SharedString>>,
    /// Closest suggestion when nothing matched.
    pub suggestion: Prop<Option<SharedString>>,
}

/// Events emitted by [`FindBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FindBarEvent {
    /// The query changed.
    #[args(query)]
    QueryChange(SharedString),
    /// Move to the next match.
    Next,
    /// Move to the previous match.
    Prev,
    /// Close the find bar and restore the transcript scroll.
    Close,
    /// Case-sensitivity or regex mode changed.
    #[args(case_sensitive, regex)]
    OptionsChange(bool, bool),
}

/// A single-line transcript find bar with keyboard `n`/`p` and Escape close.
#[component]
pub fn FindBar(props: FindBarProps, cx: Scope<FindBarEvent>) -> impl IntoElement {
    let own_query = signal(None::<SharedString>);
    let input_ref = element_ref();
    let input_focused = signal(false);
    let current_query = move || {
        props
            .query
            .get()
            .or_else(|| own_query.get())
            .unwrap_or_default()
    };
    let reset = move || {
        untracked(|| own_query.set(Some(SharedString::default())));
        cx.emit(FindBarEvent::QueryChange(SharedString::default()));
    };
    let count_now = move || props.match_count.get().unwrap_or(0);
    view()
        .role(AccessibilityRole::Group)
        .label("Find in transcript")
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing {
                return;
            }
            if event.key.as_str() == "Escape" && !input_focused.get() {
                cx.emit(FindBarEvent::Close);
            } else if !input_focused.get() && event.key.as_str() == "n" {
                cx.emit(FindBarEvent::Next);
            } else if !input_focused.get() && event.key.as_str() == "p" {
                cx.emit(FindBarEvent::Prev);
            }
        })
        .child(dynamic(move || {
            let query = current_query();
            let count = props.match_count.get();
            let error = props.error.get();
            let case_sensitive = props.case_sensitive.get();
            let regex = props.regex.get();
            let no_matches = count == Some(0);
            let (counter_text, counter_spoken, counter_class) = match count {
                Some(0) => (
                    SharedString::from("0/0"),
                    SharedString::from("No matches"),
                    COUNT_BAD,
                ),
                Some(count) => {
                    let current = props.current_index.get().unwrap_or(1).clamp(1, count);
                    (
                        SharedString::from(format!("{current} / {count}")),
                        SharedString::from(format!("Match {current} of {count}")),
                        COUNT,
                    )
                }
                None => (
                    SharedString::from(""),
                    SharedString::from("No match count"),
                    COUNT,
                ),
            };
            let mut row = view().app_class(Some(SharedString::from(ROW)));
            row = row.child(
                view()
                    .app_class(Some(SharedString::from(INPUT_WRAP)))
                    .child(
                        nsh_base::input()
                            .element_ref(&input_ref)
                            .value(move || {
                                props
                                    .query
                                    .get()
                                    .or_else(|| own_query.get())
                                    .unwrap_or_default()
                                    .to_string()
                            })
                            .placeholder(move || "Find in transcript...".to_owned())
                            .label(SharedString::from("Find in transcript"))
                            .app_class(Some(SharedString::from(if error.is_some() {
                                INPUT_BAD
                            } else {
                                INPUT
                            })))
                            .on_change(move |value: &str| {
                                let value = SharedString::from(value.to_owned());
                                if props.query.get_untracked().is_none() {
                                    untracked(|| own_query.set(Some(value.clone())));
                                }
                                cx.emit(FindBarEvent::QueryChange(value));
                            })
                            .on_submit(move |_: &str| cx.emit(FindBarEvent::Next))
                            .on_key_press(move |key: &str| {
                                if key == "Escape" {
                                    cx.emit(FindBarEvent::Close);
                                }
                            })
                            .on_focus(move || untracked(|| input_focused.set(true)))
                            .on_blur(move || untracked(|| input_focused.set(false))),
                    ),
            );
            if count.is_some() {
                row = row.child(
                    text(counter_text)
                        .role(AccessibilityRole::Status)
                        .label(counter_spoken)
                        .accessibility_live_region(|| LiveRegion::Polite)
                        .app_class(Some(SharedString::from(counter_class))),
                );
            }
            let disabled = count_now() == 0;
            row = row
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Previous match")
                        .disabled(disabled)
                        .focusable(!disabled)
                        .app_class(Some(SharedString::from(ICON_ACTION)))
                        .on_press(move |_: &()| {
                            if !untracked(|| count_now() == 0) {
                                cx.emit(FindBarEvent::Prev);
                            }
                        })
                        .child(pixel_icon_inline(
                            "arrow-up",
                            PixelIconSize::Xs,
                            PixelIconTone::Inherit,
                        )),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Next match")
                        .disabled(disabled)
                        .focusable(!disabled)
                        .app_class(Some(SharedString::from(ICON_ACTION)))
                        .on_press(move |_: &()| {
                            if !untracked(|| count_now() == 0) {
                                cx.emit(FindBarEvent::Next);
                            }
                        })
                        .child(pixel_icon_inline(
                            "arrow-down",
                            PixelIconSize::Xs,
                            PixelIconTone::Inherit,
                        )),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Match case")
                        .focusable(true)
                        .accessibility_state(move || AccessibilityState {
                            pressed: Some(if case_sensitive {
                                Checked::True
                            } else {
                                Checked::False
                            }),
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(if case_sensitive {
                            TOGGLE_ON
                        } else {
                            TOGGLE
                        })))
                        .on_press(move |_: &()| {
                            cx.emit(FindBarEvent::OptionsChange(!case_sensitive, regex))
                        })
                        .child(text("Aa")),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Regular expression")
                        .focusable(true)
                        .accessibility_state(move || AccessibilityState {
                            pressed: Some(if regex { Checked::True } else { Checked::False }),
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(if regex {
                            TOGGLE_ON
                        } else {
                            TOGGLE
                        })))
                        .on_press(move |_: &()| {
                            cx.emit(FindBarEvent::OptionsChange(case_sensitive, !regex))
                        })
                        .child(text(".*")),
                )
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label("Close find bar")
                        .focusable(true)
                        .app_class(Some(SharedString::from(ICON_ACTION)))
                        .on_press(move |_: &()| cx.emit(FindBarEvent::Close))
                        .child(pixel_icon_inline(
                            "close",
                            PixelIconSize::Xs,
                            PixelIconTone::Muted,
                        )),
                );
            let mut root = view().flex_col().child(row);
            if let Some(error) = error {
                let reset_for_error = reset;
                root = root.child(
                    view()
                        .app_class(Some(SharedString::from(ERROR_ROW)))
                        .child(text(format!("[!] {error}")))
                        .child(
                            button()
                                .label(Some(SharedString::from("Reset")))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_press(reset_for_error),
                        ),
                );
            } else if no_matches && let Some(suggestion) = props.suggestion.get() {
                root = root.child(
                    text(format!("Closest match: {suggestion}"))
                        .app_class(Some(SharedString::from(SUGGESTION))),
                );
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
    registry.register::<FindBar>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            ROW,
            INPUT_WRAP,
            INPUT,
            INPUT_BAD,
            COUNT,
            COUNT_BAD,
            ICON_ACTION,
            TOGGLE,
            TOGGLE_ON,
            ERROR_ROW,
            SUGGESTION,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
