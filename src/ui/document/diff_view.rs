//! A square terminal diff view on `nsh/base`, with a bounded viewport,
//! toolbar scopes, per-file review, hunk actions and a parse-failure fallback.

use nsh_core::Checked;
use nsh_core::LiveRegion;
use nsh_core::prelude::*;

pub use nsh_base::{
    DiffAnnotation, DiffChange, DiffDecoration, DiffExpand, DiffFile, DiffFileStatus, DiffHunk,
    DiffHunkBounds, DiffIndicators, DiffInline, DiffLayout, DiffLine, DiffLineRange, DiffSeparator,
    DiffSide, DiffStats, DiffViewApi, DiffViewClasses, DiffViewPart, DiffViewStyles,
};

use super::diff_patch::validate_patch;
use crate::cn::cn;
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::foundation::dialect::Dialect;

const ROOT: &str = "relative flex w-full min-w-0 flex-col overflow-hidden border border-border \
    rounded-none bg-card font-mono text-foreground";
const ROOT_INVALID: &str = "border-destructive";
const VIEW: &str = "min-h-0 w-full flex-auto";
const ERROR: &str = "flex min-h-0 w-full min-w-0 flex-col gap-2 p-3";
const ERROR_TITLE: &str = "font-mono text-[13px] font-bold text-destructive";
const ERROR_BODY: &str = "font-mono text-[13px] leading-relaxed text-foreground";

const TOOLBAR: &str = "flex min-w-0 flex-row flex-wrap items-center gap-1.5 border-b \
    border-border bg-background px-2 py-1.5";
const SCOPE: &str = "cursor-pointer border border-border bg-card px-2 py-1 font-mono \
    text-[11px] font-bold text-muted-foreground hover:border-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const SCOPE_ON: &str = "cursor-pointer border border-foreground bg-foreground px-2 py-1 \
    font-mono text-[11px] font-bold text-background \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const REVIEW_COUNT: &str = "ml-auto shrink-0 font-mono text-[11px] tabular-nums \
    text-muted-foreground";
const CONFLICT: &str = "flex min-w-0 flex-row items-center gap-2 border-b border-border \
    border-l-2 border-l-destructive bg-background px-3 py-1.5 font-mono text-[11px] \
    font-bold text-destructive";
const HEADER: &str = "flex h-6 min-w-0 flex-row items-center gap-0 border-b border-border \
    bg-secondary";
const HEADER_MAIN: &str = "flex h-6 min-w-0 flex-1 cursor-pointer flex-row items-center gap-2 \
    border-0 bg-transparent px-2 text-left font-mono text-[11px] text-foreground \
    hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const HEADER_TWIST: &str = "w-3 shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const HEADER_PATH: &str = "min-w-0 flex-1 truncate font-mono text-[11px] font-bold \
    text-foreground";
const HEADER_STATUS: &str = "shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const HEADER_ADDED: &str =
    "shrink-0 font-mono text-[11px] font-bold tabular-nums text-accent-foreground";
const HEADER_REMOVED: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums \
    text-destructive";
const REVIEW: &str = "flex h-6 shrink-0 cursor-pointer items-center justify-center \
    border-0 border-l border-border bg-card px-2 font-mono text-[11px] font-bold \
    text-muted-foreground hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const REVIEW_ON: &str = "flex h-6 shrink-0 cursor-pointer items-center justify-center \
    border-0 border-l border-border bg-secondary px-2 font-mono text-[11px] font-bold \
    text-accent-foreground hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const HUNK_ACTIONS: &str = "flex shrink-0 flex-row items-center gap-1 border-l border-border \
    bg-background px-1";
const HUNK_BUTTON: &str = "h-6 px-1.5 text-[11px]";
const SEPARATOR: &str = "flex h-full min-w-0 flex-row items-center bg-muted px-2 font-mono \
    text-[11px] text-muted-foreground";
