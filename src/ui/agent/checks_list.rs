//! A no-frame check list with status marks, durations, failed log tails and
//! rerun/log actions.

use nsh_core::prelude::*;

use crate::ui::button::{ButtonSize, ButtonVariant, button};

const ROOT: &str = "flex w-full min-w-0 flex-col font-mono text-foreground";
const SUMMARY: &str = "flex min-h-8 min-w-0 flex-row flex-wrap items-center gap-2 \
    border-b border-border px-1 py-1.5";
const SUMMARY_COUNT: &str = "font-[family-name:Doto,monospace] text-[15px] font-bold \
    leading-none tabular-nums text-foreground";
const SUMMARY_UNIT: &str = "font-mono text-[11px] text-muted-foreground";
const SUMMARY_FAILED: &str = "font-mono text-[11px] font-bold text-destructive";
const SUMMARY_WAITING: &str = "font-mono text-[11px] font-bold text-accent-foreground";
const SUMMARY_SKIPPED: &str = "font-mono text-[11px] text-muted-foreground";
const ROW_WRAP: &str = "flex min-w-0 flex-col border-b border-border last:border-b-0";
const ROW: &str =
    "flex min-h-8 min-w-0 flex-row flex-wrap items-center gap-x-2 gap-y-1 px-1 py-1.5";
const MARK_OK: &str = "w-9 shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const MARK_BAD: &str = "w-9 shrink-0 font-mono text-[11px] font-bold text-destructive";
const MARK_WAIT: &str = "w-9 shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const MARK_SKIP: &str = "w-9 shrink-0 font-mono text-[11px] text-muted-foreground";
const NAME: &str = "min-w-0 flex-1 truncate font-mono text-[13px] font-bold text-foreground";
const NAME_SKIPPED: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-muted-foreground";
const DURATION: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const REASON: &str = "min-w-0 basis-full truncate font-mono text-[11px] text-destructive";
const SKIP_REASON: &str = "min-w-0 basis-full truncate font-mono text-[11px] \
    text-muted-foreground";
const ACTIONS: &str = "flex shrink-0 flex-row items-center gap-1";
const LOG: &str = "flex w-full min-w-0 flex-col gap-1 bg-secondary px-2.5 py-1.5 \
    font-mono text-[11px] text-secondary-foreground";
const LOG_HEAD: &str = "flex min-w-0 flex-row flex-wrap items-center justify-between gap-2 \
    font-mono text-[11px] text-muted-foreground";
const LOG_SCROLL: &str = "max-h-[110px] w-full min-w-0";
const LOG_LINES: &str = "flex w-full min-w-0 flex-col";
const LOG_LINE: &str = "flex min-w-0 flex-row items-start gap-2 font-mono text-[11px] leading-5 \
    text-secondary-foreground";
const LOG_NUMBER: &str = "w-6 shrink-0 text-right tabular-nums text-muted-foreground";
const LOG_TEXT: &str = "min-w-0 flex-1";
const ALL_PASSED: &str = "flex min-h-8 min-w-0 flex-row flex-wrap items-center gap-2 px-1 py-1.5";
const ALL_PASSED_TEXT: &str = "font-mono text-[13px] font-bold text-accent-foreground";
const TITLE: &str = "font-mono text-[11px] font-bold text-muted-foreground";
const DISABLED: &str = "px-1 pb-1.5 font-mono text-[11px] text-muted-foreground";

/// One item in a [`ChecksList`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct CheckItem {
    /// Stable identifier reported by rerun and open-log events.
    pub id: SharedString,
    /// Check name (`cargo fmt`, `lint`).
    pub name: SharedString,
    /// Current check result.
    #[prop(default)]
    pub status: CheckStatus,
    /// Monospace duration reading (`1.2s`).
    #[prop(skip_none)]
    pub duration: Option<SharedString>,
    /// Failure cause or skip explanation.
    #[prop(skip_none)]
    pub reason: Option<SharedString>,
    /// Log lines, newest last.
    #[prop(default)]
    pub log: Vec<SharedString>,
}

