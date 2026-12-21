//! A compact, data-decoupled task checklist with character-first progress.

use nsh_core::Checked;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::motion::{FRAME_INTERVAL, motion_active};

const ROOT: &str = "flex w-full min-w-0 flex-col bg-card font-mono text-foreground";
const HEADER: &str = "flex min-h-7 min-w-0 flex-row flex-wrap items-center gap-2 \
    px-2.5 py-1.5";
const TOGGLE: &str = "flex size-6 shrink-0 cursor-pointer items-center justify-center border-0 \
    bg-transparent p-0 font-mono text-[13px] text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const TITLE: &str = "min-w-0 flex-1 truncate font-mono text-[11px] font-bold text-foreground";
const COUNT: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums text-muted-foreground";
const COUNT_DONE: &str =
    "shrink-0 font-mono text-[11px] font-bold tabular-nums text-accent-foreground";
const COUNT_BLOCKED: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums \
    text-destructive";
const METER_TEXT: &str = "shrink-0 font-mono text-[11px] leading-none text-accent-foreground";
const METER_GUI: &str = "flex shrink-0 flex-row items-center gap-0.5";
const METER_BLOCK: &str = "h-1 w-2 shrink-0";
const METER_ON: &str = "bg-primary";
const METER_OFF: &str = "bg-muted";
const BODY: &str = "flex min-w-0 flex-col";
const ROW: &str = "flex min-h-7 min-w-0 flex-row items-center gap-2 \
    px-2.5 py-1.5 hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none";
const ROW_DISABLED: &str = "bg-muted text-muted-foreground";
const MARK_WIDTH_GUI: &str = "w-8";
const MARK_WIDTH_TUI: &str = "w-16";
const MARK: &str = "shrink-0 font-mono text-[13px] font-bold text-muted-foreground";
const MARK_DONE: &str = "shrink-0 font-mono text-[13px] font-bold text-accent-foreground";
const MARK_ACTIVE: &str = "shrink-0 font-mono text-[13px] font-bold text-accent-foreground";
const MARK_BLOCKED: &str = "shrink-0 font-mono text-[13px] font-bold text-destructive";
const LABEL: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-foreground";
const LABEL_DONE: &str = "min-w-0 flex-1 truncate font-mono text-[13px] line-through \
    text-muted-foreground";
const LABEL_BLOCKED: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-destructive";
const NOTE: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const NOTE_BLOCKED: &str = "min-w-0 shrink truncate font-mono text-[11px] text-destructive";
const FOOTER: &str = "flex flex-row flex-wrap items-center justify-between gap-2 \
    px-2.5 py-1.5";
const SUMMARY: &str = "min-w-0 truncate font-mono text-[11px] text-muted-foreground";
const SHOW_ALL: &str = "cursor-pointer border-0 bg-transparent p-0 font-mono text-[11px] \
    font-bold text-accent-foreground hover:text-foreground focus-visible:outline-none \
    focus-visible:ring-2 focus-visible:ring-ring";

const BRAILLE_FRAMES: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];
const DEFAULT_MAX_VISIBLE: u32 = 5;

/// Lifecycle state of a checklist item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ChecklistStatus {
    /// Not started.
    #[default]
    Pending,
    /// Being worked on.
    InProgress,
    /// Finished.
    Completed,
    /// Waiting on a prerequisite.
    Blocked,
}

impl ChecklistStatus {
    fn mark(self) -> &'static str {
        match self {
            ChecklistStatus::Pending => "[ ]",
            ChecklistStatus::InProgress => "[~]",
            ChecklistStatus::Completed => "[x]",
            ChecklistStatus::Blocked => "[!]",
        }
    }

    fn spoken(self) -> &'static str {
        match self {
            ChecklistStatus::Pending => "pending",
            ChecklistStatus::InProgress => "in progress",
            ChecklistStatus::Completed => "completed",
            ChecklistStatus::Blocked => "blocked",
        }
    }
}

/// One task row.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ChecklistItem {
    /// Stable item identifier.
    pub id: SharedString,
    /// Task text.
    pub label: SharedString,
    /// Lifecycle state.
    #[prop(default)]
    pub status: ChecklistStatus,
    /// Optional trailing annotation or blocked reason.
    #[prop(skip_none)]
    pub note: Option<SharedString>,
}

