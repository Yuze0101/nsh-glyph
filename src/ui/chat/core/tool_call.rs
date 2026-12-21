//! A tool call with status, command, file changes and a bounded output viewer.

use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::agent::elapsed_timer::elapsed_timer;
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::document::code_text::code_text;
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::progress::{MeterStyle, ascii_meter};

const CARD: &str = "flex w-full min-w-0 flex-col overflow-hidden rounded-none \
    bg-card font-mono text-[13px] text-foreground";
const HEADER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-x-2 gap-y-1 px-3 py-2";
const STATUS_ROW: &str = "flex shrink-0 flex-row items-center gap-1";
const STATUS: &str = "shrink-0 font-mono text-[11px] font-bold";
const STATUS_ACCENT: &str = "text-accent-foreground";
const STATUS_ERROR: &str = "text-destructive";
const STATUS_MUTED: &str = "text-muted-foreground";
const BG_BADGE: &str = "shrink-0 border border-primary px-1 py-0.5 font-mono text-[11px] \
    font-bold text-accent-foreground";
const NAME: &str = "min-w-0 flex-1 truncate font-mono text-[13px] font-bold text-foreground";
const META: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const COMMAND: &str = "flex min-w-0 flex-row items-start gap-2 px-3 py-2";
const PROMPT: &str = "shrink-0 select-none font-mono text-[13px] font-bold text-muted-foreground";
const COMMAND_TEXT: &str = "min-w-0 flex-1";
const SECTION_HEAD: &str = "flex min-w-0 flex-row items-center gap-2 px-3 py-1.5 \
    font-mono text-[11px] font-bold text-muted-foreground";
const SECTION_TITLE: &str = "shrink-0 font-mono text-[11px] font-bold";
const SECTION_DETAIL: &str = "min-w-0 flex-1 truncate font-mono text-[11px] \
    text-muted-foreground";
const CHANGES: &str = "flex min-w-0 flex-col border-b border-border";
const CHANGE_ROW: &str = "flex min-w-0 flex-row items-center gap-2 border-b border-border \
    px-3 py-1.5 last:border-b-0";
const CHANGE_STATUS: &str = "w-24 shrink-0 font-mono text-[11px] font-bold text-foreground";
const CHANGE_PATH: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-foreground";
const CHANGE_COUNTS: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const CHANGE_FOOTER: &str = "flex flex-row flex-wrap items-center gap-2 px-3 py-2";
const OUTPUT: &str = "flex min-w-0 flex-col";
const OUTPUT_BODY: &str = "min-w-0 bg-card px-3 py-2";
const OUTPUT_SCROLL: &str = "max-h-64 w-full";
const OUTPUT_EMPTY: &str = "font-mono text-[13px] text-muted-foreground";
const OUTPUT_ERROR: &str = "font-mono text-[13px] font-bold text-destructive";
const OUTPUT_ERROR_BLOCK: &str = "min-w-0 border-l-2 border-destructive bg-background px-3 py-2";
const OUTPUT_PREVIEW_NOTE: &str = "border-t border-border px-3 py-1.5 \
    font-mono text-[11px] text-muted-foreground";
const OUTPUT_TRUNCATED: &str = "font-mono text-[11px] text-accent-foreground";
const OUTPUT_FOOTER: &str = "flex min-w-0 flex-row flex-wrap items-center justify-between \
    gap-2 border-t border-border px-3 py-2";
const OUTPUT_STATUS: &str = "flex min-w-0 flex-1 flex-row items-center gap-2 \
    font-mono text-[11px] text-muted-foreground";
const OUTPUT_READOUT: &str = "min-w-0 truncate";
const OUTPUT_ACTIONS: &str = "flex shrink-0 flex-row flex-wrap items-center gap-2";
const OUTPUT_METER: &str = "shrink-0 whitespace-nowrap";

/// The execution state of a [`ToolCall`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToolCallStatus {
    /// Waiting to start.
    #[default]
    Queued,
    /// Executing now.
    Running,
    /// Finished without error.
    Ok,
    /// Finished with an error.
    Error,
    /// Stopped before completion; not an error.
    Cancelled,
}

