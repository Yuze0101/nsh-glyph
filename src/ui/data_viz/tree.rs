//! An ASCII hierarchy on `nsh/base`'s tree behavior, with a file-review mode.

use nsh_base::{SelectValue, TreeEntry, TreeItem};
use nsh_core::prelude::*;

use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};

const ROOT: &str = "min-h-48 bg-card p-1.5 font-mono text-foreground";
const ITEM: &str = "group flex min-h-7 w-full cursor-default flex-row items-center gap-1.5 px-2 py-1.5 \
    font-mono text-[13px] font-medium text-foreground \
    hover:bg-accent hover:text-accent-foreground focus:bg-accent focus:text-accent-foreground \
    selected:bg-accent selected:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const CHEVRON: &str = "flex size-4 shrink-0 items-center justify-center \
    group-aria-expanded:rotate-90";
const CHEVRON_TEXT: &str = "w-3 shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const LABEL: &str = "min-w-0 flex-1 truncate";
const FILE_STATUS_MUTED: &str =
    "w-3 shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const FILE_STATUS_MODIFIED: &str =
    "w-3 shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const FILE_STATUS_DELETED: &str = "w-3 shrink-0 font-mono text-[11px] font-bold text-destructive";
const FILE_ADDED: &str = "shrink-0 font-mono text-[11px] tabular-nums text-accent-foreground";
const FILE_REMOVED: &str = "shrink-0 font-mono text-[11px] tabular-nums text-destructive";
const FILE_REVIEWED: &str = "shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const FILE_UNREVIEWED: &str = "shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const FILE_MUTED: &str = "text-muted-foreground";
const FILE_ERROR: &str =
    "min-w-0 max-w-[45%] truncate font-mono text-[11px] font-bold text-destructive";
const FILE_LOADING: &str = "shrink-0 font-mono text-[11px] text-muted-foreground";
const EMPTY_TEXT: &str = "flex min-h-16 items-center justify-center px-3 font-mono text-[13px] \
    text-muted-foreground";

/// The git-style change status of a file row.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TreeFileStatus {
    /// Modified.
    #[default]
    Modified,
    /// Added.
    Added,
    /// Deleted.
    Deleted,
}

impl TreeFileStatus {
    /// The single-letter mark.
    pub fn letter(self) -> &'static str {
        match self {
            TreeFileStatus::Modified => "M",
            TreeFileStatus::Added => "A",
            TreeFileStatus::Deleted => "D",
        }
    }

    /// The spoken form.
    pub fn spoken(self) -> &'static str {
        match self {
            TreeFileStatus::Modified => "modified",
            TreeFileStatus::Added => "added",
            TreeFileStatus::Deleted => "deleted",
        }
    }
}

/// Which rows are shown in [`Tree`]'s file mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum TreeFileFilter {
    /// Every file.
    #[default]
    All,
    /// Files with a change status.
    Modified,
    /// Files touched in the current session.
    Recent,
}

/// Presentation metadata for one row in [`Tree`]'s file mode.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct TreeFile {
    /// The tree item id this metadata belongs to.
    pub id: SharedString,
    /// Change status; none for an unchanged file.
    #[prop(skip_none)]
    pub status: Option<TreeFileStatus>,
    /// Lines added.
    #[prop(default)]
    pub added: u32,
    /// Lines removed.
    #[prop(default)]
    pub removed: u32,
    /// Marked reviewed.
    #[prop(default)]
    pub reviewed: bool,
    /// Gitignored, shown muted but not hidden.
    #[prop(default)]
    pub ignored: bool,
    /// Touched in the current session.
    #[prop(default)]
    pub recent: bool,
    /// A directory could not be read.
    #[prop(skip_none)]
    pub error: Option<SharedString>,
    /// Children are being loaded.
    #[prop(default)]
    pub loading: bool,
}