impl CheckItem {
    /// A passing check with a name.
    pub fn new(id: impl Into<SharedString>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            status: CheckStatus::Passed,
            duration: None,
            reason: None,
            log: Vec::new(),
        }
    }

    /// Sets the status.
    pub fn status(mut self, status: CheckStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the duration reading.
    pub fn duration(mut self, duration: impl Into<SharedString>) -> Self {
        self.duration = Some(duration.into());
        self
    }

    /// Sets a failure or skip reason.
    pub fn reason(mut self, reason: impl Into<SharedString>) -> Self {
        self.reason = Some(reason.into());
        self
    }

    /// Sets the log lines.
    pub fn log(mut self, lines: Vec<SharedString>) -> Self {
        self.log = lines;
        self
    }
}

/// The result of one check.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum CheckStatus {
    /// The check passed.
    #[default]
    Passed,
    /// The check failed; the row auto-expands the log tail.
    Failed,
    /// The check is still waiting or running.
    Waiting,
    /// The check was skipped for the stated reason.
    Skipped,
}

/// Props for [`ChecksList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ChecksListProps {
    /// The checks, in display order.
    #[prop(default)]
    pub checks: Prop<Vec<CheckItem>>,
    /// Optional small heading.
    pub title: Prop<Option<SharedString>>,
    /// Lines shown in an auto-expanded failure tail; defaults to five.
    #[prop(default = 5)]
    pub max_log_lines: Prop<u32>,
    /// Disables rerun and open-log actions.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Why the actions are disabled.
    pub disabled_reason: Prop<Option<SharedString>>,
    /// Spoken list label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ChecksList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChecksListEvent {
    /// Rerun the check with this id.
    #[args(id)]
    Rerun(SharedString),
    /// Open the full log for the check with this id.
    #[args(id)]
    OpenLog(SharedString),
}

fn status_mark(status: CheckStatus) -> (&'static str, &'static str) {
    match status {
        CheckStatus::Passed => ("[OK]", MARK_OK),
        CheckStatus::Failed => ("[ERR]", MARK_BAD),
        CheckStatus::Waiting => ("[~]", MARK_WAIT),
        CheckStatus::Skipped => ("—", MARK_SKIP),
    }
}

fn tail_start(len: usize, max_lines: usize) -> usize {
    len.saturating_sub(max_lines.max(1))
}