impl ToolCallStatus {
    fn marker(self) -> &'static str {
        match self {
            ToolCallStatus::Queued => "[ ]",
            ToolCallStatus::Running => "[~]",
            ToolCallStatus::Ok => "[OK]",
            ToolCallStatus::Error => "[!]",
            ToolCallStatus::Cancelled => "[-]",
        }
    }

    fn word(self) -> &'static str {
        match self {
            ToolCallStatus::Queued => "QUEUED",
            ToolCallStatus::Running => "RUNNING",
            ToolCallStatus::Ok => "OK",
            ToolCallStatus::Error => "ERROR",
            ToolCallStatus::Cancelled => "CANCELLED",
        }
    }

    fn classes(self) -> &'static str {
        self.ink()
    }

    fn ink(self) -> &'static str {
        match self {
            ToolCallStatus::Error => STATUS_ERROR,
            ToolCallStatus::Queued | ToolCallStatus::Cancelled => STATUS_MUTED,
            ToolCallStatus::Running | ToolCallStatus::Ok => STATUS_ACCENT,
        }
    }

    fn spoken(self) -> &'static str {
        match self {
            ToolCallStatus::Queued => "queued",
            ToolCallStatus::Running => "running",
            ToolCallStatus::Ok => "ok",
            ToolCallStatus::Error => "error",
            ToolCallStatus::Cancelled => "cancelled",
        }
    }
}

/// How a file changed in a [`ToolCallFileChange`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ToolCallFileStatus {
    /// The file was created.
    Added,
    /// The file was changed.
    #[default]
    Modified,
    /// The file was removed.
    Deleted,
}

impl ToolCallFileStatus {
    fn glyph(self) -> &'static str {
        match self {
            ToolCallFileStatus::Added => "+",
            ToolCallFileStatus::Modified => "~",
            ToolCallFileStatus::Deleted => "-",
        }
    }

    fn word(self) -> &'static str {
        match self {
            ToolCallFileStatus::Added => "ADDED",
            ToolCallFileStatus::Modified => "MODIFIED",
            ToolCallFileStatus::Deleted => "DELETED",
        }
    }

    fn spoken(self) -> &'static str {
        match self {
            ToolCallFileStatus::Added => "added",
            ToolCallFileStatus::Modified => "modified",
            ToolCallFileStatus::Deleted => "deleted",
        }
    }
}

/// One changed file in a [`ToolCallChanges`] list.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ToolCallFileChange {
    /// The project-relative path.
    pub path: SharedString,
    /// How the file changed.
    #[prop(default)]
    pub status: ToolCallFileStatus,
    /// Lines added.
    #[prop(default)]
    pub added: u32,
    /// Lines removed.
    #[prop(default)]
    pub removed: u32,
    /// The change is binary, so line counts are not meaningful.
    #[prop(default)]
    pub binary: bool,
}

impl ToolCallFileChange {
    /// A path with its change status and zero line counts.
    pub fn new(path: impl Into<SharedString>, status: ToolCallFileStatus) -> Self {
        Self {
            path: path.into(),
            status,
            added: 0,
            removed: 0,
            binary: false,
        }
    }

    /// Sets the added and removed line counts.
    pub fn lines(mut self, added: u32, removed: u32) -> Self {
        self.added = added;
        self.removed = removed;
        self
    }

    /// Marks the change as binary.
    pub fn binary(mut self) -> Self {
        self.binary = true;
        self
    }
}

/// Props for [`ToolCall`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolCallProps {
    /// Spoken name for the whole call.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Header, command, changes and output.
    pub children: Prop<Children>,
}

/// Props for [`ToolCallHeader`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolCallHeaderProps {
    /// The tool's name.
    pub name: Prop<SharedString>,
    /// The execution state.
    #[prop(default)]
    pub status: Prop<ToolCallStatus>,
    /// Elapsed time in milliseconds.
    pub duration_ms: Prop<Option<u32>>,
    /// Start timestamp in milliseconds for a live duration while running.
    pub started_at_ms: Prop<Option<f64>>,
    /// Process exit code when the tool ran one.
    pub exit_code: Prop<Option<i32>>,
    /// Marks the call as running in the background.
    #[prop(default)]
    pub background: Prop<bool>,
    /// Shows a re-run action.
    #[prop(default)]
    pub can_rerun: Prop<bool>,
    /// Label of the re-run action.
    pub rerun_label: Prop<Option<SharedString>>,
    /// Spoken name overriding the composed header summary.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Additional trailing content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ToolCallHeader`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolCallHeaderEvent {
    /// The user asked to run the tool again.
    Rerun,
}

/// Props for [`ToolCallCommand`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolCallCommandProps {
    /// The command that ran.
    pub command: Prop<Option<SharedString>>,
    /// Prompt before the command; `$` by default.
    pub prompt: Prop<Option<SharedString>>,
    /// Spoken name for the command region.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Props for [`ToolCallChanges`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolCallChangesProps {
    /// Changed files.
    #[prop(default)]
    pub files: Prop<Vec<ToolCallFileChange>>,
    /// Files shown before the list is expanded; 0 shows all.
    #[prop(default = 8)]
    pub max_files: Prop<u32>,
    /// Controlled expanded list state.
    pub expanded: Prop<Option<bool>>,
    /// Expanded initially when uncontrolled.
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Label of the show-all action.
    pub show_all_label: Prop<Option<SharedString>>,
    /// Label of the show-fewer action.
    pub show_fewer_label: Prop<Option<SharedString>>,
    /// Spoken name for the change list.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Extra rows or footer content.
    pub children: Prop<Children>,
}