const SEPARATOR_ACTION: &str = "flex h-full min-w-0 cursor-pointer flex-row items-center \
    bg-muted px-2 font-mono text-[11px] text-muted-foreground hover:text-foreground";
const SUMMARY: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 border-t border-border \
    bg-background px-3 py-1.5 font-mono text-[11px] text-muted-foreground";

/// The props of [`DiffView`]. All `nsh/base` diff props keep their names,
/// defaults and meanings; `maxHeight` bounds the viewport and `onParseError`
/// reports a malformed `patch`.
#[derive(Clone, Copy, PartialEq, Props)]
pub struct DiffViewProps {
    /// The old text.
    pub old_value: Prop<Option<SharedString>>,
    /// The new text.
    pub new_value: Prop<Option<SharedString>>,
    /// A unified diff (`git diff`, `diff -u`), shown without the files:
    /// its hunks' lines, numbered as in the files, each hunk under its
    /// header, each file of several under a file header
    /// (`renderFileHeader`). Used when `oldValue` and `newValue` are not
    /// set.
    pub patch: Prop<Option<SharedString>>,
    /// The language, as the editor's `language` (a name, an extension or a
    /// file name); default plain text (with a `patch`, its file's).
    pub language: Prop<Option<SharedString>>,
    /// Whitespace changes do not count (default false): lines that differ
    /// only in whitespace are unchanged. A line break is not whitespace
    /// here: a missing final line break still differs.
    #[prop(default)]
    pub ignore_whitespace: Prop<bool>,
    /// Side by side (default) or one over the other.
    #[prop(default)]
    pub layout: Prop<DiffLayout>,
    /// What is highlighted within changed lines.
    #[prop(default)]
    pub inline: Prop<DiffInline>,
    /// How changed lines are marked beside their numbers.
    #[prop(default = DiffIndicators::Classic)]
    pub indicators: Prop<DiffIndicators>,
    /// Unchanged lines shown around each change (default 3).
    #[prop(default = 3)]
    pub context_lines: Prop<u32>,
    /// Every unchanged line shows: nothing is collapsed.
    #[prop(default)]
    pub expand_all: Prop<bool>,
    /// The line numbers (default true).
    #[prop(default = true)]
    pub line_numbers: Prop<bool>,
    /// Changed lines are tinted (default true).
    #[prop(default = true)]
    pub background: Prop<bool>,
    /// The font family (default the theme's `font-mono`, else the
    /// system's monospaced font).
    pub font_family: Prop<Option<SharedString>>,
    /// The font size, in points (default 13).
    #[prop(default = Points(13.0))]
    pub font_size: Prop<Points>,
    /// The height of a row, in points (default 20; in a terminal a row is
    /// one Cell, whatever this is).
    #[prop(default = Points(20.0))]
    pub line_height: Prop<Points>,
    /// The separators of collapsed lines, drawn by the app (by default a
    /// row of `⋯` and the count, which expands them all when pressed).
    pub render_separator: Prop<Option<Renderer<DiffSeparator>>>,
    /// Actions on a change (Revert, Keep), drawn by the app at the top
    /// right of each change in view; they call the ref's `revertHunk` /
    /// `acceptHunk` with the hunk's `index`.
    pub render_hunk_actions: Prop<Option<Renderer<DiffHunk>>>,
    /// Classes of the view's parts, after their own styles.
    #[prop(default)]
    pub classes: Prop<DiffViewClasses>,
    /// Inline styles of the view's parts, over their classes.
    #[prop(default)]
    pub styles: Prop<DiffViewStyles>,
    /// Long lines wrap at the side's width, rather than scrolling
    /// sideways; a split row is as tall as its taller side.
    #[prop(default)]
    pub soft_wrap: Prop<bool>,
    /// Extra space around the diff content in its scroll view.
    #[prop(default)]
    pub content_inset: Prop<EdgeInsets>,
    /// A tap on code selects that line just like a tap in the gutter and
    /// emits `onLineNumberPress`. Text selection still owns long presses.
    #[prop(default)]
    pub select_line_on_press: Prop<bool>,
    /// The app's content under lines (review comments), each drawn by
    /// `renderAnnotation`.
    #[prop(default)]
    pub annotations: Prop<Vec<DiffAnnotation>>,
    /// The content of an annotation, across its line's side under the
    /// line, as tall as it lays out.
    pub render_annotation: Prop<Option<Renderer<DiffAnnotation>>>,
    /// The app's control to add an annotation (a `+`), at the right of the
    /// gutter of the line the pointer is over and of the last selected
    /// line.
    pub render_add_annotation: Prop<Option<Renderer<DiffLineRange>>>,
    /// The header above each file of a `patch`, drawn by the app across
    /// the view, one row tall.
    pub render_file_header: Prop<Option<Renderer<DiffFile>>>,
    /// Ranges of either side's text the app styles.
    #[prop(default)]
    pub decorations: Prop<Vec<DiffDecoration>>,
    /// The built-in syntax highlighting (default true).
    #[prop(default = true)]
    pub highlighting: Prop<bool>,
    /// The tallest the viewport grows, in points, before its rows scroll.
    pub max_height: Prop<Option<Points>>,
    /// Caller-supplied scope labels, such as `All`, `Committed`, `Base`.
    #[prop(default)]
    pub toolbar_tabs: Prop<Vec<SharedString>>,
    /// Controlled active toolbar scope.
    pub active_tab: Prop<Option<SharedString>>,
    /// Initial active toolbar scope.
    pub default_tab: Prop<Option<SharedString>>,
    /// Controlled reviewed file paths.
    pub reviewed_files: Prop<Option<Vec<SharedString>>>,
    /// Initial reviewed file paths.
    #[prop(default)]
    pub default_reviewed_files: Prop<Vec<SharedString>>,
    /// Enables the per-file reviewed bar and mark.
    #[prop(default)]
    pub show_reviewed: Prop<bool>,
    /// Renders built-in Accept and Reject buttons on each hunk.
    #[prop(default)]
    pub show_hunk_actions: Prop<bool>,
    /// Accept action copy.
    pub accept_label: Prop<Option<SharedString>>,
    /// Reject action copy.
    pub reject_label: Prop<Option<SharedString>>,
    /// Content below the diff, inside the card.
    pub summary_strip: Prop<Option<Slot>>,
}