impl TreeFile {
    /// Metadata for `id`, with no change status.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            ..Self::default()
        }
    }

    /// Sets the change status.
    pub fn status(mut self, status: TreeFileStatus) -> Self {
        self.status = Some(status);
        self
    }

    /// Sets the added and removed line counts.
    pub fn lines(mut self, added: u32, removed: u32) -> Self {
        self.added = added;
        self.removed = removed;
        self
    }

    /// Marks the file reviewed.
    pub fn reviewed(mut self, reviewed: bool) -> Self {
        self.reviewed = reviewed;
        self
    }

    /// Marks the path gitignored.
    pub fn ignored(mut self, ignored: bool) -> Self {
        self.ignored = ignored;
        self
    }

    /// Marks the path touched in the current session.
    pub fn recent(mut self, recent: bool) -> Self {
        self.recent = recent;
        self
    }

    /// Sets the unreadable-directory reason.
    pub fn error(mut self, error: impl Into<SharedString>) -> Self {
        self.error = Some(error.into());
        self
    }

    /// Marks children as loading.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
}

/// Props for [`Tree`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TreeProps {
    /// The top-level items.
    #[prop(default)]
    pub items: Prop<Vec<TreeItem>>,
    /// Controlled expanded ids.
    pub expanded: Prop<Option<Vec<SharedString>>>,
    /// Initial expanded ids when uncontrolled.
    #[prop(default)]
    pub default_expanded: Prop<Vec<SharedString>>,
    /// Controlled selected id.
    pub selected: Prop<Option<SharedString>>,
    /// Initial selection when uncontrolled.
    pub default_selected: Prop<Option<SharedString>>,
    /// Animate row reflow when expanding or collapsing.
    #[prop(default)]
    pub reveal: Prop<bool>,
    /// Blocks interaction.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Switches rows to file-review mode with status, counts and reviewed marks.
    #[prop(default)]
    pub file_mode: Prop<bool>,
    /// Metadata for file rows, keyed by item id.
    #[prop(default)]
    pub file_meta: Prop<Vec<TreeFile>>,
    /// Which file rows to show.
    #[prop(default)]
    pub file_filter: Prop<TreeFileFilter>,
    /// Case-insensitive file name filter.
    pub file_query: Prop<Option<SharedString>>,
    /// Draws the `[✓]` / `[ ]` reviewed mark on file rows.
    #[prop(default = true)]
    pub show_reviewed: Prop<bool>,
    /// Extra classes for the scrolling row list.
    pub list_class: Prop<Option<SharedString>>,
    /// Draws an item row instead of the default ASCII row.
    pub render_item: Prop<Option<Renderer<TreeEntry>>>,
    /// Content above the rows, inside the scrolling region.
    pub header: Prop<Option<Slot>>,
    /// Shown instead of the rows while no item is visible.
    pub empty: Prop<Option<Slot>>,
    /// Spoken tree label.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`Tree`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TreeEvent {
    /// The expanded ids changed.
    #[args(expanded)]
    ExpandedChange(Vec<SharedString>),
    /// The selected id changed.
    #[args(selected)]
    SelectedChange(SharedString),
    /// The item was activated.
    #[args(id)]
    Action(SharedString),
    /// An expandable folder with no loaded children was expanded.
    #[args(id)]
    LoadChildren(SharedString),
    /// A context menu was requested for a row.
    #[args(id)]
    ContextMenu(SharedString),
}

fn matches_query(label: &str, query: &str) -> bool {
    query.is_empty() || label.to_lowercase().contains(&query.to_lowercase())
}