/// Events emitted by [`ToolCallChanges`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolCallChangesEvent {
    /// The list expanded or collapsed.
    #[args(open)]
    OpenChange(bool),
}

/// Props for [`ToolCallFile`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolCallFileProps {
    /// The file change.
    pub file: Prop<ToolCallFileChange>,
    /// Spoken name overriding the composed row label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Props for [`ToolCallOutput`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ToolCallOutputProps {
    /// Loaded output text.
    pub output: Prop<Option<SharedString>>,
    /// The file the output belongs to, enabling the open-file action.
    pub path: Prop<Option<SharedString>>,
    /// Controlled expanded state.
    pub expanded: Prop<Option<bool>>,
    /// Expanded initially when uncontrolled.
    #[prop(default)]
    pub default_expanded: Prop<bool>,
    /// Preview line bound.
    #[prop(default = 6)]
    pub preview_lines: Prop<u32>,
    /// Preview character bound.
    #[prop(default = 900)]
    pub preview_chars: Prop<u32>,
    /// A chunk is loading.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Starts expanded on an error when uncontrolled.
    #[prop(default = true)]
    pub auto_expand_on_error: Prop<bool>,
    /// Shows the tail (true) or the head (false) of long output when collapsed.
    #[prop(default = true)]
    pub preview_from_tail: Prop<bool>,
    /// Lines the host has not loaded; shown as a truncation note.
    pub truncated_lines: Prop<Option<u32>>,
    /// Every chunk has loaded; false offers the load-more action.
    #[prop(default = true)]
    pub eof: Prop<bool>,
    /// Bytes already loaded.
    pub loaded_bytes: Prop<Option<u64>>,
    /// Total bytes when known.
    pub total_bytes: Prop<Option<u64>>,
    /// A load error.
    pub error: Prop<Option<SharedString>>,
    /// Label of the open-file action.
    pub open_file_label: Prop<Option<SharedString>>,
    /// Label of the load-more action.
    pub load_more_label: Prop<Option<SharedString>>,
    /// Label of the expand action.
    pub expand_label: Prop<Option<SharedString>>,
    /// Label of the collapse action.
    pub collapse_label: Prop<Option<SharedString>>,
    /// Spoken name for the output region.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ToolCallOutput`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ToolCallOutputEvent {
    /// The output expanded or collapsed.
    #[args(open)]
    OpenChange(bool),
    /// The user asked for the next loaded chunk.
    LoadMore,
    /// The user asked to open the output's file.
    OpenFile,
}