/// A no-frame list of checks with summary, failure logs and actions.
#[component]
pub fn ChecksList(props: ChecksListProps, cx: Scope<ChecksListEvent>) -> impl IntoElement {
    let full_log = signal(None::<SharedString>);
    let empty = computed(move || props.checks.get().is_empty());
    view()
        .role(AccessibilityRole::List)
        .label(move || {
            props
                .accessibility_label
                .get()
                .unwrap_or_else(|| SharedString::from("Checks"))
        })
        .app_class(Some(SharedString::from("flex w-full min-w-0")))
        .style_when(move || empty.get(), |style| style.hidden())
        .child(dynamic(move || {
            let checks = props.checks.get();
            if checks.is_empty() {
                return None;
            }
            let total = checks.len();
            let passed = checks
                .iter()
                .filter(|check| check.status == CheckStatus::Passed)
                .count();
            let failed = checks
                .iter()
                .filter(|check| check.status == CheckStatus::Failed)
                .count();
            let waiting = checks
                .iter()
                .filter(|check| check.status == CheckStatus::Waiting)
                .count();
            let skipped = checks
                .iter()
                .filter(|check| check.status == CheckStatus::Skipped)
                .count();
            let disabled = props.disabled.get();
            let disabled_reason = props
                .disabled_reason
                .get()
                .unwrap_or_else(|| SharedString::from("Check actions are disabled"));
            let title = props.title.get();
            let mut root = view().app_class(Some(SharedString::from(ROOT)));
            if passed == total {
                let mut row = view().app_class(Some(SharedString::from(ALL_PASSED)));
                if let Some(title) = title.clone() {
                    row = row.child(
                        text(format!(":: {title}")).app_class(Some(SharedString::from(TITLE))),
                    );
                }
                row = row.child(
                    text(format!("[OK] {total} checks passed"))
                        .app_class(Some(SharedString::from(ALL_PASSED_TEXT))),
                );
                root = root.child(row);
                if disabled {
                    root = root.child(
                        text(format!("[i] {disabled_reason}"))
                            .app_class(Some(SharedString::from(DISABLED))),
                    );
                }
                return Some(root.into_element());
            }
            let mut summary = view().app_class(Some(SharedString::from(SUMMARY))).child(
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .child(
                        text(format!("{passed}/{total}"))
                            .app_class(Some(SharedString::from(SUMMARY_COUNT))),
                    )
                    .child(text("passed").app_class(Some(SharedString::from(SUMMARY_UNIT)))),
            );
            if let Some(title) = title.clone() {
                summary = summary
                    .child(text(format!(":: {title}")).app_class(Some(SharedString::from(TITLE))));
            }
            if failed > 0 {
                summary = summary.child(
                    text(format!("[!] {failed} failed"))
                        .app_class(Some(SharedString::from(SUMMARY_FAILED))),
                );
            }
            if waiting > 0 {
                summary = summary.child(
                    text(format!("[~] {waiting} waiting"))
                        .app_class(Some(SharedString::from(SUMMARY_WAITING))),
                );
            }
            if skipped > 0 {
                summary = summary.child(
                    text(format!("— {skipped} skipped"))
                        .app_class(Some(SharedString::from(SUMMARY_SKIPPED))),
                );
            }
            root = root.child(summary);
            let max_lines = props.max_log_lines.get().max(1) as usize;
            for check in checks {
                let id = check.id.clone();
                let (mark, mark_class) = status_mark(check.status);
                let name_class = if check.status == CheckStatus::Skipped {
                    NAME_SKIPPED
                } else {
                    NAME
                };
                let failed_row = check.status == CheckStatus::Failed;
                let has_actions = matches!(check.status, CheckStatus::Passed | CheckStatus::Failed);
                let has_log = !check.log.is_empty();
                let mut row = view()
                    .role(AccessibilityRole::Group)
                    .label(format!(
                        "{}: {}",
                        check.name,
                        match check.status {
                            CheckStatus::Passed => "passed",
                            CheckStatus::Failed => "failed",
                            CheckStatus::Waiting => "waiting",
                            CheckStatus::Skipped => "skipped",
                        }
                    ))
                    .app_class(Some(SharedString::from(ROW)));
                row = row
                    .child(
                        text(mark)
                            .accessibility_elements_hidden(true)
                            .app_class(Some(SharedString::from(mark_class))),
                    )
                    .child(
                        text(check.name.clone()).app_class(Some(SharedString::from(name_class))),
                    );
                if let Some(duration) = check.duration.clone() {
                    row = row.child(text(duration).app_class(Some(SharedString::from(DURATION))));
                } else if check.status == CheckStatus::Waiting {
                    row = row.child(text("waiting").app_class(Some(SharedString::from(DURATION))));
                }
                if has_actions {
                    let cx_rerun = cx;
                    let rerun_id = check.id.clone();
                    let mut actions = view().app_class(Some(SharedString::from(ACTIONS)));
                    actions = actions.child(
                        button()
                            .label(Some(SharedString::from("Rerun")))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .disabled(disabled)
                            .accessibility_label(Some(SharedString::from(format!(
                                "Rerun {}",
                                check.name
                            ))))
                            .on_press(move || {
                                cx_rerun.emit(ChecksListEvent::Rerun(rerun_id.clone()))
                            }),
                    );
                    if has_log {
                        let cx_log = cx;
                        let log_id = check.id.clone();
                        actions = actions.child(
                            button()
                                .label(Some(SharedString::from("Open log")))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .disabled(disabled)
                                .accessibility_label(Some(SharedString::from(format!(
                                    "Open log for {}",
                                    check.name
                                ))))
                                .on_press(move || {
                                    cx_log.emit(ChecksListEvent::OpenLog(log_id.clone()))
                                }),
                        );
                    }
                    row = row.child(actions);
                }
                if let Some(reason) = check.reason.clone() {
                    let class = if failed_row { REASON } else { SKIP_REASON };
                    let prefix = if failed_row { "[!] " } else { "— " };
                    row = row.child(
                        text(format!("{prefix}{reason}"))
                            .app_class(Some(SharedString::from(class))),
                    );
                }
                let mut wrapper = view()
                    .app_class(Some(SharedString::from(ROW_WRAP)))
                    .child(row);
                if failed_row && has_log {
                    let log = check.log.clone();
                    let show_full = full_log.get().as_deref() == Some(id.as_str());
                    let start = if show_full {
                        0
                    } else {
                        tail_start(log.len(), max_lines)
                    };
                    let mut lines = view().app_class(Some(SharedString::from(LOG_LINES)));
                    for (offset, line) in log.iter().enumerate().skip(start) {
                        lines = lines.child(
                            view()
                                .app_class(Some(SharedString::from(LOG_LINE)))
                                .child(
                                    text(format!("{:>2}", offset + 1))
                                        .accessibility_elements_hidden(true)
                                        .app_class(Some(SharedString::from(LOG_NUMBER))),
                                )
                                .child(
                                    text(line.clone())
                                        .app_class(Some(SharedString::from(LOG_TEXT))),
                                ),
                        );
                    }
                    let shown = log.len() - start;
                    let mut head = view().app_class(Some(SharedString::from(LOG_HEAD)));
                    head = head.child(text(if show_full {
                        format!("[i] Log · {} lines", log.len())
                    } else if log.len() > max_lines {
                        format!("[i] Last {max_lines} of {} lines · failure tail", log.len())
                    } else {
                        format!("[i] Log · {shown} lines")
                    }));
                    if log.len() > max_lines {
                        let toggle_id = id.clone();
                        let next_full = !show_full;
                        head = head.child(
                            button()
                                .label(Some(SharedString::from(if show_full {
                                    format!("Last {max_lines}")
                                } else {
                                    "Full log".to_owned()
                                })))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_press(move || {
                                    untracked(|| {
                                        if next_full {
                                            full_log.set(Some(toggle_id.clone()));
                                        } else if full_log.get().as_deref()
                                            == Some(toggle_id.as_str())
                                        {
                                            full_log.set(None);
                                        }
                                    });
                                }),
                        );
                    }
                    let mut block = view().app_class(Some(SharedString::from(LOG))).child(head);
                    if show_full && log.len() > max_lines {
                        block = block.child(
                            scroll()
                                .app_class(Some(SharedString::from(LOG_SCROLL)))
                                .child(lines),
                        );
                    } else {
                        block = block.child(lines);
                    }
                    wrapper = wrapper.child(block);
                }
                root = root.child(wrapper);
            }
            if disabled {
                root = root.child(
                    text(format!("[i] {disabled_reason}"))
                        .app_class(Some(SharedString::from(DISABLED))),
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
    registry.register::<ChecksList>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            ROOT,
            SUMMARY,
            SUMMARY_COUNT,
            SUMMARY_UNIT,
            SUMMARY_FAILED,
            SUMMARY_WAITING,
            SUMMARY_SKIPPED,
            ROW_WRAP,
            ROW,
            MARK_OK,
            MARK_BAD,
            MARK_WAIT,
            MARK_SKIP,
            NAME,
            NAME_SKIPPED,
            DURATION,
            REASON,
            SKIP_REASON,
            ACTIONS,
            LOG,
            LOG_HEAD,
            LOG_SCROLL,
            LOG_LINES,
            LOG_LINE,
            LOG_NUMBER,
            LOG_TEXT,
            ALL_PASSED,
            ALL_PASSED_TEXT,
            TITLE,
            DISABLED,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn tails_keep_the_last_lines() {
        assert_eq!(tail_start(2, 5), 0);
        assert_eq!(tail_start(5, 5), 0);
        assert_eq!(tail_start(12, 5), 7);
    }
}
