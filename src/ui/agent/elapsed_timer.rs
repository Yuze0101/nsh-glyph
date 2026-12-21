//! A stepped elapsed-time readout with running, paused, stopped and timeout states.

use std::time::Duration;

use nsh_core::platform::Lifecycle;
use nsh_core::prelude::*;
use nsh_core::time::unix_ms;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{FRAME_INTERVAL, motion_active};

const ROOT: &str =
    "inline-flex flex-row items-center gap-1.5 font-mono text-[13px] text-foreground";
const FRAME: &str = "shrink-0 font-mono text-[13px] font-bold text-foreground";
const TIMEOUT_FRAME: &str = "shrink-0 font-mono text-[13px] font-bold text-accent-foreground";
const PAUSED_FRAME: &str = "shrink-0 font-mono text-[13px] font-bold text-muted-foreground";
const LABEL: &str = "font-mono text-[13px] text-muted-foreground";
const VALUE: &str = "font-mono text-lg font-bold leading-none tabular-nums text-foreground";
const VALUE_TIMEOUT: &str =
    "font-mono text-lg font-bold leading-none tabular-nums text-foreground underline";
const VALUE_COMPACT: &str =
    "font-mono text-[11px] font-bold leading-none tabular-nums text-muted-foreground";
const VALUE_COMPACT_TIMEOUT: &str = "font-mono text-[11px] font-bold leading-none \
    tabular-nums text-accent-foreground underline";

const BRAILLE_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

/// Props for [`ElapsedTimer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ElapsedTimerProps {
    /// Start time in milliseconds from the host clock.
    pub started_at_ms: Prop<Option<f64>>,
    /// Explicit current time in milliseconds; freezes the display when set.
    pub now_ms: Prop<Option<f64>>,
    /// Explicit elapsed milliseconds, overriding timestamp arithmetic.
    pub elapsed_ms: Prop<Option<f64>>,
    /// Whether the readout advances.
    #[prop(default = true)]
    pub running: Prop<bool>,
    /// Temporarily freezes the readout while the host is unfocused.
    #[prop(default)]
    pub paused: Prop<bool>,
    /// Milliseconds after which the readout marks itself timed out.
    pub timeout_ms: Prop<Option<f64>>,
    /// Optional label before the time (`Worked for`).
    pub label: Prop<Option<SharedString>>,
    /// Spoken label; defaults to a spoken form of the visible readout.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Advances the Braille activity frame while running.
    #[prop(default = true)]
    pub animated: Prop<bool>,
    /// Uses a small inline readout for headers and status rows.
    #[prop(default)]
    pub compact: Prop<bool>,
}

/// Formats an elapsed duration as `7.4s`, `42s`, `1m 04s` or `1h 02m`.
pub fn format_elapsed(ms: f64) -> String {
    let ms = ms.max(0.0);
    if ms < 10_000.0 {
        return format!("{:.1}s", ms / 1000.0);
    }
    let seconds = (ms / 1000.0).floor() as u64;
    if seconds < 60 {
        return format!("{seconds}s");
    }
    let minutes = seconds / 60;
    let rem = seconds % 60;
    if minutes < 60 {
        return format!("{minutes}m {rem:02}s");
    }
    let hours = minutes / 60;
    let rem_minutes = minutes % 60;
    format!("{hours}h {rem_minutes:02}m")
}

fn spoken_elapsed(ms: f64) -> String {
    let seconds = (ms.max(0.0) / 1000.0).round() as u64;
    if seconds < 60 {
        format!("{seconds} seconds")
    } else {
        let minutes = seconds / 60;
        let rem = seconds % 60;
        format!("{minutes} minutes {rem} seconds")
    }
}

fn paused_now(paused: bool, app_lifecycle: Lifecycle) -> bool {
    paused || app_lifecycle != Lifecycle::Active
}

