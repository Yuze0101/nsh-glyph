//! A collapsible group of tool or exploration steps.

use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{Blink, motion_active};
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon};

const ROOT: &str = "flex w-full min-w-0 flex-col bg-card font-mono text-foreground";
const HEADER: &str = "flex min-h-7 min-w-0 flex-row items-center gap-2 border-t border-border \
    px-2 py-1 font-mono text-[13px] focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const CHEVRON: &str = "shrink-0 font-mono text-[13px] text-muted-foreground";
const SUMMARY: &str = "min-w-0 flex-1 truncate font-mono text-[13px] font-bold text-foreground";
const META: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const MARK_RUNNING: &str = "shrink-0 font-mono text-[11px] text-accent-foreground";
const MARK_DONE: &str = "shrink-0 font-mono text-[11px] text-accent-foreground";
const MARK_ERROR: &str = "shrink-0 font-mono text-[11px] font-bold text-destructive";
const MARK_PENDING: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const LIST: &str = "flex min-w-0 flex-col";
const STEP: &str = "flex min-h-7 min-w-0 cursor-pointer flex-row items-center gap-2 \
    border-0 bg-transparent px-2 py-1.5 text-left font-mono text-[13px] \
    hover:bg-secondary hover:text-foreground focus-visible:outline-none focus-visible:ring-2 \
    focus-visible:ring-ring";
const PREFIX: &str = "shrink-0 font-mono text-[13px] text-muted-foreground";
const TITLE: &str = "min-w-0 shrink truncate font-mono text-[13px] text-foreground";
const RESULT: &str = "min-w-0 flex-1 truncate font-mono text-[11px] text-muted-foreground";
const RESULT_ERROR: &str = "min-w-0 flex-1 truncate font-mono text-[11px] font-bold \
    text-destructive";
const DURATION: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const SHOW_ALL: &str = "cursor-pointer border-0 bg-transparent p-1 text-left font-mono \
    text-[11px] font-bold text-accent-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";

/// Lifecycle state of one [`StepItem`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum StepStatus {
    /// A completed step.
    #[default]
    Done,
    /// A step in progress.
    Running,
    /// A failed step; forces its group open.
    Failed,
    /// A queued step.
    Pending,
    /// A cancelled step.
    Cancelled,
}

impl StepStatus {
    fn mark(self) -> &'static str {
        match self {
            StepStatus::Done => "✓",
            StepStatus::Running => "●",
            StepStatus::Failed => "[!]",
            StepStatus::Pending => "○",
            StepStatus::Cancelled => "/",
        }
    }

    fn class(self) -> &'static str {
        match self {
            StepStatus::Done => MARK_DONE,
            StepStatus::Running => MARK_RUNNING,
            StepStatus::Failed => MARK_ERROR,
            StepStatus::Pending | StepStatus::Cancelled => MARK_PENDING,
        }
    }

    fn spoken(self) -> &'static str {
        match self {
            StepStatus::Done => "done",
            StepStatus::Running => "running",
            StepStatus::Failed => "failed",
            StepStatus::Pending => "pending",
            StepStatus::Cancelled => "cancelled",
        }
    }
}

/// One step inside a [`StepGroup`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct StepItem {
    /// Stable identifier reported by `onStepPress`.
    pub id: SharedString,
    /// Step name.
    pub title: SharedString,
    /// One-line result or failure reason.
    #[prop(skip_none)]
    pub result: Option<SharedString>,
    /// Elapsed duration such as `2.4s`.
    #[prop(skip_none)]
    pub duration: Option<SharedString>,
    /// Lifecycle state.
    #[prop(default)]
    pub status: StepStatus,
    /// Pixelarticons icon name for this step.
    #[prop(skip_none)]
    pub icon: Option<SharedString>,
}

impl StepItem {
    /// A completed step with a stable id and title.
    pub fn new(id: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            result: None,
            duration: None,
            status: StepStatus::Done,
            icon: None,
        }
    }
}

/// Props for [`StepGroup`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct StepGroupProps {
    /// Steps in display order.
    #[prop(default)]
    pub steps: Prop<Vec<StepItem>>,
    /// Group summary; defaults to the step count.
    pub summary: Prop<Option<SharedString>>,
    /// Opens the group initially when nothing is running.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Rows shown before the show-all control; failed rows stay visible.
    #[prop(default = 4)]
    pub max_visible: Prop<u32>,
}

/// Events emitted by [`StepGroup`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StepGroupEvent {
    /// The group opened or closed.
    #[args(open)]
    Toggle(bool),
    /// A step row was activated.
    #[args(id)]
    StepPress(SharedString),
}