impl ChecklistItem {
    /// A pending task.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            status: ChecklistStatus::Pending,
            note: None,
        }
    }

    /// Sets the task state.
    pub fn status(mut self, status: ChecklistStatus) -> Self {
        self.status = status;
        self
    }

    /// Adds a trailing note or blocked reason.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }
}

/// Props for [`Checklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChecklistProps {
    /// Visible list heading.
    pub title: Prop<Option<SharedString>>,
    /// Tasks supplied by the caller.
    #[prop(default)]
    pub items: Prop<Vec<ChecklistItem>>,
    /// Controlled collapsed state.
    pub collapsed: Prop<Option<bool>>,
    /// Starts collapsed when uncontrolled.
    #[prop(default)]
    pub default_collapsed: Prop<bool>,
    /// Rows visible before a show-all affordance appears.
    #[prop(default = DEFAULT_MAX_VISIBLE)]
    pub max_visible: Prop<u32>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Spoken list label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Checklist`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChecklistEvent {
    /// A task was checked or unchecked.
    #[args(id, completed)]
    CheckedChange(SharedString, bool),
    /// The list collapsed or expanded.
    #[args(collapsed)]
    CollapseChange(bool),
}

fn completed_count(items: &[ChecklistItem]) -> usize {
    items
        .iter()
        .filter(|item| item.status == ChecklistStatus::Completed)
        .count()
}

fn blocked_count(items: &[ChecklistItem]) -> usize {
    items
        .iter()
        .filter(|item| item.status == ChecklistStatus::Blocked)
        .count()
}

fn all_completed(items: &[ChecklistItem]) -> bool {
    !items.is_empty() && completed_count(items) == items.len()
}

fn meter_gui(ratio: f32) -> AnyElement {
    let ratio = ratio.clamp(0.0, 1.0);
    let width = 12usize;
    let filled = (ratio * width as f32).round() as usize;
    let mut row = view().app_class(Some(SharedString::from(METER_GUI)));
    for index in 0..width {
        row = row.child(view().accessibility_elements_hidden(true).app_class(Some(
            if index < filled {
                cn([METER_BLOCK, METER_ON])
            } else {
                cn([METER_BLOCK, METER_OFF])
            },
        )));
    }
    row.into_element()
}

/// A task checklist with `[x]`/`[~]`/`[ ]` marks and automatic completion collapse.
#[component]
pub fn Checklist(props: ChecklistProps, cx: Scope<ChecklistEvent>) -> impl IntoElement {
    let initial = props.items.get_untracked();
    let initial_all = all_completed(&initial);
    let own_collapsed = signal(props.default_collapsed.get_untracked() || initial_all);
    let show_all = signal(false);
    let phase = signal(0usize);
    let collapsed = computed(move || props.collapsed.get().unwrap_or_else(|| own_collapsed.get()));

    effect(move || {
        let items = props.items.get();
        let live = items
            .iter()
            .any(|item| item.status == ChecklistStatus::InProgress);
        if !motion_active(live) {
            untracked(|| phase.set(0));
            return;
        }
        let task = set_interval(FRAME_INTERVAL, move || {
            untracked(|| phase.update(|value| *value = value.wrapping_add(1)));
        });
        cleanup(move || task.cancel());
    });

    let last_all = stored(initial_all);
    effect(move || {
        let now = all_completed(&props.items.get());
        let was = last_all.replace(now);
        if now && !was && props.collapsed.get().is_none() {
            untracked(|| {
                own_collapsed.set(true);
                show_all.set(false);
            });
        }
        if !now {
            untracked(|| show_all.set(false));
        }
    });

    let terminal = !Dialect::current().has_pixel();
    view()
        .role(AccessibilityRole::List)
        .optional_label(props.accessibility_label)
        .style_when(move || props.items.get().is_empty(), |style| style.hidden())
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            let items = props.items.get();
            if items.is_empty() {
                return None;
            }
            let total = items.len();
            let done = completed_count(&items);
            let blocked = blocked_count(&items);
            let ratio = done as f32 / total as f32;
            let is_collapsed = collapsed.get();
            let disabled = props.disabled.get();
            let title = props
                .title
                .get()
                .unwrap_or_else(|| SharedString::from("Tasks"));
            let count_class = if done == total {
                COUNT_DONE
            } else if blocked > 0 {
                COUNT_BLOCKED
            } else {
                COUNT
            };
            let toggle_label = if is_collapsed {
                "Expand checklist"
            } else {
                "Collapse checklist"
            };
            let header = view()
                .role(AccessibilityRole::Header)
                .app_class(Some(SharedString::from(HEADER)))
                .child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(toggle_label)
                        .disabled(disabled)
                        .focusable(!disabled)
                        .accessibility_state(move || AccessibilityState {
                            expanded: Some(!collapsed.get()),
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(TOGGLE)))
                        .on_press(move |_: &()| {
                            if untracked(|| props.disabled.get()) {
                                return;
                            }
                            let next = !collapsed.get_untracked();
                            if props.collapsed.get_untracked().is_none() {
                                untracked(|| own_collapsed.set(next));
                            }
                            cx.emit(ChecklistEvent::CollapseChange(next));
                        })
                        .child(text(if is_collapsed { "▸" } else { "▾" })),
                )
                .child(text(title).app_class(Some(SharedString::from(TITLE))))
                .child(
                    text(format!("{done}/{total}"))
                        .app_class(Some(SharedString::from(count_class))),
                );
            let header = if terminal {
                header.child(
                    text(Dialect::terminal().meter(ratio, 12))
                        .app_class(Some(SharedString::from(METER_TEXT))),
                )
            } else {
                header.child(dynamic(move || {
                    let ratio = completed_count(&props.items.get()) as f32
                        / props.items.get().len().max(1) as f32;
                    meter_gui(ratio)
                }))
            };
            let mut root = view()
                .flex_col()
                .app_class(Some(SharedString::from(ROOT)))
                .child(header);
            if is_collapsed {
                return Some(root.into_element());
            }

            let max_visible = props.max_visible.get().max(1) as usize;
            let expanded = show_all.get() || total <= max_visible;
            let visible_count = if expanded { total } else { max_visible };
            let mut body = view().app_class(Some(SharedString::from(BODY)));
            let step = phase.get();
            for item in items.iter().take(visible_count) {
                let id = item.id.clone();
                let status = item.status;
                let completed = status == ChecklistStatus::Completed;
                let blocked = status == ChecklistStatus::Blocked;
                let row_disabled = disabled || blocked;
                let mark_class = match status {
                    ChecklistStatus::Completed => MARK_DONE,
                    ChecklistStatus::InProgress => MARK_ACTIVE,
                    ChecklistStatus::Blocked => MARK_BLOCKED,
                    ChecklistStatus::Pending => MARK,
                };
                let label_class = match status {
                    ChecklistStatus::Completed => LABEL_DONE,
                    ChecklistStatus::Blocked => LABEL_BLOCKED,
                    _ => LABEL,
                };
                let mark_text = if status == ChecklistStatus::InProgress {
                    format!(
                        "{}{}",
                        BRAILLE_FRAMES[step % BRAILLE_FRAMES.len()],
                        status.mark()
                    )
                } else {
                    status.mark().to_string()
                };
                let spoken = format!("{}, {}", item.label, status.spoken());
                let note = item.note.clone();
                let id_press = id.clone();
                let id_key = id.clone();
                let row = view()
                    .role(AccessibilityRole::Checkbox)
                    .label(spoken)
                    .disabled(row_disabled)
                    .focusable(!row_disabled)
                    .accessibility_state(move || AccessibilityState {
                        checked: Some(match status {
                            ChecklistStatus::Completed => Checked::True,
                            ChecklistStatus::InProgress => Checked::Mixed,
                            _ => Checked::False,
                        }),
                        disabled: row_disabled,
                        ..AccessibilityState::default()
                    })
                    .app_class(move || {
                        Some(cn([ROW, if row_disabled { ROW_DISABLED } else { "" }]))
                    })
                    .on_press(move |_: &()| {
                        if !row_disabled && !untracked(|| props.disabled.get()) {
                            cx.emit(ChecklistEvent::CheckedChange(id_press.clone(), !completed));
                        }
                    })
                    .on_key_down(move |event: &KeyEvent| {
                        if event.is_composing || row_disabled {
                            return;
                        }
                        if (event.key.as_str() == " " || event.key.as_str() == "Enter")
                            && !untracked(|| props.disabled.get())
                        {
                            cx.emit(ChecklistEvent::CheckedChange(id_key.clone(), !completed));
                        }
                    })
                    .child(
                        view()
                            .accessibility_elements_hidden(true)
                            .app_class(Some(cn([
                                mark_class,
                                if terminal {
                                    MARK_WIDTH_TUI
                                } else {
                                    MARK_WIDTH_GUI
                                },
                            ])))
                            .child(text(mark_text)),
                    )
                    .child(
                        text(item.label.clone()).app_class(Some(SharedString::from(label_class))),
                    );
                let row = if let Some(note) = note {
                    if blocked {
                        row.child(
                            text(format!("blocked · {note}"))
                                .app_class(Some(SharedString::from(NOTE_BLOCKED))),
                        )
                    } else {
                        row.child(text(note).app_class(Some(SharedString::from(NOTE))))
                    }
                } else {
                    row
                };
                body = body.child(row);
            }
            root = root.child(body);
            if total > max_visible {
                let all = show_all.get();
                let label = if all {
                    "Show fewer".to_string()
                } else {
                    format!("Show all {total} · {} hidden", total - max_visible)
                };
                root = root.child(
                    view()
                        .app_class(Some(SharedString::from(FOOTER)))
                        .child(
                            text(if done == total {
                                format!("{done}/{total} complete")
                            } else {
                                format!("{done}/{total} · {blocked} blocked")
                            })
                            .app_class(Some(SharedString::from(SUMMARY))),
                        )
                        .child(
                            view()
                                .role(AccessibilityRole::Button)
                                .label(label.clone())
                                .disabled(disabled)
                                .focusable(!disabled)
                                .app_class(Some(SharedString::from(SHOW_ALL)))
                                .on_press(move |_: &()| {
                                    if !untracked(|| props.disabled.get()) {
                                        untracked(|| show_all.update(|value| *value = !*value));
                                    }
                                })
                                .child(text(label)),
                        ),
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
    registry.register::<Checklist>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_follow_item_statuses() {
        let items = [
            ChecklistItem::new("a", "Read").status(ChecklistStatus::Completed),
            ChecklistItem::new("b", "Patch").status(ChecklistStatus::InProgress),
            ChecklistItem::new("c", "Test").status(ChecklistStatus::Blocked),
            ChecklistItem::new("d", "Ship"),
        ];
        assert_eq!(completed_count(&items), 1);
        assert_eq!(blocked_count(&items), 1);
        assert!(!all_completed(&items));
        assert!(!all_completed(&[]));
        assert!(all_completed(&[
            ChecklistItem::new("x", "Done").status(ChecklistStatus::Completed)
        ]));
    }

    #[test]
    fn marks_are_distinct_beyond_color() {
        let marks = [
            ChecklistStatus::Pending.mark(),
            ChecklistStatus::InProgress.mark(),
            ChecklistStatus::Completed.mark(),
            ChecklistStatus::Blocked.mark(),
        ];
        assert_eq!(marks, ["[ ]", "[~]", "[x]", "[!]"]);
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            HEADER,
            TOGGLE,
            TITLE,
            COUNT,
            COUNT_DONE,
            COUNT_BLOCKED,
            METER_TEXT,
            METER_GUI,
            METER_BLOCK,
            METER_ON,
            METER_OFF,
            BODY,
            ROW,
            ROW_DISABLED,
            MARK_WIDTH_GUI,
            MARK_WIDTH_TUI,
            MARK,
            MARK_DONE,
            MARK_ACTIVE,
            MARK_BLOCKED,
            LABEL,
            LABEL_DONE,
            LABEL_BLOCKED,
            NOTE,
            NOTE_BLOCKED,
            FOOTER,
            SUMMARY,
            SHOW_ALL,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