/// A monospace time readout with a stepped activity frame.
#[component]
pub fn ElapsedTimer(props: ElapsedTimerProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let phase = signal(0usize);
    let clock = signal(unix_ms());

    effect(move || {
        let live = props.running.get()
            && !paused_now(props.paused.get(), lifecycle())
            && props.now_ms.get().is_none()
            && props.elapsed_ms.get().is_none()
            && props.started_at_ms.get().is_some();
        if !motion_active(live) {
            untracked(|| {
                phase.set(0);
                clock.set(unix_ms());
            });
            return;
        }
        untracked(|| clock.set(unix_ms()));
        let frame = set_interval(FRAME_INTERVAL, move || {
            untracked(|| phase.update(|value| *value = value.wrapping_add(1)));
        });
        let second = set_interval(Duration::from_millis(1000), move || {
            untracked(|| clock.set(unix_ms()));
        });
        cleanup(move || {
            frame.cancel();
            second.cancel();
        });
    });

    view()
        .role(AccessibilityRole::Timer)
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            let elapsed = match (props.elapsed_ms.get(), props.started_at_ms.get()) {
                (Some(ms), _) => ms.max(0.0),
                (None, Some(start)) => (props.now_ms.get().unwrap_or(clock.get()) - start).max(0.0),
                (None, None) => 0.0,
            };
            let running = props.running.get();
            let paused = paused_now(props.paused.get(), lifecycle());
            let timed_out = props.timeout_ms.get().is_some_and(|limit| elapsed >= limit);
            let text_value = format_elapsed(elapsed);
            let label = props.label.get();
            let spoken = format!(
                "{}{}",
                label
                    .as_ref()
                    .map(|label| format!("{label} "))
                    .unwrap_or_default(),
                spoken_elapsed(elapsed)
            );
            let animated = motion_active(props.animated.get());
            let terminal = !Dialect::current().has_pixel();
            let frame = if timed_out {
                Some(("[!]", TIMEOUT_FRAME))
            } else if paused {
                Some(("‖", PAUSED_FRAME))
            } else if running {
                if animated {
                    Some((BRAILLE_FRAMES[phase.get() % BRAILLE_FRAMES.len()], FRAME))
                } else {
                    Some(("▸", FRAME))
                }
            } else {
                None
            };
            let mut row =
                view()
                    .flex_row()
                    .items_center()
                    .gap_1p5()
                    .app_class(Some(SharedString::from(if terminal {
                        "flex-row items-center gap-1"
                    } else {
                        "flex-row items-center gap-1.5"
                    })));
            if let Some((glyph, class)) = frame {
                row = row.child(
                    view()
                        .app_class(Some(SharedString::from(class)))
                        .child(text(glyph)),
                );
            }
            if let Some(label) = label {
                row = row.child(text(label).app_class(Some(SharedString::from(LABEL))));
            }
            let compact = props.compact.get();
            let value_class = match (compact, timed_out) {
                (true, true) => VALUE_COMPACT_TIMEOUT,
                (true, false) => VALUE_COMPACT,
                (false, true) => VALUE_TIMEOUT,
                (false, false) => VALUE,
            };
            row = row.child(text(text_value).app_class(Some(SharedString::from(value_class))));
            row.into_element()
        }))
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from("Elapsed time"))
        })
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ElapsedTimer>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn durations_use_compact_units() {
        assert_eq!(format_elapsed(0.0), "0.0s");
        assert_eq!(format_elapsed(7_400.0), "7.4s");
        assert_eq!(format_elapsed(42_000.0), "42s");
        assert_eq!(format_elapsed(64_000.0), "1m 04s");
        assert_eq!(format_elapsed(3_720_000.0), "1h 02m");
        assert_eq!(format_elapsed(-500.0), "0.0s");
    }

    #[test]
    fn spoken_elapsed_reads_whole_seconds() {
        assert_eq!(spoken_elapsed(7_400.0), "7 seconds");
        assert_eq!(spoken_elapsed(64_000.0), "1 minutes 4 seconds");
    }

    #[test]
    fn inactive_lifecycles_pause_the_clock() {
        assert!(!paused_now(false, Lifecycle::Active));
        assert!(paused_now(false, Lifecycle::Inactive));
        assert!(paused_now(false, Lifecycle::Background));
        assert!(paused_now(true, Lifecycle::Active));
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            FRAME,
            TIMEOUT_FRAME,
            PAUSED_FRAME,
            LABEL,
            VALUE,
            VALUE_TIMEOUT,
            VALUE_COMPACT,
            VALUE_COMPACT_TIMEOUT,
            "flex-row items-center gap-1",
            "flex-row items-center gap-1.5",
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