fn parse_duration_ms(text: &str) -> u64 {
    let mut total = 0.0_f64;
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch.is_ascii_digit() || ch == '.' {
            current.push(ch);
            continue;
        }
        if ch.is_whitespace() {
            continue;
        }
        let mut unit = ch.to_ascii_lowercase().to_string();
        if let Some(next) = chars.peek()
            && !next.is_ascii_digit()
            && *next != '.'
            && *next != ' '
            && unit == "m"
            && *next == 's'
        {
            unit.push(chars.next().unwrap_or('s'));
        }
        if let Ok(value) = current.parse::<f64>() {
            total += match unit.as_str() {
                "ms" => value,
                "s" => value * 1000.0,
                "m" => value * 60_000.0,
                "h" => value * 3_600_000.0,
                _ => 0.0,
            };
        }
        current.clear();
    }
    total.round() as u64
}

fn format_duration_ms(ms: u64) -> String {
    if ms >= 3_600_000 {
        let hours = ms / 3_600_000;
        let minutes = (ms % 3_600_000) / 60_000;
        format!("{hours}h {minutes:02}m")
    } else if ms >= 60_000 {
        let minutes = ms / 60_000;
        let seconds = (ms % 60_000) / 1000;
        format!("{minutes}m {seconds:02}s")
    } else if ms >= 1000 {
        let seconds = ms as f64 / 1000.0;
        if (seconds - seconds.round()).abs() < 0.05 {
            format!("{:.0}s", seconds)
        } else {
            format!("{seconds:.1}s")
        }
    } else {
        format!("{ms}ms")
    }
}