fn parse_error(props: &DiffViewProps) -> Option<SharedString> {
    if props.old_value.get().is_none() && props.new_value.get().is_none() {
        let patch = props.patch.get()?;
        if let Err(message) = validate_patch(&patch) {
            return Some(SharedString::from(message));
        }
    }
    None
}

fn patch_hunk_headers(patch: Option<&str>) -> Vec<SharedString> {
    patch.map_or_else(Vec::new, |text| {
        text.lines()
            .filter(|line| line.starts_with("@@ ") && line.contains(" @@"))
            .map(|line| SharedString::from(line.trim().to_owned()))
            .collect()
    })
}

fn has_conflict_markers(patch: Option<&SharedString>) -> bool {
    patch.is_some_and(|patch| {
        patch.lines().any(|line| {
            line.starts_with("<<<<<<<")
                || line.starts_with("=======")
                || line.starts_with(">>>>>>>")
        })
    })
}

fn apply_height(
    style: nsh_core::element::StyleRefinement,
    max: Option<Points>,
) -> nsh_core::element::StyleRefinement {
    match max {
        Some(max) => style.max_h(px(max.0.max(0.0))).min_h(px(0.0)),
        None => style.min_h(px(192.0)),
    }
}

fn file_status_word(status: DiffFileStatus) -> &'static str {
    match status {
        DiffFileStatus::Added => "A",
        DiffFileStatus::Deleted => "D",
        DiffFileStatus::Modified => "M",
        DiffFileStatus::Renamed => "R",
        DiffFileStatus::Copied => "C",
    }
}