fn filter_items(
    items: &[TreeItem],
    meta: &[TreeFile],
    filter: TreeFileFilter,
    query: &str,
) -> Vec<TreeItem> {
    let mut out = Vec::new();
    for item in items {
        let info = meta.iter().find(|file| file.id == item.id);
        let is_folder = item.expandable || !item.children.is_empty();
        if is_folder {
            if !query.is_empty() && matches_query(&item.label, query) {
                out.push(item.clone());
                continue;
            }
            let children = filter_items(&item.children, meta, filter, query);
            let keep = match filter {
                TreeFileFilter::All => query.is_empty() || !children.is_empty(),
                TreeFileFilter::Modified | TreeFileFilter::Recent => !children.is_empty(),
            };
            if keep {
                let mut clone = item.clone();
                clone.children = children;
                out.push(clone);
            }
            continue;
        }
        let status_match = match filter {
            TreeFileFilter::All => true,
            TreeFileFilter::Modified => info.is_some_and(|file| file.status.is_some()),
            TreeFileFilter::Recent => info.is_some_and(|file| file.recent),
        };
        if status_match && matches_query(&item.label, query) {
            out.push(item.clone());
        }
    }
    out
}

fn find_item<'a>(items: &'a [TreeItem], id: &str) -> Option<&'a TreeItem> {
    for item in items {
        if item.id.as_str() == id {
            return Some(item);
        }
        if let Some(found) = find_item(&item.children, id) {
            return Some(found);
        }
    }
    None
}