fn format_duration(milliseconds: u32) -> String {
    match milliseconds {
        0 => "0ms".to_owned(),
        1..=999 => format!("{milliseconds}ms"),
        1_000..=59_999 => format!("{:.1}s", milliseconds as f64 / 1_000.0),
        60_000..=3_599_999 => {
            let seconds = milliseconds / 1_000;
            format!("{}m {:02}s", seconds / 60, seconds % 60)
        }
        _ => {
            let minutes = milliseconds / 60_000;
            format!("{}h {:02}m", minutes / 60, minutes % 60)
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    match bytes {
        0..=1023 => format!("{bytes} B"),
        1_024..=1_048_575 => format!("{:.1} KB", bytes as f64 / 1_024.0),
        1_048_576..=1_073_741_823 => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
        _ => format!("{:.1} GB", bytes as f64 / 1_073_741_824.0),
    }
}

fn output_progress_label(loaded: u64, total: u64, percent: f32) -> SharedString {
    SharedString::from(format!(
        "Output loaded {} of {}, {}%",
        format_bytes(loaded),
        format_bytes(total),
        percent.round() as u32
    ))
}

fn header_summary(
    name: &str,
    status: ToolCallStatus,
    duration_ms: Option<u32>,
    exit_code: Option<i32>,
) -> SharedString {
    let mut summary = format!("{name}: {}", status.spoken());
    if let Some(duration) = duration_ms {
        summary.push_str(", ");
        summary.push_str(&format_duration(duration));
    }
    if let Some(code) = exit_code {
        summary.push_str(&format!(", exit code {code}"));
    }
    SharedString::from(summary)
}

fn change_spoken(file: &ToolCallFileChange) -> SharedString {
    let counts = if file.binary {
        "binary".to_owned()
    } else {
        format!("{} added, {} removed", file.added, file.removed)
    };
    SharedString::from(format!("{}, {}, {counts}", file.path, file.status.spoken()))
}

fn change_counts(file: &ToolCallFileChange) -> String {
    if file.binary {
        "BIN".to_owned()
    } else {
        format!("+{} -{}", file.added, file.removed)
    }
}

struct Preview {
    text: String,
    shown_lines: usize,
    total_lines: usize,
    char_limited: bool,
}

fn bounded_preview(text: &str, max_lines: u32, max_chars: u32) -> Preview {
    let line_limit = max_lines.max(1) as usize;
    let char_limit = max_chars.max(1) as usize;
    let lines: Vec<&str> = text.lines().collect();
    let total_lines = lines.len();
    let mut output = String::new();
    let mut used = 0;
    let mut shown_lines = 0;
    let mut char_limited = false;
    for (index, line) in lines.iter().enumerate() {
        if index >= line_limit {
            break;
        }
        if index > 0 {
            if used >= char_limit {
                char_limited = true;
                break;
            }
            output.push('\n');
            used += 1;
        }
        let remaining = char_limit.saturating_sub(used);
        let count = line.chars().count();
        if count > remaining {
            output.extend(line.chars().take(remaining));
            char_limited = true;
            shown_lines += 1;
            break;
        }
        output.push_str(line);
        used += count;
        shown_lines += 1;
    }
    Preview {
        text: output,
        shown_lines,
        total_lines,
        char_limited,
    }
}

fn bounded_tail_preview(text: &str, max_lines: u32, max_chars: u32) -> Preview {
    let line_limit = max_lines.max(1) as usize;
    let char_limit = max_chars.max(1) as usize;
    let lines: Vec<&str> = text.lines().collect();
    let total_lines = lines.len();
    let start = total_lines.saturating_sub(line_limit);
    let tail = lines[start..].join("\n");
    let count = tail.chars().count();
    let (output, char_limited) = if count > char_limit {
        let chars: Vec<char> = tail.chars().collect();
        (
            chars[chars.len() - char_limit..].iter().collect::<String>(),
            true,
        )
    } else {
        (tail, false)
    };
    let shown_lines = output.lines().count().min(line_limit);
    Preview {
        text: output,
        shown_lines,
        total_lines,
        char_limited,
    }
}

fn file_row(file: ToolCallFileChange, accessibility_label: Option<SharedString>) -> AnyElement {
    let label = accessibility_label.unwrap_or_else(|| change_spoken(&file));
    view()
        .role(AccessibilityRole::Group)
        .label(label)
        .app_class(Some(SharedString::from(CHANGE_ROW)))
        .child(
            view()
                .accessibility_elements_hidden(true)
                .flex_row()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_2()
                .child(
                    text(format!("{} {}", file.status.glyph(), file.status.word()))
                        .app_class(Some(SharedString::from(CHANGE_STATUS))),
                )
                .child(text(file.path.clone()).app_class(Some(SharedString::from(CHANGE_PATH))))
                .child(
                    text(change_counts(&file)).app_class(Some(SharedString::from(CHANGE_COUNTS))),
                ),
        )
        .into_element()
}

/// The card that contains a tool call's header and detail parts.
#[component]
pub fn ToolCall(props: ToolCallProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(CARD)))
        .child(props.children)
}