/// The events of [`DiffView`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DiffViewEvent {
    /// A change was reverted or kept (`revertHunk`, `acceptHunk`): the
    /// texts now. Set them as `oldValue` and `newValue`.
    #[args(change)]
    Change(DiffChange),
    /// A line number was pressed (a comment's place).
    #[args(line)]
    LineNumberPress(DiffLine),
    /// The texts were diffed: the lines added and deleted and the changes.
    #[args(stats)]
    StatsChange(DiffStats),
    /// The lines selected on the line numbers changed.
    #[args(range)]
    LineSelectionChange(Option<DiffLineRange>),
    /// A file of the patch was collapsed or expanded.
    #[args(file)]
    FileToggle(DiffFile),
    /// The rows scrolled, or the viewport or the rows changed size.
    #[args(offset, content_size, size)]
    Scroll(Point<Points>, Size<Points>, Size<Points>),
    /// Where the changes are in the rows changed.
    #[args(hunk_bounds)]
    HunkBoundsChange(Vec<DiffHunkBounds>),
    /// A unified `patch` failed structural validation.
    #[args(message)]
    ParseError(SharedString),
    /// A toolbar scope tab was pressed.
    #[args(scope)]
    ScopeChange(SharedString),
    /// A file's reviewed state changed.
    #[args(path, reviewed)]
    ReviewChange(SharedString, bool),
    /// A hunk was accepted.
    #[args(path, index)]
    HunkAccept(SharedString, u32),
    /// A hunk was rejected.
    #[args(path, index)]
    HunkReject(SharedString, u32),
}

impl From<nsh_base::DiffViewEvent> for DiffViewEvent {
    fn from(event: nsh_base::DiffViewEvent) -> Self {
        match event {
            nsh_base::DiffViewEvent::Change(change) => Self::Change(change),
            nsh_base::DiffViewEvent::LineNumberPress(line) => Self::LineNumberPress(line),
            nsh_base::DiffViewEvent::StatsChange(stats) => Self::StatsChange(stats),
            nsh_base::DiffViewEvent::LineSelectionChange(range) => Self::LineSelectionChange(range),
            nsh_base::DiffViewEvent::FileToggle(file) => Self::FileToggle(file),
            nsh_base::DiffViewEvent::Scroll(offset, content_size, size) => {
                Self::Scroll(offset, content_size, size)
            }
            nsh_base::DiffViewEvent::HunkBoundsChange(bounds) => Self::HunkBoundsChange(bounds),
        }
    }
}

fn plain_patch_name(raw: &str) -> Option<String> {
    let name = raw.split('\t').next().unwrap_or(raw).trim_end();
    if name.is_empty() || name == "/dev/null" {
        return None;
    }
    Some(name.to_string())
}

/// The path of `file` in a git or plain unified patch, matching the path the
/// diff view shows in its file header.
fn patch_file_path(patch: &str, target: u32) -> Option<SharedString> {
    let lines: Vec<&str> = patch.lines().collect();
    let mut index = 0u32;
    let mut git = false;
    let mut has_hunks = false;
    let mut current: Option<String> = None;
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some(names) = line.strip_prefix("diff --git ") {
            git = true;
            has_hunks = false;
            current = names.rfind(" b/").map(|at| names[at + 3..].to_string());
            if index == target {
                return current.map(SharedString::from);
            }
            index += 1;
        } else if line.starts_with("--- ")
            && lines
                .get(i + 1)
                .is_some_and(|next| next.starts_with("+++ "))
        {
            let next = lines[i + 1];
            if !git || has_hunks {
                git = false;
                has_hunks = false;
                current = plain_patch_name(&next[4..]);
                if index == target {
                    return current.map(SharedString::from);
                }
                index += 1;
            } else if current.is_none() {
                current = plain_patch_name(&next[4..])
                    .map(|name| name.strip_prefix("b/").unwrap_or(&name).to_string());
                if index == target {
                    return current.map(SharedString::from);
                }
            }
            i += 1;
        } else if line.starts_with("@@ ") {
            has_hunks = true;
        }
        i += 1;
    }
    None
}