/// An expandable terminal hierarchy with an optional file-review mode.
#[component]
pub fn Tree(props: TreeProps, cx: Scope<TreeEvent>) -> impl IntoElement {
    let own_expanded = signal(props.default_expanded.get_untracked());
    let expanded_now = computed(move || props.expanded.get().unwrap_or_else(|| own_expanded.get()));
    let shown_items = computed(move || {
        let items = props.items.get();
        if !props.file_mode.get() {
            return items;
        }
        let meta = props.file_meta.get();
        let filter = props.file_filter.get();
        let query = props.file_query.get().unwrap_or_default();
        filter_items(&items, &meta, filter, query.as_str())
    });
    let last_expanded = stored(props.default_expanded.get_untracked());
    let expanded_prop = props.expanded;
    let items_for_load = props.items;
    let file_mode_for_load = props.file_mode;
    let render_item = props.render_item;
    let file_mode = props.file_mode;
    let file_meta = props.file_meta;
    let file_filter = props.file_filter;
    let file_query = props.file_query;
    let show_reviewed = props.show_reviewed;
    let disabled = props.disabled;
    let empty = props.empty;

    let tree = nsh_base::tree()
        .items(move || shown_items.get())
        .expanded(expanded_prop)
        .default_expanded(props.default_expanded)
        .selected(move || match props.selected.get() {
            Some(id) => SelectValue::Controlled(Some(id)),
            None => SelectValue::Uncontrolled,
        })
        .default_selected(props.default_selected)
        .reveal(props.reveal)
        .disabled(props.disabled)
        .accessibility_label(props.accessibility_label)
        .app_class(Some(SharedString::from(ROOT)))
        .list_class(props.list_class)
        .item_class(Some(SharedString::from(ITEM)))
        .header(props.header.place(|slot| slot))
        .render_item(move |entry: &TreeEntry| {
            if let Some(render) = render_item.get() {
                return render
                    .render(entry.id.clone(), entry.clone())
                    .into_element();
            }
            let file_active = file_mode.get();
            let info = if file_active {
                file_meta.get().into_iter().find(|file| file.id == entry.id)
            } else {
                None
            };
            let has_pixel = Dialect::current().has_pixel();
            let indent = px(entry.depth as f32 * 16.0);
            let mut row = view().pl(indent).flex_row().items_center().gap_1p5();
            if entry.folder {
                if has_pixel {
                    row = row.child(view().app_class(Some(SharedString::from(CHEVRON))).child(
                        pixel_icon_inline(
                            "chevron-right",
                            PixelIconSize::Xs,
                            PixelIconTone::Inherit,
                        ),
                    ));
                } else {
                    let id = entry.id.clone();
                    row = row.child(dynamic(move || {
                        let open = expanded_now.get().contains(&id);
                        text(if open { "▾" } else { "▸" })
                            .app_class(Some(SharedString::from(CHEVRON_TEXT)))
                    }));
                }
                if has_pixel {
                    row = row.child(pixel_icon_inline(
                        "folder",
                        PixelIconSize::Xs,
                        PixelIconTone::Inherit,
                    ));
                }
                row =
                    row.child(text(entry.label.clone()).app_class(Some(SharedString::from(LABEL))));
                if let Some(info) = info {
                    if info.loading {
                        row = row.child(
                            text(if has_pixel {
                                "loading…"
                            } else {
                                "⠋ loading"
                            })
                            .app_class(Some(SharedString::from(FILE_LOADING))),
                        );
                    }
                    if let Some(error) = info.error {
                        row = row.child(
                            text(format!("[!] {error}"))
                                .app_class(Some(SharedString::from(FILE_ERROR))),
                        );
                    }
                }
            } else if file_active {
                let status = info.as_ref().and_then(|file| file.status);
                let status_class = match status {
                    Some(TreeFileStatus::Deleted) => FILE_STATUS_DELETED,
                    Some(_) => FILE_STATUS_MODIFIED,
                    None => FILE_STATUS_MUTED,
                };
                row = row.child(
                    text(status.map_or(" ", TreeFileStatus::letter))
                        .app_class(Some(SharedString::from(status_class))),
                );
                if info.as_ref().is_some_and(|file| file.ignored) {
                    row = row.app_class(Some(SharedString::from(FILE_MUTED)));
                }
                row =
                    row.child(text(entry.label.clone()).app_class(Some(SharedString::from(LABEL))));
                if let Some(info) = &info {
                    if info.added > 0 {
                        row = row.child(
                            text(format!("+{}", info.added))
                                .app_class(Some(SharedString::from(FILE_ADDED))),
                        );
                    }
                    if info.removed > 0 {
                        row = row.child(
                            text(format!("−{}", info.removed))
                                .app_class(Some(SharedString::from(FILE_REMOVED))),
                        );
                    }
                    if show_reviewed.get() {
                        let review_class = if info.reviewed {
                            FILE_REVIEWED
                        } else {
                            FILE_UNREVIEWED
                        };
                        row = row.child(
                            text(if info.reviewed { "[✓]" } else { "[ ]" })
                                .app_class(Some(SharedString::from(review_class))),
                        );
                    }
                }
            } else {
                if has_pixel {
                    row = row.child(pixel_icon_inline(
                        "file",
                        PixelIconSize::Xs,
                        PixelIconTone::Inherit,
                    ));
                }
                row =
                    row.child(text(entry.label.clone()).app_class(Some(SharedString::from(LABEL))));
            }
            if file_active {
                let id_context = entry.id.clone();
                let id_long = entry.id.clone();
                row = row
                    .on_context_menu(move |_: &ContextMenuEvent| {
                        if !untracked(|| disabled.get()) {
                            cx.emit(TreeEvent::ContextMenu(id_context.clone()));
                        }
                    })
                    .on_long_press(move |_: &PressEvent| {
                        if !untracked(|| disabled.get()) {
                            cx.emit(TreeEvent::ContextMenu(id_long.clone()));
                        }
                    });
            }
            row.into_element()
        })
        .on_expanded_change(move |expanded: &Vec<SharedString>| {
            if file_mode_for_load.get_untracked() {
                let previous = last_expanded.get();
                let items = items_for_load.get_untracked();
                for id in expanded {
                    if !previous.contains(id)
                        && let Some(item) = find_item(&items, id.as_str())
                        && item.expandable
                        && item.children.is_empty()
                    {
                        cx.emit(TreeEvent::LoadChildren(id.clone()));
                    }
                }
            }
            last_expanded.replace(expanded.clone());
            if expanded_prop.get_untracked().is_none() {
                untracked(|| own_expanded.set(expanded.clone()));
            }
            cx.emit(TreeEvent::ExpandedChange(expanded.clone()));
        })
        .on_selected_change(move |selected: &SharedString| {
            cx.emit(TreeEvent::SelectedChange(selected.clone()))
        })
        .on_action(move |id: &SharedString| cx.emit(TreeEvent::Action(id.clone())));
    if file_mode.get() {
        tree.empty(dynamic(move || {
            if let Some(slot) = empty.get() {
                return slot.element().into_element();
            }
            let label = match file_filter.get() {
                TreeFileFilter::All if file_query.get().is_some_and(|query| !query.is_empty()) => {
                    "No matching files"
                }
                TreeFileFilter::Modified => "No modified files",
                TreeFileFilter::Recent => "No recent changes",
                TreeFileFilter::All => "No files",
            };
            text(label)
                .app_class(Some(SharedString::from(EMPTY_TEXT)))
                .into_element()
        }))
    } else {
        tree.empty(empty.place(|slot| slot))
    }
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Tree>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = crate::cn::cn([
            ROOT,
            ITEM,
            CHEVRON,
            CHEVRON_TEXT,
            LABEL,
            FILE_STATUS_MUTED,
            FILE_STATUS_MODIFIED,
            FILE_STATUS_DELETED,
            FILE_ADDED,
            FILE_REMOVED,
            FILE_REVIEWED,
            FILE_UNREVIEWED,
            FILE_MUTED,
            FILE_ERROR,
            FILE_LOADING,
            EMPTY_TEXT,
        ]);
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    fn sample_tree() -> Vec<TreeItem> {
        vec![
            TreeItem::new("src", "src")
                .child(TreeItem::new("src/main.rs", "main.rs"))
                .child(TreeItem::new("src/lib.rs", "lib.rs"))
                .child(TreeItem::new("src/old.rs", "old.rs"))
                .expandable(true),
        ]
    }

    fn sample_meta() -> Vec<TreeFile> {
        vec![
            TreeFile::new("src/main.rs")
                .status(TreeFileStatus::Modified)
                .lines(14, 2)
                .recent(true),
            TreeFile::new("src/lib.rs").recent(false),
            TreeFile::new("src/old.rs")
                .status(TreeFileStatus::Deleted)
                .lines(0, 8)
                .recent(true),
        ]
    }

    #[test]
    fn file_filters_prune_folders_and_files() {
        let items = sample_tree();
        let meta = sample_meta();
        let all = filter_items(&items, &meta, TreeFileFilter::All, "");
        assert_eq!(all[0].children.len(), 3);

        let modified = filter_items(&items, &meta, TreeFileFilter::Modified, "");
        assert_eq!(modified.len(), 1);
        assert_eq!(modified[0].children.len(), 2);

        let recent = filter_items(&items, &meta, TreeFileFilter::Recent, "");
        assert_eq!(recent[0].children.len(), 2);

        let query = filter_items(&items, &meta, TreeFileFilter::All, "LIB");
        assert_eq!(query.len(), 1);
        assert_eq!(query[0].children.len(), 1);
        assert_eq!(query[0].children[0].id.as_str(), "src/lib.rs");

        let folder_match = filter_items(&items, &meta, TreeFileFilter::All, "src");
        assert_eq!(folder_match[0].children.len(), 3);

        let none = filter_items(&items, &meta, TreeFileFilter::All, "nope");
        assert!(none.is_empty());
    }

    #[test]
    fn file_status_letters_and_lazy_lookup_work() {
        assert_eq!(TreeFileStatus::Modified.letter(), "M");
        assert_eq!(TreeFileStatus::Added.letter(), "A");
        assert_eq!(TreeFileStatus::Deleted.letter(), "D");
        let items = sample_tree();
        assert!(find_item(&items, "src/main.rs").is_some());
        assert!(find_item(&items, "missing").is_none());
    }
}
