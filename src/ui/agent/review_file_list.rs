//! A git-free list of changed files with reviewed state, filters and sorting.

use nsh_core::Checked;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;

const ROOT: &str = "flex w-full min-w-0 flex-col bg-card font-mono text-foreground";
const HEADER: &str = "flex min-h-7 min-w-0 flex-row flex-wrap items-center gap-2 \
    px-2.5 py-1.5";
const TITLE: &str = "min-w-0 flex-1 truncate font-mono text-[11px] font-bold text-foreground";
const COUNT: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const COUNT_DONE: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums \
    text-accent-foreground";
const TOOLBAR: &str = "flex min-w-0 flex-row flex-wrap items-center gap-1.5 \
    px-2.5 py-1.5";
const FILTER: &str = "cursor-pointer border border-border bg-card px-1.5 py-0.5 font-mono \
    text-[11px] font-bold text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const FILTER_ON: &str = "cursor-pointer border border-foreground bg-foreground px-1.5 py-0.5 \
    font-mono text-[11px] font-bold text-background";
const SORT: &str = "ml-auto cursor-pointer border-0 bg-transparent p-0 font-mono text-[11px] \
    font-bold text-muted-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const SORT_ON: &str = "ml-auto cursor-pointer border-0 bg-transparent p-0 font-mono \
    text-[11px] font-bold text-accent-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const LIST: &str = "flex min-w-0 flex-col";
const ROW: &str = "flex min-h-7 min-w-0 flex-row items-center gap-1.5 \
    bg-transparent px-2.5 py-1.5 hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const ROW_SELECTED: &str = "border-l-2 border-l-primary bg-secondary";
const ROW_CURRENT: &str = "bg-secondary";
const ROW_OFF: &str = "bg-muted text-muted-foreground";
const CURSOR: &str = "w-3 shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const STATUS: &str = "w-3 shrink-0 font-mono text-[11px] font-bold";
const STATUS_M: &str = "text-accent-foreground";
const STATUS_A: &str = "text-foreground";
const STATUS_D: &str = "text-destructive";
const MAIN: &str = "flex min-w-0 flex-1 cursor-pointer flex-row items-center gap-2 \
    border-0 bg-transparent p-0 text-left focus-visible:outline-none";
const PATH: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-foreground";
const ADDED: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums text-accent-foreground";
const REMOVED: &str = "shrink-0 font-mono text-[11px] tabular-nums text-destructive";
const REVIEW: &str = "flex h-6 shrink-0 cursor-pointer items-center justify-center border \
    border-border bg-card px-1.5 font-mono text-[11px] font-bold text-muted-foreground \
    hover:border-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground \
    disabled:border-border";
const REVIEW_ON: &str = "flex h-6 shrink-0 cursor-pointer items-center justify-center border \
    border-primary bg-secondary px-1.5 font-mono text-[11px] font-bold text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground \
    disabled:border-border";
const EMPTY: &str = "flex min-h-12 items-center justify-center px-3 py-3 font-mono text-[11px] \
    text-muted-foreground";
const SKELETON_ROW: &str = "flex min-h-7 items-center gap-2 border-b border-border px-2.5 \
    last:border-b-0";
const SKELETON_BLOCK: &str = "h-2 flex-1 bg-muted";
const SKELETON_BLOCK_SHORT: &str = "h-2 w-12 shrink-0 bg-muted";
const SHIMMER: &str = "shrink-0";

/// How a file changed, supplied by the host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ReviewFileStatus {
    /// Modified.
    #[default]
    Modified,
    /// Added.
    Added,
    /// Deleted.
    Deleted,
}

impl ReviewFileStatus {
    fn letter(self) -> &'static str {
        match self {
            ReviewFileStatus::Modified => "M",
            ReviewFileStatus::Added => "A",
            ReviewFileStatus::Deleted => "D",
        }
    }

    fn class(self) -> &'static str {
        match self {
            ReviewFileStatus::Modified => STATUS_M,
            ReviewFileStatus::Added => STATUS_A,
            ReviewFileStatus::Deleted => STATUS_D,
        }
    }
}