/// The status, name, duration and exit code of a tool call.
#[component]
pub fn ToolCallHeader(
    props: ToolCallHeaderProps,
    cx: Scope<ToolCallHeaderEvent>,
) -> impl IntoElement {
    let name = props.name;
    let started_at_ms = props.started_at_ms;
    view()
        .role(AccessibilityRole::Group)
        .optional_label(move || {
            props.accessibility_label.get().or_else(|| {
                Some(header_summary(
                    &name.get(),
                    props.status.get(),
                    props.duration_ms.get(),
                    props.exit_code.get(),
                ))
            })
        })
        .app_class(Some(SharedString::from(HEADER)))
        .child(
            view()
                .accessibility_elements_hidden(true)
                .flex_row()
                .flex_wrap()
                .flex_1()
                .min_w_0()
                .items_center()
                .gap_x_2()
                .gap_y_1()
                .child(dynamic(move || {
                    let status = props.status.get();
                    let gui = Dialect::current().has_pixel();
                    let marker = format!("{} {}", status.marker(), status.word());
                    let icon = match status {
                        ToolCallStatus::Queued => "clock",
                        ToolCallStatus::Running => "loader",
                        ToolCallStatus::Ok => "check",
                        ToolCallStatus::Error => "square-alert",
                        ToolCallStatus::Cancelled => "close",
                    };
                    Some(
                        view()
                            .app_class(Some(cn([STATUS_ROW, status.ink()])))
                            .child(if gui {
                                pixel_icon_inline(icon, PixelIconSize::Xs, PixelIconTone::Inherit)
                            } else {
                                view().into_element()
                            })
                            .child(text(marker).app_class(move || {
                                Some(cn([STATUS, props.status.get().classes()]))
                            }))
                            .into_element(),
                    )
                }))
                .child(dynamic(move || {
                    props.background.get().then(|| {
                        text("[BG]")
                            .app_class(Some(SharedString::from(BG_BADGE)))
                            .into_element()
                    })
                }))
                .child(text(name).app_class(Some(SharedString::from(NAME))))
                .child(dynamic(move || {
                    props.duration_ms.get().map(|duration| {
                        text(format_duration(duration))
                            .app_class(Some(SharedString::from(META)))
                            .into_element()
                    })
                }))
                .child(dynamic(move || {
                    if props.duration_ms.get().is_some()
                        || props.status.get() != ToolCallStatus::Running
                    {
                        return None;
                    }
                    started_at_ms.get()?;
                    Some(
                        elapsed_timer()
                            .started_at_ms(started_at_ms)
                            .running(true)
                            .compact(true)
                            .accessibility_label(Some(SharedString::from("Tool elapsed time")))
                            .into_element(),
                    )
                }))
                .child(dynamic(move || {
                    props.exit_code.get().map(|code| {
                        text(format!("exit {code}"))
                            .app_class(Some(SharedString::from(META)))
                            .into_element()
                    })
                })),
        )
        .child(dynamic(move || {
            if !props.can_rerun.get() {
                return None;
            }
            let label = props
                .rerun_label
                .get()
                .unwrap_or_else(|| SharedString::from("Re-run"));
            Some(
                button()
                    .label(Some(label))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .on_press(move || cx.emit(ToolCallHeaderEvent::Rerun))
                    .into_element(),
            )
        }))
        .child(props.children)
}

/// The command a tool ran, with preserved whitespace and selection.
#[component]
pub fn ToolCallCommand(props: ToolCallCommandProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let command = props.command;
    view()
        .role(AccessibilityRole::Group)
        .optional_label(move || {
            props
                .accessibility_label
                .get()
                .or_else(|| Some(SharedString::from("Command")))
        })
        .app_class(Some(SharedString::from(COMMAND)))
        .child(dynamic(move || {
            let prompt = props
                .prompt
                .get()
                .unwrap_or_else(|| SharedString::from("$"));
            Some(
                text(prompt)
                    .accessibility_elements_hidden(true)
                    .app_class(Some(SharedString::from(PROMPT)))
                    .into_element(),
            )
        }))
        .child(dynamic(move || {
            command.get().map(|value| {
                code_text()
                    .text(Some(value))
                    .accessibility_label(None)
                    .app_class(Some(SharedString::from(COMMAND_TEXT)))
                    .into_element()
            })
        }))
}

/// A bounded list of changed files.
#[component]
pub fn ToolCallChanges(
    props: ToolCallChangesProps,
    cx: Scope<ToolCallChangesEvent>,
) -> impl IntoElement {
    let own_open = signal(props.default_expanded.get_untracked());
    let controlled = props.expanded;
    let is_open = move || controlled.get().unwrap_or_else(|| own_open.get());
    let set_open = move |next: bool| {
        if untracked(is_open) == next {
            return;
        }
        if controlled.get_untracked().is_none() {
            untracked(|| own_open.set(next));
        }
        cx.emit(ToolCallChangesEvent::OpenChange(next));
    };
    let files = props.files;
    let max_files = props.max_files;
    view()
        .role(AccessibilityRole::List)
        .optional_label(props.accessibility_label)
        .app_class(Some(SharedString::from(CHANGES)))
        .child(dynamic(move || {
            let all = files.get();
            let limit = max_files.get() as usize;
            let bounded = limit > 0 && all.len() > limit && !is_open();
            let shown: Vec<_> = if bounded {
                all.iter().take(limit).cloned().collect()
            } else {
                all
            };
            let mut list = view().flex_col();
            for file in shown {
                list = list.child(file_row(file, None));
            }
            Some(list.into_element())
        }))
        .child(props.children)
        .child(dynamic(move || {
            let count = files.get().len();
            let limit = max_files.get() as usize;
            if limit == 0 || count <= limit {
                return None;
            }
            let open = is_open();
            let label = if open {
                props
                    .show_fewer_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Show fewer files"))
            } else {
                props
                    .show_all_label
                    .get()
                    .unwrap_or_else(|| SharedString::from(format!("Show all {count} files")))
            };
            Some(
                view()
                    .app_class(Some(SharedString::from(CHANGE_FOOTER)))
                    .child(
                        button()
                            .label(Some(label))
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .on_press(move || set_open(!open)),
                    )
                    .into_element(),
            )
        }))
}

