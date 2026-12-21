//! A stepped activity label: Braille frame, shade wave and a settled result mark.

use nsh_core::LiveRegion;
use nsh_core::prelude::*;

use crate::ui::foundation::motion::{FRAME_INTERVAL, motion_active};

const ROOT: &str =
    "inline-flex min-w-0 flex-row items-center gap-2 font-mono text-[13px] text-foreground";
const GLYPH: &str = "shrink-0 font-mono text-[13px] font-bold text-foreground";
const GLYPH_SUCCESS: &str = "shrink-0 font-mono text-[13px] font-bold text-accent-foreground";
const GLYPH_ERROR: &str = "shrink-0 font-mono text-[13px] font-bold text-destructive";
const GLYPH_MUTED: &str = "shrink-0 font-mono text-[13px] font-bold text-muted-foreground";
const SHADE: &str = "shrink-0 font-mono text-[13px] text-muted-foreground";
const LABEL: &str = "min-w-0 shrink truncate font-mono text-[13px] text-foreground";
const LABEL_BOLD: &str = "min-w-0 shrink truncate font-mono text-[13px] font-bold text-foreground";
const LABEL_ERROR: &str =
    "min-w-0 shrink truncate font-mono text-[13px] font-bold text-destructive";
const COUNT: &str = "ml-auto shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";

const BRAILLE_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const SHADE_FRAMES: [&str; 6] = ["░░░", "▒░░", "▓▒░", "█▓▒", "░█▓", "░░█"];

/// The lifecycle state of a [`ShimmerLabel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ShimmerState {
    /// Work is running.
    #[default]
    Running,
    /// Work succeeded.
    Success,
    /// Work failed.
    Failed,
    /// Work was cancelled.
    Cancelled,
}

/// Props for [`ShimmerLabel`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ShimmerLabelProps {
    /// Visible activity text.
    pub label: Prop<SharedString>,
    /// Running, success, failure or cancellation.
    #[prop(default)]
    pub state: Prop<ShimmerState>,
    /// Optional trailing counter (`3/7`).
    pub count: Prop<Option<SharedString>>,
    /// Slows the stepped frames for long-running work.
    #[prop(default)]
    pub slowed: Prop<bool>,
    /// Enables the stepped frames; reduced motion freezes them.
    #[prop(default = true)]
    pub animated: Prop<bool>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

fn glyph(state: ShimmerState) -> &'static str {
    match state {
        ShimmerState::Running => "⠋",
        ShimmerState::Success => "[OK]",
        ShimmerState::Failed => "[ERR]",
        ShimmerState::Cancelled => "[-]",
    }
}

fn glyph_class(state: ShimmerState) -> &'static str {
    match state {
        ShimmerState::Running => GLYPH,
        ShimmerState::Success => GLYPH_SUCCESS,
        ShimmerState::Failed => GLYPH_ERROR,
        ShimmerState::Cancelled => GLYPH_MUTED,
    }
}

fn label_class(state: ShimmerState, reduced: bool) -> &'static str {
    match state {
        ShimmerState::Failed => LABEL_ERROR,
        ShimmerState::Success | ShimmerState::Cancelled => LABEL_BOLD,
        ShimmerState::Running if reduced => LABEL_BOLD,
        ShimmerState::Running => LABEL,
    }
}

/// A running label with a stepped Braille frame and shade wave.
#[component]
pub fn ShimmerLabel(props: ShimmerLabelProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let tick = signal(0usize);

    effect(move || {
        let running = props.state.get() == ShimmerState::Running;
        if !motion_active(running && props.animated.get()) {
            untracked(|| tick.set(0));
            return;
        }
        let interval = if props.slowed.get() {
            FRAME_INTERVAL.saturating_mul(2)
        } else {
            FRAME_INTERVAL
        };
        let task = set_interval(interval, move || {
            untracked(|| tick.update(|value| *value = value.wrapping_add(1)));
        });
        cleanup(move || task.cancel());
    });

    view()
        .role(AccessibilityRole::Status)
        .app_class(Some(SharedString::from(ROOT)))
        .accessibility_live_region(|| LiveRegion::Polite)
        .child(dynamic(move || {
            let state = props.state.get();
            let reduced = !motion_active(props.animated.get());
            let step = tick.get();
            let symbol = if state == ShimmerState::Running && motion_active(props.animated.get()) {
                BRAILLE_FRAMES[step % BRAILLE_FRAMES.len()]
            } else {
                glyph(state)
            };
            let mut row = view().flex_row().min_w_0().items_center().gap_2().child(
                view()
                    .app_class(Some(SharedString::from(glyph_class(state))))
                    .child(text(symbol)),
            );
            if state == ShimmerState::Running && !reduced {
                row = row.child(
                    view()
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(SHADE)))
                        .child(text(SHADE_FRAMES[step % SHADE_FRAMES.len()])),
                );
            }
            row = row.child(
                text(props.label.get())
                    .app_class(Some(SharedString::from(label_class(state, reduced)))),
            );
            if let Some(count) = props.count.get() {
                row = row.child(text(count).app_class(Some(SharedString::from(COUNT))));
            }
            row.into_element()
        }))
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| props.label.get())
        })
}

impl ShimmerLabelElement {
    /// `.state(ShimmerState::Success)`.
    pub fn success(self) -> Self {
        self.state(ShimmerState::Success)
    }

    /// `.state(ShimmerState::Failed)`.
    pub fn failed(self) -> Self {
        self.state(ShimmerState::Failed)
    }

    /// `.state(ShimmerState::Cancelled)`.
    pub fn cancelled(self) -> Self {
        self.state(ShimmerState::Cancelled)
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ShimmerLabel>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settled_states_have_distinct_marks_and_inks() {
        assert_eq!(glyph(ShimmerState::Success), "[OK]");
        assert_eq!(glyph(ShimmerState::Failed), "[ERR]");
        assert_eq!(glyph(ShimmerState::Cancelled), "[-]");
        assert_ne!(
            glyph_class(ShimmerState::Failed),
            glyph_class(ShimmerState::Success)
        );
        assert_eq!(label_class(ShimmerState::Running, true), LABEL_BOLD);
        assert_eq!(label_class(ShimmerState::Running, false), LABEL);
    }

    #[test]
    fn shade_frames_are_balanced_three_cell_waves() {
        for frame in SHADE_FRAMES {
            assert_eq!(frame.chars().count(), 3);
        }
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            GLYPH,
            GLYPH_SUCCESS,
            GLYPH_ERROR,
            GLYPH_MUTED,
            SHADE,
            LABEL,
            LABEL_BOLD,
            LABEL_ERROR,
            COUNT,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
