//! A connection recovery bar with attempt count, recovery state and collapse.

use std::time::Duration;

use nsh_core::LiveRegion;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::foundation::motion::{FRAME_INTERVAL, motion_active};

const ROOT: &str = "flex w-full flex-row flex-wrap items-center gap-2 rounded-none \
    border-l-2 border-l-primary bg-card px-3 py-2 font-mono text-[13px] text-foreground";
const COMPACT: &str = "py-1";
const RECOVERED: &str = "border-primary";
const DOT: &str = "shrink-0 font-mono text-[13px] font-bold text-muted-foreground";
const PRIMARY: &str = "shrink-0 font-mono text-[13px] font-bold text-accent-foreground";
const ERROR: &str = "shrink-0 font-mono text-[13px] font-bold text-destructive";
const MESSAGE: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-foreground";
const NOTE: &str = "min-w-0 font-mono text-[13px] text-muted-foreground";
const ACTIONS: &str = "ml-auto flex shrink-0 flex-row flex-wrap items-center gap-2";
const TOGGLE: &str = "cursor-pointer font-mono text-[11px] font-bold text-muted-foreground \
    hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

const BRAILLE_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// The connection state shown by a [`ReconnectBar`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ReconnectState {
    /// The connection dropped.
    #[default]
    Disconnected,
    /// A reconnect attempt is running.
    Reconnecting,
    /// The connection is back.
    Recovered,
    /// Reconnection stopped without recovering.
    Abandoned,
}

/// Props for [`ReconnectBar`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ReconnectBarProps {
    /// Current connection state.
    #[prop(default)]
    pub state: Prop<ReconnectState>,
    /// Current attempt number, starting at 1.
    #[prop(default)]
    pub attempt: Prop<u32>,
    /// Maximum attempts before giving up.
    pub max_attempts: Prop<Option<u32>>,
    /// What the user should expect while the session continues or stops.
    pub message: Prop<Option<SharedString>>,
    /// Controlled collapsed state.
    pub collapsed: Prop<Option<bool>>,
    /// Enables the stepped reconnect frame and the recovered auto-collapse.
    #[prop(default = true)]
    pub animated: Prop<bool>,
    /// Shows the dismiss control.
    #[prop(default)]
    pub dismissible: Prop<bool>,
    /// Spoken label when the visible text is not enough.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ReconnectBar`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReconnectBarEvent {
    /// The user asked to retry the connection.
    Retry,
    /// The user stopped automatic reconnection.
    Cancel,
    /// The bar collapsed or expanded.
    #[args(collapsed)]
    CollapseChange(bool),
    /// The user dismissed the bar.
    Dismiss,
}

/// The visible status line for a reconnect state.
pub fn status_text(state: ReconnectState, attempt: u32, max_attempts: Option<u32>) -> String {
    match state {
        ReconnectState::Disconnected => "Disconnected".to_string(),
        ReconnectState::Reconnecting => match max_attempts {
            Some(max) => format!("Reconnecting {}/{}", attempt.max(1), max),
            None => format!("Reconnecting {}", attempt.max(1)),
        },
        ReconnectState::Recovered => "[OK] Recovered".to_string(),
        ReconnectState::Abandoned => "Reconnect stopped".to_string(),
    }
}

fn default_message(state: ReconnectState) -> &'static str {
    match state {
        ReconnectState::Disconnected => "Connection lost. Retry when ready.",
        ReconnectState::Reconnecting => "Trying to reach the host again.",
        ReconnectState::Recovered => "Current turn continues.",
        ReconnectState::Abandoned => "Automatic reconnection stopped.",
    }
}

fn has_retry(state: ReconnectState) -> bool {
    matches!(
        state,
        ReconnectState::Disconnected | ReconnectState::Abandoned
    )
}

fn has_cancel(state: ReconnectState) -> bool {
    state == ReconnectState::Reconnecting
}