/// One changed-file row.
#[component]
pub fn ToolCallFile(props: ToolCallFileProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let file = props.file;
    let label = props.accessibility_label;
    view().child(dynamic(move || file_row(file.get(), label.get())))
}

/// The bounded output viewer of a tool call.
#[component]
pub fn ToolCallOutput(
    props: ToolCallOutputProps,
    cx: Scope<ToolCallOutputEvent>,
) -> impl IntoElement {
    let own_open = signal(props.default_expanded.get_untracked());
    let controlled = props.expanded;
    let is_open = move || controlled.get().unwrap_or_else(|| own_open.get());
    let set_open = move |next: bool| {
        if untracked(is_open) == next {
            return;
        }
        if controlled.get_untracked().is_none() {
            untracked(|| own_open.set(next));
        }
        cx.emit(ToolCallOutputEvent::OpenChange(next));
    };
    let output = props.output;
    let loaded_override = props.loaded_bytes;
    let auto_expand = props.auto_expand_on_error;
    let error_for_expand = props.error;
    let controlled_for_expand = props.expanded;
    effect(move || {
        if auto_expand.get()
            && error_for_expand.get().is_some()
            && controlled_for_expand.get().is_none()
        {
            untracked(|| own_open.set(true));
        }
    });
    view()
        .role(AccessibilityRole::Group)
        .optional_label(props.accessibility_label)
        .accessibility_state(move || AccessibilityState {
            busy: props.loading.get(),
            expanded: Some(is_open()),
            ..AccessibilityState::default()
        })
        .app_class(Some(SharedString::from(OUTPUT)))
        .child(dynamic(move || {
            let head = view()
                .app_class(Some(SharedString::from(SECTION_HEAD)))
                .child(text("OUTPUT").app_class(Some(SharedString::from(SECTION_TITLE))));
            let head = match props.path.get() {
                Some(path) => {
                    head.child(text(path).app_class(Some(SharedString::from(SECTION_DETAIL))))
                }
                None => head,
            };
            Some(head.into_element())
        }))
        .child(dynamic(move || {
            let loaded = loaded_override
                .get()
                .unwrap_or_else(|| output.get().map_or(0, |value| value.len() as u64));
            let open = is_open();
            let value = output.get().unwrap_or_default();
            let error = props.error.get();
            let mut body = view().flex_col();
            if let Some(error) = error.clone() {
                body = body.child(
                    view()
                        .role(AccessibilityRole::Group)
                        .label(error.clone())
                        .app_class(Some(SharedString::from(OUTPUT_ERROR_BLOCK)))
                        .child(text(error).app_class(Some(SharedString::from(OUTPUT_ERROR)))),
                );
            }
            if value.is_empty() {
                if error.is_none() {
                    let message = if props.loading.get() {
                        "Loading output..."
                    } else if loaded > 0 {
                        "Output loaded; expand to view."
                    } else {
                        "No output."
                    };
                    body = body.child(
                        view()
                            .app_class(Some(SharedString::from(OUTPUT_BODY)))
                            .child(text(message).app_class(Some(SharedString::from(OUTPUT_EMPTY)))),
                    );
                }
                return Some(body.into_element());
            }
            if open {
                return Some(
                    body.child(
                        view()
                            .app_class(Some(SharedString::from(OUTPUT_BODY)))
                            .child(
                                scroll()
                                    .app_class(Some(SharedString::from(OUTPUT_SCROLL)))
                                    .child(code_text().text(Some(value)).accessibility_label(
                                        Some(SharedString::from("Tool output")),
                                    )),
                            ),
                    )
                    .into_element(),
                );
            }
            let from_tail = props.preview_from_tail.get();
            let preview = if from_tail {
                bounded_tail_preview(
                    value.as_ref(),
                    props.preview_lines.get(),
                    props.preview_chars.get(),
                )
            } else {
                bounded_preview(
                    value.as_ref(),
                    props.preview_lines.get(),
                    props.preview_chars.get(),
                )
            };
            let hidden_lines = preview.total_lines.saturating_sub(preview.shown_lines);
            let note = match (hidden_lines, preview.char_limited) {
                (0, false) => String::new(),
                (0, true) => "… preview shortened; show full output".to_owned(),
                (hidden, false) if from_tail => format!(
                    "… {hidden} earlier {}",
                    if hidden == 1 { "line" } else { "lines" }
                ),
                (hidden, false) => format!(
                    "… {hidden} more {}",
                    if hidden == 1 { "line" } else { "lines" }
                ),
                (hidden, true) if from_tail => format!(
                    "… {hidden} earlier {}; preview shortened",
                    if hidden == 1 { "line" } else { "lines" }
                ),
                (hidden, true) => format!(
                    "… {hidden} more {}; preview shortened",
                    if hidden == 1 { "line" } else { "lines" }
                ),
            };
            Some(
                body.child(
                    view()
                        .app_class(Some(SharedString::from(OUTPUT_BODY)))
                        .child(
                            code_text()
                                .text(Some(SharedString::from(preview.text)))
                                .accessibility_label(Some(SharedString::from("Output preview"))),
                        ),
                )
                .child(dynamic(move || {
                    (!note.is_empty()).then(|| {
                        text(note.clone())
                            .app_class(Some(SharedString::from(OUTPUT_PREVIEW_NOTE)))
                            .into_element()
                    })
                }))
                .into_element(),
            )
        }))
        .child(dynamic(move || {
            let open = is_open();
            let loaded = loaded_override
                .get()
                .unwrap_or_else(|| output.get().map_or(0, |value| value.len() as u64));
            let total = props.total_bytes.get();
            let loading = props.loading.get();
            let eof = props.eof.get();
            let path = props.path.get();
            let truncated = props.truncated_lines.get().filter(|lines| *lines > 0);
            let preview_truncated = output.get().is_some_and(|value| {
                let p = if props.preview_from_tail.get() {
                    bounded_tail_preview(
                        value.as_ref(),
                        props.preview_lines.get(),
                        props.preview_chars.get(),
                    )
                } else {
                    bounded_preview(
                        value.as_ref(),
                        props.preview_lines.get(),
                        props.preview_chars.get(),
                    )
                };
                p.total_lines > p.shown_lines || p.char_limited
            });
            let status = if loading {
                format!("LOADING / {}", format_bytes(loaded))
            } else if let Some(total) = total {
                format!("{} / {}", format_bytes(loaded), format_bytes(total))
            } else if !eof {
                format!("{} LOADED", format_bytes(loaded))
            } else {
                String::new()
            };
            let progress = total
                .filter(|total| *total > 0)
                .map(|total| (loaded as f32 / total as f32 * 100.0).clamp(0.0, 100.0));
            let show_footer = !status.is_empty()
                || !eof
                || preview_truncated
                || open
                || path.is_some()
                || truncated.is_some();
            if !show_footer {
                return None;
            }
            let status_text = status;
            let meter = progress.map(|value| {
                let label = total.map_or_else(
                    || SharedString::from("Output progress"),
                    |total| output_progress_label(loaded, total, value),
                );
                (value, label)
            });
            let path_for_button = path.clone();
            let row = view()
                .app_class(Some(SharedString::from(OUTPUT_FOOTER)))
                .child(
                    view()
                        .app_class(Some(SharedString::from(OUTPUT_STATUS)))
                        .child(dynamic(move || {
                            (!status_text.is_empty()).then(|| {
                                text(status_text.clone())
                                    .app_class(Some(SharedString::from(OUTPUT_READOUT)))
                                    .into_element()
                            })
                        }))
                        .child(dynamic(move || {
                            meter.as_ref().map(|(value, label)| {
                                ascii_meter()
                                    .value(*value)
                                    .width(8)
                                    .style(MeterStyle::Ascii)
                                    .accessibility_label(Some(label.clone()))
                                    .app_class(Some(SharedString::from(OUTPUT_METER)))
                                    .into_element()
                            })
                        }))
                        .child(dynamic(move || {
                            truncated.map(|lines| {
                                text(format!(
                                    "… {lines} more {} not loaded",
                                    if lines == 1 { "line" } else { "lines" }
                                ))
                                .app_class(Some(SharedString::from(OUTPUT_TRUNCATED)))
                                .into_element()
                            })
                        })),
                )
                .child(
                    view()
                        .app_class(Some(SharedString::from(OUTPUT_ACTIONS)))
                        .child(dynamic(move || {
                            if eof {
                                return None;
                            }
                            let label = props
                                .load_more_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("Load more output"));
                            Some(
                                button()
                                    .label(Some(label))
                                    .size(ButtonSize::Xs)
                                    .variant(ButtonVariant::Outline)
                                    .disabled(move || props.loading.get())
                                    .on_press(move || {
                                        if !untracked(|| props.loading.get()) {
                                            cx.emit(ToolCallOutputEvent::LoadMore);
                                        }
                                    })
                                    .into_element(),
                            )
                        }))
                        .child(dynamic(move || {
                            if preview_truncated || open {
                                let label =
                                    if open {
                                        props.collapse_label.get().unwrap_or_else(|| {
                                            SharedString::from("Collapse output")
                                        })
                                    } else {
                                        props.expand_label.get().unwrap_or_else(|| {
                                            SharedString::from("Show full output")
                                        })
                                    };
                                Some(
                                    button()
                                        .label(Some(label))
                                        .size(ButtonSize::Xs)
                                        .variant(ButtonVariant::Ghost)
                                        .on_press(move || set_open(!open))
                                        .into_element(),
                                )
                            } else {
                                None
                            }
                        }))
                        .child(dynamic(move || {
                            let path = path_for_button.clone()?;
                            if path.is_empty() {
                                return None;
                            }
                            let label = props
                                .open_file_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("Open file"));
                            Some(
                                button()
                                    .label(Some(label))
                                    .size(ButtonSize::Xs)
                                    .variant(ButtonVariant::Outline)
                                    .on_press(move || cx.emit(ToolCallOutputEvent::OpenFile))
                                    .into_element(),
                            )
                        })),
                );
            Some(row.into_element())
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ToolCall>();
    registry.register::<ToolCallHeader>();
    registry.register::<ToolCallCommand>();
    registry.register::<ToolCallChanges>();
    registry.register::<ToolCallFile>();
    registry.register::<ToolCallOutput>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = crate::cn::cn([
            CARD,
            HEADER,
            STATUS_ROW,
            STATUS,
            STATUS_ACCENT,
            STATUS_ERROR,
            STATUS_MUTED,
            BG_BADGE,
            NAME,
            META,
            COMMAND,
            PROMPT,
            COMMAND_TEXT,
            SECTION_HEAD,
            SECTION_TITLE,
            SECTION_DETAIL,
            CHANGES,
            CHANGE_ROW,
            CHANGE_STATUS,
            CHANGE_PATH,
            CHANGE_COUNTS,
            CHANGE_FOOTER,
            OUTPUT,
            OUTPUT_BODY,
            OUTPUT_SCROLL,
            OUTPUT_EMPTY,
            OUTPUT_ERROR,
            OUTPUT_ERROR_BLOCK,
            OUTPUT_PREVIEW_NOTE,
            OUTPUT_TRUNCATED,
            OUTPUT_FOOTER,
            OUTPUT_STATUS,
            OUTPUT_READOUT,
            OUTPUT_ACTIONS,
            OUTPUT_METER,
            "flex-col",
            "flex-1",
        ]);
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn durations_and_sizes_are_human_readable() {
        assert_eq!(format_duration(0), "0ms");
        assert_eq!(format_duration(420), "420ms");
        assert_eq!(format_duration(1_250), "1.2s");
        assert_eq!(format_duration(65_000), "1m 05s");
        assert_eq!(format_duration(3_660_000), "1h 01m");
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1_536), "1.5 KB");
        assert_eq!(format_bytes(2_097_152), "2.0 MB");
        assert_eq!(
            output_progress_label(65_536, 72_909, 89.9),
            "Output loaded 64.0 KB of 71.2 KB, 90%"
        );
    }

    #[test]
    fn previews_are_bounded_by_lines_and_characters() {
        let preview = bounded_preview("a\nb\nc\nd", 2, 100);
        assert_eq!(preview.text, "a\nb");
        assert_eq!(preview.total_lines, 4);
        assert_eq!(preview.shown_lines, 2);
        assert!(!preview.char_limited);

        let preview = bounded_preview("abcdefghij", 5, 4);
        assert_eq!(preview.text, "abcd");
        assert_eq!(preview.total_lines, 1);
        assert_eq!(preview.shown_lines, 1);
        assert!(preview.char_limited);

        let preview = bounded_preview("a\nb\n", 5, 100);
        assert_eq!(preview.text, "a\nb");
        assert_eq!(preview.total_lines, 2);
        assert_eq!(preview.shown_lines, 2);
        assert!(!preview.char_limited);

        let preview = bounded_preview("    indented\n\tcolumn", 6, 100);
        assert_eq!(preview.text, "    indented\n\tcolumn");

        let preview = bounded_tail_preview("1\n2\n3\n4\n5", 2, 100);
        assert_eq!(preview.text, "4\n5");
        assert_eq!(preview.shown_lines, 2);
        assert_eq!(preview.total_lines, 5);
        assert!(!preview.char_limited);

        let preview = bounded_tail_preview("abcdefghij", 5, 4);
        assert_eq!(preview.text, "ghij");
        assert!(preview.char_limited);
    }

    #[test]
    fn cancelled_is_not_an_error_tone() {
        assert_ne!(ToolCallStatus::Cancelled.classes(), STATUS_ERROR);
        assert!(!ToolCallStatus::Cancelled.classes().contains("destructive"));
        assert_eq!(ToolCallStatus::Cancelled.word(), "CANCELLED");
        assert_eq!(ToolCallStatus::Error.word(), "ERROR");
        assert_eq!(ToolCallStatus::Ok.marker(), "[OK]");
        assert_eq!(ToolCallStatus::Running.marker(), "[~]");
        assert_eq!(ToolCallStatus::Error.marker(), "[!]");
    }
}