/// A collapsed or expanded run of steps; failed groups always stay open.
#[component]
pub fn StepGroup(props: StepGroupProps, cx: Scope<StepGroupEvent>) -> impl IntoElement {
    let initial = props.steps.get_untracked();
    let has_running = initial
        .iter()
        .any(|step| step.status == StepStatus::Running);
    let has_failed = initial.iter().any(|step| step.status == StepStatus::Failed);
    let own_open = signal(props.default_open.get_untracked() || has_running || has_failed);
    let show_all = signal(false);
    let first_step = element_ref();
    let blink = Blink::new();
    effect(move || {
        let running = props
            .steps
            .get()
            .iter()
            .any(|step| step.status == StepStatus::Running);
        blink.arm(running && motion_active(true), true);
    });
    let open = computed(move || {
        props
            .steps
            .get()
            .iter()
            .any(|step| step.status == StepStatus::Failed)
            || own_open.get()
    });
    let open_for_keys = open;
    view()
        .role(AccessibilityRole::Group)
        .app_class(Some(SharedString::from(ROOT)))
        .style_when(move || props.steps.get().is_empty(), |style| style.hidden())
        .child(dynamic(move || {
            let steps = props.steps.get();
            if steps.is_empty() {
                return None;
            }
            let failed = steps.iter().any(|step| step.status == StepStatus::Failed);
            let running = steps.iter().any(|step| step.status == StepStatus::Running);
            let all_done = steps.iter().all(|step| step.status == StepStatus::Done);
            let custom_summary = props.summary.get();
            let summary = custom_summary.clone().unwrap_or_else(|| {
                SharedString::from(format!(
                    "{} {}",
                    steps.len(),
                    if steps.len() == 1 { "step" } else { "steps" }
                ))
            });
            let total_ms: u64 = steps
                .iter()
                .filter_map(|step| step.duration.as_ref())
                .map(|duration| parse_duration_ms(duration.as_str()))
                .sum();
            let is_open = open.get();
            let blink_on = motion_active(true) && blink.lit();
            let (mark, mark_class) = if failed {
                ("[!]", MARK_ERROR)
            } else if running {
                (
                    if motion_active(true) {
                        if blink_on { "●" } else { "○" }
                    } else {
                        "◐"
                    },
                    MARK_RUNNING,
                )
            } else if all_done {
                ("●", MARK_DONE)
            } else {
                ("[~]", MARK_PENDING)
            };
            let spoken = format!(
                "{summary}, {} steps, {}{}",
                steps.len(),
                if failed {
                    "failed, "
                } else if running {
                    "running, "
                } else {
                    ""
                },
                if is_open { "expanded" } else { "collapsed" }
            );
            let mut header = view()
                .label(spoken)
                .focusable(true)
                .accessibility_state(move || AccessibilityState {
                    expanded: Some(open_for_keys.get()),
                    disabled: failed,
                    ..AccessibilityState::default()
                })
                .app_class(Some(SharedString::from(HEADER)))
                .child(
                    text(if is_open { "▾" } else { "▸" })
                        .accessibility_elements_hidden(true)
                        .app_class(Some(SharedString::from(CHEVRON))),
                )
                .child(text(summary).app_class(Some(SharedString::from(SUMMARY))));
            if custom_summary.is_some() {
                header = header.child(
                    text(format!("{} steps", steps.len()))
                        .app_class(Some(SharedString::from(META))),
                );
            }
            if total_ms > 0 {
                header = header.child(
                    text(format_duration_ms(total_ms)).app_class(Some(SharedString::from(META))),
                );
            }
            header = header.child(
                text(mark)
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(mark_class))),
            );
            if !failed {
                header = header
                    .role(AccessibilityRole::Button)
                    .cursor_pointer()
                    .on_press(move |_: &()| {
                        let next = !untracked(|| open_for_keys.get());
                        untracked(|| own_open.set(next));
                        cx.emit(StepGroupEvent::Toggle(next));
                    });
            }
            let first_for_keys = first_step;
            let open_for_keys_row = open_for_keys;
            header = header.on_key_down(move |event: &KeyEvent| {
                if !event.is_composing && event.key.as_str() == "ArrowDown" {
                    if open_for_keys_row.get() {
                        first_for_keys.focus();
                    } else {
                        untracked(|| own_open.set(true));
                        nsh_core::element::after_render(move || first_for_keys.focus());
                    }
                }
            });
            let mut root = view().flex_col().child(header);
            if is_open {
                let max = props.max_visible.get().max(1) as usize;
                let all = show_all.get();
                let mut visible: Vec<(usize, StepItem)> = Vec::new();
                for (index, step) in steps.iter().enumerate() {
                    if all || index < max || step.status == StepStatus::Failed {
                        visible.push((index, step.clone()));
                    }
                }
                let hidden_count = steps.len().saturating_sub(visible.len());
                let mut list = view().app_class(Some(SharedString::from(LIST)));
                for (slot, (_, step)) in visible.into_iter().enumerate() {
                    let id = step.id.clone();
                    let title = step.title.clone();
                    let result = step.result.clone();
                    let duration = step.duration.clone();
                    let status = step.status;
                    let bad = status == StepStatus::Failed;
                    let mut row = view()
                        .role(AccessibilityRole::Button)
                        .label(format!(
                            "{title}, {}, {}{}",
                            status.spoken(),
                            duration
                                .as_ref()
                                .map_or_else(String::new, |value| format!("{value}, ")),
                            result
                                .as_ref()
                                .map_or_else(String::new, |value| value.to_string())
                        ))
                        .focusable(true)
                        .app_class(Some(SharedString::from(STEP)))
                        .on_press(move |_: &()| cx.emit(StepGroupEvent::StepPress(id.clone())))
                        .child(text("›").app_class(Some(SharedString::from(PREFIX))));
                    if slot == 0 {
                        row = row.element_ref(&first_step);
                    }
                    if let Some(icon) = step.icon.clone()
                        && Dialect::current().has_pixel()
                    {
                        row = row.child(pixel_icon().name(icon).size(PixelIconSize::Xs).tone(
                            if bad {
                                PixelIconTone::Danger
                            } else {
                                PixelIconTone::Muted
                            },
                        ));
                    }
                    row = row
                        .child(text(title).app_class(Some(SharedString::from(TITLE))))
                        .child(
                            text(if bad {
                                format!(
                                    "[!] {}",
                                    result.unwrap_or_else(|| SharedString::from("Failed"))
                                )
                            } else {
                                result.unwrap_or_default().to_string()
                            })
                            .app_class(Some(SharedString::from(
                                if bad { RESULT_ERROR } else { RESULT },
                            ))),
                        );
                    if let Some(duration) = duration {
                        row =
                            row.child(text(duration).app_class(Some(SharedString::from(DURATION))));
                    }
                    row = row.child(
                        text(status.mark())
                            .accessibility_elements_hidden(true)
                            .app_class(Some(SharedString::from(status.class()))),
                    );
                    list = list.child(row);
                }
                root = root.child(list);
                if hidden_count > 0 || (all && steps.len() > max) {
                    let label = if all {
                        SharedString::from("Show fewer")
                    } else {
                        SharedString::from(format!("Show all {}", steps.len()))
                    };
                    let toggle_label = label.clone();
                    root = root.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(label)
                            .focusable(true)
                            .app_class(Some(SharedString::from(SHOW_ALL)))
                            .on_press(move |_: &()| {
                                untracked(|| show_all.update(|value| *value = !*value))
                            })
                            .child(text(toggle_label)),
                    );
                }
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
    registry.register::<StepGroup>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn durations_round_trip_common_forms() {
        assert_eq!(parse_duration_ms("2.4s"), 2400);
        assert_eq!(parse_duration_ms("1m 04s"), 64_000);
        assert_eq!(format_duration_ms(64_000), "1m 04s");
        assert_eq!(format_duration_ms(3_720_000), "1h 02m");
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = cn([
            ROOT,
            HEADER,
            CHEVRON,
            SUMMARY,
            META,
            MARK_RUNNING,
            MARK_DONE,
            MARK_ERROR,
            MARK_PENDING,
            LIST,
            STEP,
            PREFIX,
            TITLE,
            RESULT,
            RESULT_ERROR,
            DURATION,
            SHOW_ALL,
        ]);
        let unknown = crate::cn::unknown_classes(all.as_ref());
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