/// One changed file.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ReviewFile {
    /// Stable identifier, usually the path.
    pub id: SharedString,
    /// Display path.
    pub path: SharedString,
    /// Change status.
    #[prop(default)]
    pub status: ReviewFileStatus,
    /// Lines added.
    #[prop(default)]
    pub added: u32,
    /// Lines removed.
    #[prop(default)]
    pub removed: u32,
    /// Marks the file currently open in the diff pane.
    #[prop(default)]
    pub current: bool,
    /// Last modification time, used for recent-first sorting.
    #[prop(skip_none)]
    pub mtime_ms: Option<f64>,
}

impl ReviewFile {
    /// A modified file row.
    pub fn new(id: impl Into<SharedString>, path: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            path: path.into(),
            status: ReviewFileStatus::Modified,
            added: 0,
            removed: 0,
            current: false,
            mtime_ms: None,
        }
    }

    /// Sets the file status.
    pub fn status(mut self, status: ReviewFileStatus) -> Self {
        self.status = status;
        self
    }

    /// Sets the added and removed line counts.
    pub fn lines(mut self, added: u32, removed: u32) -> Self {
        self.added = added;
        self.removed = removed;
        self
    }

    /// Marks the current file.
    pub fn current(mut self) -> Self {
        self.current = true;
        self
    }

    /// Sets the modification timestamp.
    pub fn mtime_ms(mut self, mtime_ms: f64) -> Self {
        self.mtime_ms = Some(mtime_ms);
        self
    }
}

/// The local filter shown by [`ReviewFileList`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ReviewFileFilter {
    /// Every provided file.
    #[default]
    All,
    /// Only files whose status is modified.
    Modified,
}

/// Props for [`ReviewFileList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReviewFileListProps {
    /// Changed files supplied by the host. The component never reads git.
    #[prop(default)]
    pub files: Prop<Vec<ReviewFile>>,
    /// Controlled reviewed ids.
    pub reviewed: Prop<Option<Vec<SharedString>>>,
    /// Initially reviewed ids when uncontrolled.
    #[prop(default)]
    pub default_reviewed: Prop<Vec<SharedString>>,
    /// Controlled selected id.
    pub selected: Prop<Option<SharedString>>,
    /// Initial selected id.
    pub default_selected: Prop<Option<SharedString>>,
    /// A change scan is in progress.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Blocks selection, review and filter changes.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Header title.
    pub title: Prop<Option<SharedString>>,
    /// Empty-state copy.
    pub empty_label: Prop<Option<SharedString>>,
    /// Spoken name for the file list.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ReviewFileList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReviewFileListEvent {
    /// A row was selected.
    #[args(id)]
    Select(SharedString),
    /// A row was opened (double press or Enter).
    #[args(id)]
    Open(SharedString),
    /// A file was marked reviewed or unreviewed.
    #[args(id, reviewed)]
    ReviewedChange(SharedString, bool),
    /// The secondary click or long press asked for a context menu.
    #[args(id)]
    ContextMenu(SharedString),
    /// The local filter changed.
    #[args(filter)]
    FilterChange(ReviewFileFilter),
    /// Recent-first sorting changed.
    #[args(recent_first)]
    SortChange(bool),
}