/// A square terminal diff with toolbar scopes, per-file reviewed state,
/// hunk actions, a narrow-terminal unified fallback and parse reporting.
#[component]
pub fn DiffView(props: DiffViewProps, cx: Scope<DiffViewEvent>) -> impl IntoElement {
    let diff_ref = component_ref::<nsh_base::DiffView>();
    let error = computed(move || parse_error(&props));
    let last_error = std::cell::RefCell::new(None::<SharedString>);
    effect(move || {
        let now = error.get();
        let mut last = last_error.borrow_mut();
        if *last != now {
            *last = now.clone();
            if let Some(message) = now {
                untracked(|| cx.emit(DiffViewEvent::ParseError(message)));
            }
        }
    });

    let own_tab = signal(
        props
            .default_tab
            .get_untracked()
            .or_else(|| props.toolbar_tabs.get_untracked().first().cloned()),
    );
    let active_tab = computed(move || props.active_tab.get().or_else(|| own_tab.get()));
    let own_reviewed = signal(props.default_reviewed_files.get_untracked());
    let reviewed = computed(move || {
        props
            .reviewed_files
            .get()
            .unwrap_or_else(|| own_reviewed.get())
    });
    let measured_width = signal(f32::INFINITY);
    let terminal = !Dialect::current().has_pixel();
    let effective_layout = computed(move || {
        let requested = props.layout.get();
        if terminal && requested == DiffLayout::Split && measured_width.get().is_finite() {
            let columns = Dialect::terminal().columns(Points(measured_width.get()));
            if columns < 80 {
                return DiffLayout::Unified;
            }
        }
        requested
    });

    let diff_ref_for_actions = diff_ref;
    let file_header_renderer = props.render_file_header.get_untracked().or_else(|| {
        props.show_reviewed.get_untracked().then(|| {
            Renderer::new(move |file: &DiffFile| {
                let reviewed_now = reviewed.get();
                let is_reviewed = reviewed_now.contains(&file.path);
                let path_for_toggle = file.path.clone();
                let path_for_review = file.path.clone();
                let current_ref = diff_ref_for_actions;
                view()
                    .app_class(Some(SharedString::from(HEADER)))
                    .child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(if file.collapsed {
                                format!("Expand {}", file.path)
                            } else {
                                format!("Collapse {}", file.path)
                            })
                            .focusable(true)
                            .app_class(Some(SharedString::from(HEADER_MAIN)))
                            .on_press(move |_: &()| {
                                if let Some(api) = current_ref.api::<DiffViewApi>() {
                                    api.toggle_file(path_for_toggle.to_string());
                                }
                            })
                            .child(
                                text(if file.collapsed { "▸" } else { "▾" })
                                    .app_class(Some(SharedString::from(HEADER_TWIST))),
                            )
                            .child(
                                text(file.path.clone())
                                    .app_class(Some(SharedString::from(HEADER_PATH))),
                            )
                            .child(
                                text(file_status_word(file.status))
                                    .app_class(Some(SharedString::from(HEADER_STATUS))),
                            )
                            .child(
                                text(format!("+{}", file.added))
                                    .app_class(Some(SharedString::from(HEADER_ADDED))),
                            )
                            .child(
                                text(format!("−{}", file.deleted))
                                    .app_class(Some(SharedString::from(HEADER_REMOVED))),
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
                            .focusable(true)
                            .accessibility_state(move || AccessibilityState {
                                checked: Some(if is_reviewed {
                                    Checked::True
                                } else {
                                    Checked::False
                                }),
                                ..AccessibilityState::default()
                            })
                            .app_class(Some(SharedString::from(if is_reviewed {
                                REVIEW_ON
                            } else {
                                REVIEW
                            })))
                            .on_press(move |_: &()| {
                                let mut next = reviewed.get_untracked();
                                let now_reviewed = !next.contains(&path_for_review);
                                if now_reviewed {
                                    next.push(path_for_review.clone());
                                } else {
                                    next.retain(|path| path != &path_for_review);
                                }
                                if props.reviewed_files.get_untracked().is_none() {
                                    untracked(|| own_reviewed.set(next));
                                }
                                cx.emit(DiffViewEvent::ReviewChange(
                                    path_for_review.clone(),
                                    now_reviewed,
                                ));
                            })
                            .child(text(if is_reviewed {
                                "[✓] reviewed"
                            } else {
                                "[ ] review"
                            })),
                    )
                    .into_element()
            })
        })
    });
    let hunk_actions_renderer = props.render_hunk_actions.get_untracked().or_else(|| {
        props.show_hunk_actions.get_untracked().then(|| {
            Renderer::new(move |hunk: &DiffHunk| {
                let path = props
                    .patch
                    .get()
                    .and_then(|patch| patch_file_path(patch.as_str(), hunk.file))
                    .unwrap_or_else(|| SharedString::from(format!("file {}", hunk.file)));
                let accept = props
                    .accept_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Accept"));
                let reject = props
                    .reject_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Reject"));
                let index = hunk.index;
                let file = hunk.file;
                let accept_path = path.clone();
                let reject_path = path.clone();
                view()
                    .app_class(Some(SharedString::from(HUNK_ACTIONS)))
                    .child(
                        button()
                            .label(Some(accept))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .app_class(Some(SharedString::from(HUNK_BUTTON)))
                            .on_press(move || {
                                if let Some(api) = diff_ref_for_actions.api::<DiffViewApi>() {
                                    api.accept_hunk(index);
                                }
                                cx.emit(DiffViewEvent::HunkAccept(accept_path.clone(), index));
                            }),
                    )
                    .child(
                        button()
                            .label(Some(reject))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .app_class(Some(SharedString::from(HUNK_BUTTON)))
                            .on_press(move || {
                                if let Some(api) = diff_ref_for_actions.api::<DiffViewApi>() {
                                    api.revert_hunk(index);
                                }
                                cx.emit(DiffViewEvent::HunkReject(reject_path.clone(), index));
                            }),
                    )
                    .into_element()
            })
        })
    });
    let separator_renderer = props.render_separator.get_untracked().or_else(|| {
        let patch = props.patch;
        let sep_ref = diff_ref;
        Some(Renderer::new(move |separator: &DiffSeparator| {
            let expandable = separator.lines > 0;
            let label = if expandable {
                SharedString::from(format!("⋯ {}", separator.lines))
            } else {
                patch_hunk_headers(patch.get().as_deref())
                    .get(separator.gap as usize)
                    .cloned()
                    .or_else(|| separator.header.clone())
                    .unwrap_or_else(|| SharedString::from("@@"))
            };
            let gap = separator.gap;
            let lines = separator.lines;
            let mut row = view()
                .app_class(Some(SharedString::from(if expandable {
                    SEPARATOR_ACTION
                } else {
                    SEPARATOR
                })))
                .child(text(label));
            if expandable {
                row = row.on_press(move |_: &()| {
                    if let Some(api) = sep_ref.api::<DiffViewApi>() {
                        api.expand(gap, None, Some(lines));
                    }
                });
            }
            row
        }))
    });

    view()
        .app_class(move || {
            Some(cn([
                ROOT,
                if error.get().is_some() {
                    ROOT_INVALID
                } else {
                    ""
                },
            ]))
        })
        .style_with(move |style| apply_height(style, props.max_height.get()))
        .on_layout(move |frame: &Bounds<Points>| {
            let width = frame.size.width.0;
            if (measured_width.get_untracked() - width).abs() > 0.5 {
                untracked(|| measured_width.set(width));
            }
        })
        .child(dynamic(move || {
            if error.get().is_some() {
                return None;
            }
            let tabs = props.toolbar_tabs.get();
            let has_content = props.old_value.get().is_some()
                || props.new_value.get().is_some()
                || props
                    .patch
                    .get()
                    .is_some_and(|patch| !patch.trim().is_empty());
            if tabs.is_empty() || !has_content {
                return None;
            }
            let current = active_tab.get();
            let mut toolbar = view().app_class(Some(SharedString::from(TOOLBAR)));
            for tab in tabs {
                let selected = current.as_deref() == Some(tab.as_str());
                let id = tab.clone();
                toolbar = toolbar.child(
                    view()
                        .role(AccessibilityRole::Tab)
                        .label(tab.clone())
                        .focusable(true)
                        .accessibility_state(move || AccessibilityState {
                            selected,
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(if selected {
                            SCOPE_ON
                        } else {
                            SCOPE
                        })))
                        .on_press(move |_: &()| {
                            if props.active_tab.get_untracked().is_none() {
                                untracked(|| own_tab.set(Some(id.clone())));
                            }
                            cx.emit(DiffViewEvent::ScopeChange(id.clone()));
                        })
                        .child(text(tab)),
                );
            }
            let stats = props
                .reviewed_files
                .get()
                .unwrap_or_else(|| own_reviewed.get());
            if props.show_reviewed.get() {
                let patch = props.patch.get();
                let total = patch.as_deref().map_or(0, |patch| {
                    patch
                        .lines()
                        .filter(|line| line.starts_with("diff --git "))
                        .count()
                });
                let total = if total == 0 && has_content { 1 } else { total };
                toolbar = toolbar.child(
                    text(format!("{}/{} reviewed", stats.len().min(total), total))
                        .app_class(Some(SharedString::from(REVIEW_COUNT))),
                );
            }
            Some(toolbar.into_element())
        }))
        .child(dynamic(move || {
            if error.get().is_some() {
                return None;
            }
            has_conflict_markers(props.patch.get().as_ref()).then(|| {
                view()
                    .role(AccessibilityRole::Alert)
                    .accessibility_live_region(|| LiveRegion::Assertive)
                    .app_class(Some(SharedString::from(CONFLICT)))
                    .child(text(
                        "[!] Conflict markers detected · resolve before accepting",
                    ))
                    .into_element()
            })
        }))
        .child(
            when(
                move || error.get().is_some(),
                move || {
                    let error = error;
                    view()
                        .role(AccessibilityRole::Alert)
                        .accessibility_live_region(|| LiveRegion::Assertive)
                        .app_class(Some(SharedString::from(ERROR)))
                        .child(
                            text("[ERR] DIFF UNAVAILABLE")
                                .app_class(Some(SharedString::from(ERROR_TITLE))),
                        )
                        .child(
                            text(move || match error.get() {
                                Some(message) => SharedString::from(format!(
                                    "Could not parse this unified diff: {message}"
                                )),
                                None => SharedString::default(),
                            })
                            .app_class(Some(SharedString::from(ERROR_BODY))),
                        )
                },
            )
            .otherwise(move || {
                let base_props = nsh_base::DiffViewProps {
                    old_value: props.old_value,
                    new_value: props.new_value,
                    patch: props.patch,
                    language: props.language,
                    ignore_whitespace: props.ignore_whitespace,
                    layout: Prop::bind(move || effective_layout.get()),
                    inline: props.inline,
                    indicators: props.indicators,
                    context_lines: props.context_lines,
                    expand_all: props.expand_all,
                    line_numbers: props.line_numbers,
                    background: props.background,
                    font_family: props.font_family,
                    font_size: props.font_size,
                    line_height: props.line_height,
                    render_separator: Prop::new(separator_renderer.clone()),
                    render_hunk_actions: Prop::new(hunk_actions_renderer.clone()),
                    classes: props.classes,
                    styles: props.styles,
                    soft_wrap: props.soft_wrap,
                    content_inset: props.content_inset,
                    select_line_on_press: props.select_line_on_press,
                    annotations: props.annotations,
                    render_annotation: props.render_annotation,
                    render_add_annotation: props.render_add_annotation,
                    render_file_header: Prop::new(file_header_renderer.clone()),
                    decorations: props.decorations,
                    highlighting: props.highlighting,
                };
                <nsh_base::DiffView as Component>::element(base_props)
                    .component_ref(&diff_ref)
                    .app_class(Some(SharedString::from(VIEW)))
                    .on_event(move |event: &nsh_base::DiffViewEvent| {
                        cx.emit(DiffViewEvent::from(event.clone()));
                    })
            }),
        )
        .child(
            props
                .summary_strip
                .place(|slot| slot.app_class(Some(SharedString::from(SUMMARY)))),
        )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DiffView>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflict_markers_are_detected() {
        assert!(has_conflict_markers(Some(&SharedString::from(
            "<<<<<<< ours\nleft\n=======\nright\n>>>>>>> theirs"
        ))));
        assert!(!has_conflict_markers(Some(&SharedString::from(
            "+let x = 1;"
        ))));
        assert!(!has_conflict_markers(None));
    }

    #[test]
    fn hunk_paths_follow_git_and_plain_patches() {
        let git = "diff --git a/src/a.rs b/src/a.rs\n--- a/src/a.rs\n+++ b/src/a.rs\n@@ -1 +1 @@\n-a\n+b\n";
        assert_eq!(
            patch_file_path(git, 0),
            Some(SharedString::from("src/a.rs"))
        );
        assert!(patch_file_path(git, 1).is_none());
        let plain = "--- a/one.rs\n+++ b/one.rs\n@@ -1 +1 @@\n-a\n+b\n--- a/two.rs\n+++ b/two.rs\n@@ -1 +1 @@\n-c\n+d\n";
        assert_eq!(
            patch_file_path(plain, 0),
            Some(SharedString::from("b/one.rs"))
        );
        assert_eq!(
            patch_file_path(plain, 1),
            Some(SharedString::from("b/two.rs"))
        );
        assert!(patch_file_path(plain, 2).is_none());
    }

    #[test]
    fn patch_hunk_headers_keep_full_ranges() {
        let patch = "diff --git a/a.rs b/a.rs\n--- a/a.rs\n+++ b/a.rs\n@@ -1,3 +1,3 @@ fn demo() {\n-a\n+b\n@@ -9 +9,2 @@\n";
        assert_eq!(
            patch_hunk_headers(Some(patch)),
            vec![
                SharedString::from("@@ -1,3 +1,3 @@ fn demo() {"),
                SharedString::from("@@ -9 +9,2 @@"),
            ]
        );
        assert!(patch_hunk_headers(None).is_empty());
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = format!(
            "{} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
            ROOT,
            ROOT_INVALID,
            VIEW,
            ERROR,
            ERROR_TITLE,
            ERROR_BODY,
            TOOLBAR,
            SCOPE,
            SCOPE_ON,
            REVIEW_COUNT,
            CONFLICT,
            HEADER,
            HEADER_MAIN,
            HEADER_TWIST,
            HEADER_PATH,
            HEADER_STATUS,
            HEADER_ADDED,
            HEADER_REMOVED,
            REVIEW,
            REVIEW_ON,
            HUNK_ACTIONS,
            HUNK_BUTTON,
            SEPARATOR,
            SEPARATOR_ACTION,
            SUMMARY,
            cn([ROOT, ROOT_INVALID]),
            "",
            ""
        );
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