/// A single-row reconnect bar built on text marks and native buttons.
#[component]
pub fn ReconnectBar(props: ReconnectBarProps, cx: Scope<ReconnectBarEvent>) -> impl IntoElement {
    let phase = signal(0usize);
    let own_collapsed = signal(false);
    let collapsed = computed(move || props.collapsed.get().unwrap_or_else(|| own_collapsed.get()));

    effect(move || {
        let state = props.state.get();
        let live = state == ReconnectState::Reconnecting;
        if !motion_active(live && props.animated.get()) {
            untracked(|| phase.set(0));
        } else {
            let task = set_interval(FRAME_INTERVAL, move || {
                untracked(|| phase.update(|value| *value = value.wrapping_add(1)));
            });
            cleanup(move || task.cancel());
        }
        if state == ReconnectState::Recovered
            && props.animated.get()
            && motion_active(true)
            && props.collapsed.get().is_none()
        {
            let task = set_timeout(Duration::from_millis(2000), move || {
                if props.state.get_untracked() == ReconnectState::Recovered
                    && !own_collapsed.get_untracked()
                {
                    untracked(|| own_collapsed.set(true));
                    cx.emit(ReconnectBarEvent::CollapseChange(true));
                }
            });
            cleanup(move || task.cancel());
        }
    });

    view()
        .role(AccessibilityRole::Status)
        .app_class(move || {
            let state = props.state.get();
            let compact = collapsed.get();
            Some(cn([
                ROOT,
                if compact { COMPACT } else { "" },
                if state == ReconnectState::Recovered {
                    RECOVERED
                } else {
                    ""
                },
            ]))
        })
        .accessibility_live_region(|| LiveRegion::Polite)
        .optional_label(props.accessibility_label)
        .child(dynamic(move || {
            let state = props.state.get();
            let attempt = props.attempt.get();
            let max_attempts = props.max_attempts.get();
            let compact = collapsed.get();
            let message = props
                .message
                .get()
                .unwrap_or_else(|| SharedString::from(default_message(state)));
            let status = status_text(state, attempt, max_attempts);
            let glyph = match state {
                ReconnectState::Disconnected => Some(("○", DOT)),
                ReconnectState::Reconnecting => {
                    if motion_active(props.animated.get()) {
                        Some((BRAILLE_FRAMES[phase.get() % BRAILLE_FRAMES.len()], DOT))
                    } else {
                        Some(("▸", DOT))
                    }
                }
                ReconnectState::Recovered => None,
                ReconnectState::Abandoned => Some(("×", ERROR)),
            };
            let status_class = if state == ReconnectState::Recovered {
                PRIMARY
            } else {
                MESSAGE
            };
            let mut row = view().flex_row().flex_wrap().items_center().gap_2();
            if let Some((glyph, glyph_class)) = glyph {
                row = row.child(
                    view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(glyph_class)))
                        .child(text(glyph)),
                );
            }
            row = row.child(text(status).app_class(Some(SharedString::from(status_class))));
            if !compact {
                row = row.child(text(message).app_class(Some(SharedString::from(NOTE))));
            }
            let mut actions = view().app_class(Some(SharedString::from(ACTIONS)));
            if !compact && has_retry(state) {
                actions = actions.child(
                    button()
                        .label("Retry")
                        .size(ButtonSize::Xs)
                        .variant(ButtonVariant::Default)
                        .on_press(move || cx.emit(ReconnectBarEvent::Retry)),
                );
            }
            if !compact && has_cancel(state) {
                actions = actions.child(
                    button()
                        .label("Cancel")
                        .size(ButtonSize::Xs)
                        .variant(ButtonVariant::Outline)
                        .on_press(move || cx.emit(ReconnectBarEvent::Cancel)),
                );
            }
            if !compact && props.dismissible.get() {
                actions = actions.child(
                    button()
                        .label("Dismiss")
                        .size(ButtonSize::Xs)
                        .variant(ButtonVariant::Ghost)
                        .on_press(move || cx.emit(ReconnectBarEvent::Dismiss)),
                );
            }
            if props.collapsed.get().is_none() || state == ReconnectState::Recovered {
                let toggle_own = own_collapsed;
                actions = actions.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(if compact {
                            "Expand connection status"
                        } else {
                            "Collapse connection status"
                        })
                        .cursor_pointer()
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(!collapsed.get()),
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(TOGGLE)))
                        .on_press(move || {
                            let next = !collapsed.get_untracked();
                            if props.collapsed.get_untracked().is_none() {
                                toggle_own.set(next);
                            }
                            cx.emit(ReconnectBarEvent::CollapseChange(next));
                        })
                        .child(text(if compact { "Expand" } else { "Collapse" })),
                );
            }
            row.child(actions).into_element()
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ReconnectBar>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_text_counts_attempts_explicitly() {
        assert_eq!(
            status_text(ReconnectState::Disconnected, 0, None),
            "Disconnected"
        );
        assert_eq!(
            status_text(ReconnectState::Reconnecting, 2, Some(5)),
            "Reconnecting 2/5"
        );
        assert_eq!(
            status_text(ReconnectState::Reconnecting, 0, None),
            "Reconnecting 1"
        );
        assert_eq!(
            status_text(ReconnectState::Recovered, 2, Some(5)),
            "[OK] Recovered"
        );
        assert_eq!(
            status_text(ReconnectState::Abandoned, 5, Some(5)),
            "Reconnect stopped"
        );
    }

    #[test]
    fn only_disconnected_and_abandoned_offer_retry() {
        assert!(has_retry(ReconnectState::Disconnected));
        assert!(has_retry(ReconnectState::Abandoned));
        assert!(!has_retry(ReconnectState::Reconnecting));
        assert!(!has_retry(ReconnectState::Recovered));
        assert!(has_cancel(ReconnectState::Reconnecting));
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT, COMPACT, RECOVERED, DOT, PRIMARY, ERROR, MESSAGE, NOTE, ACTIONS, TOGGLE,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