fn filtered_and_sorted(
    files: Vec<ReviewFile>,
    filter: ReviewFileFilter,
    recent_first: bool,
) -> Vec<ReviewFile> {
    let mut shown: Vec<ReviewFile> = files
        .into_iter()
        .filter(|file| filter == ReviewFileFilter::All || file.status == ReviewFileStatus::Modified)
        .collect();
    if recent_first {
        shown.sort_by(|a, b| {
            b.mtime_ms
                .unwrap_or(f64::NEG_INFINITY)
                .partial_cmp(&a.mtime_ms.unwrap_or(f64::NEG_INFINITY))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }
    shown
}

/// A review checklist that accepts files and callbacks instead of reading git.
#[component]
pub fn ReviewFileList(
    props: ReviewFileListProps,
    cx: Scope<ReviewFileListEvent>,
) -> impl IntoElement {
    let own_reviewed = signal(props.default_reviewed.get_untracked());
    let reviewed = computed(move || props.reviewed.get().unwrap_or_else(|| own_reviewed.get()));
    let own_selected = signal(props.default_selected.get_untracked());
    let selected = computed(move || props.selected.get().or_else(|| own_selected.get()));
    let filter = signal(ReviewFileFilter::All);
    let recent_first = signal(false);

    let shown =
        computed(move || filtered_and_sorted(props.files.get(), filter.get(), recent_first.get()));

    view()
        .role(AccessibilityRole::List)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            let files = props.files.get();
            let reviewed_now = reviewed.get();
            let reviewed_count = files
                .iter()
                .filter(|file| reviewed_now.contains(&file.id))
                .count();
            let total = files.len();
            let title = props
                .title
                .get()
                .unwrap_or_else(|| SharedString::from("Changes"));
            let mut header = view()
                .app_class(Some(SharedString::from(HEADER)))
                .child(text(title).app_class(Some(SharedString::from(TITLE))));
            if props.loading.get() {
                header = header.child(
                    view()
                        .app_class(Some(SharedString::from(SHIMMER)))
                        .child(crate::ui::agent::shimmer_label("Scanning changes")),
                );
            } else if total > 0 && reviewed_count == total {
                header = header.child(
                    text(format!("[OK] {total} files · all reviewed"))
                        .app_class(Some(SharedString::from(COUNT_DONE))),
                );
            } else {
                header = header.child(
                    text(format!("{total} files · {reviewed_count} reviewed"))
                        .app_class(Some(SharedString::from(COUNT))),
                );
            }
            Some(header.into_element())
        }))
        .child(dynamic(move || {
            if props.files.get().is_empty() && !props.loading.get() {
                return None;
            }
            let disabled = props.disabled.get();
            let active_filter = filter.get();
            let active_sort = recent_first.get();
            let mut toolbar = view().app_class(Some(SharedString::from(TOOLBAR)));
            for (value, label) in [
                (ReviewFileFilter::All, "All"),
                (ReviewFileFilter::Modified, "Modified"),
            ] {
                let on = active_filter == value;
                toolbar = toolbar.child(
                    view()
                        .role(AccessibilityRole::Button)
                        .label(format!("Filter {label}"))
                        .disabled(disabled)
                        .focusable(!disabled)
                        .accessibility_state(move || AccessibilityState {
                            pressed: Some(if on { Checked::True } else { Checked::False }),
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(if on {
                            FILTER_ON
                        } else {
                            FILTER
                        })))
                        .on_press(move |_: &()| {
                            if untracked(|| props.disabled.get()) {
                                return;
                            }
                            untracked(|| filter.set(value));
                            cx.emit(ReviewFileListEvent::FilterChange(value));
                        })
                        .child(text(label)),
                );
            }
            toolbar = toolbar.child(
                view()
                    .role(AccessibilityRole::Button)
                    .label("Sort by most recent")
                    .disabled(disabled)
                    .focusable(!disabled)
                    .accessibility_state(move || AccessibilityState {
                        pressed: Some(if active_sort {
                            Checked::True
                        } else {
                            Checked::False
                        }),
                        ..AccessibilityState::default()
                    })
                    .app_class(Some(SharedString::from(if active_sort {
                        SORT_ON
                    } else {
                        SORT
                    })))
                    .on_press(move |_: &()| {
                        if untracked(|| props.disabled.get()) {
                            return;
                        }
                        let next = !recent_first.get_untracked();
                        untracked(|| recent_first.set(next));
                        cx.emit(ReviewFileListEvent::SortChange(next));
                    })
                    .child(text(if active_sort {
                        ":: Recent first · on"
                    } else {
                        ":: Recent first"
                    })),
            );
            Some(toolbar.into_element())
        }))
        .child(dynamic(move || {
            let files = shown.get();
            let loading = props.loading.get();
            if files.is_empty() {
                if loading {
                    let mut skeleton = view().flex_col();
                    for _ in 0..3 {
                        skeleton = skeleton.child(
                            view()
                                .accessibility_elements_hidden(true)
                                .app_class(Some(SharedString::from(SKELETON_ROW)))
                                .child(view().app_class(Some(SharedString::from(
                                    "h-2 w-3 shrink-0 bg-muted",
                                ))))
                                .child(view().app_class(Some(SharedString::from(SKELETON_BLOCK))))
                                .child(
                                    view()
                                        .app_class(Some(SharedString::from(SKELETON_BLOCK_SHORT))),
                                ),
                        );
                    }
                    return Some(skeleton.into_element());
                }
                let empty = props
                    .empty_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("No changes in this session"));
                return Some(
                    text(empty)
                        .app_class(Some(SharedString::from(EMPTY)))
                        .into_element(),
                );
            }
            let disabled = props.disabled.get();
            let reviewed_now = reviewed.get();
            let selected_now = selected.get();
            let terminal = !Dialect::current().has_pixel();
            let mut list = view().app_class(Some(SharedString::from(LIST)));
            for file in files {
                let id = file.id.clone();
                let id_for_press = id.clone();
                let id_for_review = id.clone();
                let id_for_key = id.clone();
                let id_for_context = id.clone();
                let id_for_context_key = id.clone();
                let id_for_long = id.clone();
                let is_reviewed = reviewed_now.contains(&file.id);
                let is_selected = selected_now.as_deref() == Some(file.id.as_str());
                let path_display = if terminal {
                    Dialect::terminal().truncate_tail(file.path.as_str(), 48)
                } else {
                    Dialect::current().truncate_tail(file.path.as_str(), 56)
                };
                let row = view()
                    .role(AccessibilityRole::Group)
                    .label(format!(
                        "{} {}, +{} -{}, {}",
                        file.status.letter(),
                        file.path,
                        file.added,
                        file.removed,
                        if is_reviewed {
                            "reviewed"
                        } else {
                            "unreviewed"
                        }
                    ))
                    .focusable(!disabled)
                    .accessibility_state(move || AccessibilityState {
                        selected: is_selected,
                        disabled,
                        ..AccessibilityState::default()
                    })
                    .app_class(move || {
                        Some(cn([
                            ROW,
                            if is_selected {
                                ROW_SELECTED
                            } else if file.current {
                                ROW_CURRENT
                            } else {
                                ""
                            },
                            if disabled { ROW_OFF } else { "" },
                        ]))
                    })
                    .on_context_menu(move |_: &ContextMenuEvent| {
                        if !untracked(|| props.disabled.get()) {
                            cx.emit(ReviewFileListEvent::ContextMenu(id_for_context.clone()));
                        }
                    })
                    .on_long_press(move |_: &PressEvent| {
                        if !untracked(|| props.disabled.get()) {
                            cx.emit(ReviewFileListEvent::ContextMenu(id_for_long.clone()));
                        }
                    })
                    .on_key_down(move |event: &KeyEvent| {
                        if event.is_composing || disabled {
                            return;
                        }
                        let open = event.key.as_str() == "Enter"
                            || (event.key.as_str() == " " && !event.modifiers.ctrl);
                        let context = event.key.as_str() == "ContextMenu"
                            || (event.key.as_str() == "F10" && event.modifiers.shift);
                        if open {
                            if untracked(|| props.selected.get()).is_none() {
                                untracked(|| own_selected.set(Some(id_for_key.clone())));
                            }
                            cx.emit(ReviewFileListEvent::Open(id_for_key.clone()));
                        } else if context {
                            cx.emit(ReviewFileListEvent::ContextMenu(id_for_context_key.clone()));
                        }
                    })
                    .child(
                        view()
                            .accessibility_elements_hidden(true)
                            .app_class(Some(SharedString::from(CURSOR)))
                            .child(text(if is_selected || file.current {
                                "▸"
                            } else {
                                " "
                            })),
                    )
                    .child(
                        view()
                            .accessibility_elements_hidden(true)
                            .app_class(Some(cn([STATUS, file.status.class()])))
                            .child(text(file.status.letter())),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(format!("Open {}", file.path))
                            .disabled(disabled)
                            .focusable(!disabled)
                            .app_class(Some(SharedString::from(MAIN)))
                            .on_press(move |event: &PressEvent| {
                                if untracked(|| props.disabled.get()) {
                                    return;
                                }
                                if untracked(|| props.selected.get()).is_none() {
                                    untracked(|| own_selected.set(Some(id_for_press.clone())));
                                }
                                if event.clicks >= 2 {
                                    cx.emit(ReviewFileListEvent::Open(id_for_press.clone()));
                                } else {
                                    cx.emit(ReviewFileListEvent::Select(id_for_press.clone()));
                                }
                            })
                            .child(text(path_display).app_class(Some(SharedString::from(PATH))))
                            .child(
                                text(format!("+{}", file.added))
                                    .app_class(Some(SharedString::from(ADDED))),
                            )
                            .child(
                                text(format!("−{}", file.removed))
                                    .app_class(Some(SharedString::from(REMOVED))),
                            ),
                    )
                    .child(
                        view()
                            .role(AccessibilityRole::Checkbox)
                            .label(if is_reviewed {
                                format!("Mark {} unreviewed", file.path)
                            } else {
                                format!("Mark {} reviewed", file.path)
                            })
                            .disabled(disabled)
                            .focusable(!disabled)
                            .accessibility_state(move || AccessibilityState {
                                checked: Some(if is_reviewed {
                                    Checked::True
                                } else {
                                    Checked::False
                                }),
                                disabled,
                                ..AccessibilityState::default()
                            })
                            .app_class(Some(SharedString::from(if is_reviewed {
                                REVIEW_ON
                            } else {
                                REVIEW
                            })))
                            .on_press(move |_: &()| {
                                if untracked(|| props.disabled.get()) {
                                    return;
                                }
                                let mut next = reviewed.get_untracked();
                                let now_reviewed = !next.contains(&id_for_review);
                                if now_reviewed {
                                    next.push(id_for_review.clone());
                                } else {
                                    next.retain(|value| value != &id_for_review);
                                }
                                if props.reviewed.get_untracked().is_none() {
                                    untracked(|| own_reviewed.set(next));
                                }
                                cx.emit(ReviewFileListEvent::ReviewedChange(
                                    id_for_review.clone(),
                                    now_reviewed,
                                ));
                            })
                            .child(text(if is_reviewed { "[✓]" } else { "[ ]" })),
                    );
                list = list.child(row);
            }
            Some(list.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ReviewFileList>();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Vec<ReviewFile> {
        vec![
            ReviewFile::new("old", "src/old.rs")
                .lines(2, 1)
                .mtime_ms(10.0),
            ReviewFile::new("new", "src/new.rs")
                .status(ReviewFileStatus::Added)
                .lines(8, 0)
                .mtime_ms(20.0),
            ReviewFile::new("gone", "src/gone.rs")
                .status(ReviewFileStatus::Deleted)
                .lines(0, 6)
                .mtime_ms(30.0),
        ]
    }

    #[test]
    fn modified_filter_excludes_added_and_deleted() {
        let shown = filtered_and_sorted(files(), ReviewFileFilter::Modified, false);
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].id.as_str(), "old");
    }

    #[test]
    fn recent_first_sorts_stable_by_mtime() {
        let shown = filtered_and_sorted(files(), ReviewFileFilter::All, true);
        let ids: Vec<&str> = shown.iter().map(|file| file.id.as_str()).collect();
        assert_eq!(ids, ["gone", "new", "old"]);
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            HEADER,
            TITLE,
            COUNT,
            COUNT_DONE,
            TOOLBAR,
            FILTER,
            FILTER_ON,
            SORT,
            SORT_ON,
            LIST,
            ROW,
            ROW_SELECTED,
            ROW_CURRENT,
            ROW_OFF,
            CURSOR,
            STATUS,
            STATUS_M,
            STATUS_A,
            STATUS_D,
            MAIN,
            PATH,
            ADDED,
            REMOVED,
            REVIEW,
            REVIEW_ON,
            EMPTY,
            SKELETON_ROW,
            SKELETON_BLOCK,
            SKELETON_BLOCK_SHORT,
            SHIMMER,
            "h-2 w-3 shrink-0 bg-muted",
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
