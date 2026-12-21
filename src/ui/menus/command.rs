//! A searchable ASCII command palette on `nsh/base`, with the parts its rows and
//! headings are drawn from.
//!
//! `Command` draws the palette, filtered and keyboard-driven by `nsh/base`. Its rows are
//! the `renderItem` prop's or the default `CommandRow`; its section headings are
//! `renderGroup`'s or `CommandHeading`; and `CommandEmpty` is what it shows while nothing
//! matches.

use nsh_base::{CommandEntry, CommandGroup, CommandItem};
use nsh_core::prelude::*;

use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::kbd::kbd;

const ROOT: &str = "flex w-full flex-col overflow-hidden border border-border \
    bg-popover font-mono text-popover-foreground";
const INNER: &str = "flex w-full flex-col border-0 bg-popover font-mono text-popover-foreground";
const TRIGGER_HEADER: &str = "flex min-h-7 flex-row items-center gap-2 border-b border-border \
    bg-popover px-3 py-1 font-mono text-[11px] font-bold text-foreground";
const TRIGGER: &str = "border border-primary px-1.5 py-0.5 font-mono text-[11px] font-bold \
    text-accent-foreground";
const TRIGGER_TITLE: &str = "min-w-0 flex-1 truncate text-muted-foreground";
const FOOTER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 border-t border-border \
    bg-popover px-3 py-1.5 font-mono text-[11px] text-muted-foreground";
const FOOTER_HINT: &str = "min-w-0";
const ROW_MARKER: &str = "w-3 shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const ROW_MARKER_OFF: &str = "w-3 shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const ROW_CHECK: &str = "text-accent-foreground";
const ROW_COPY: &str = "min-w-0 flex-row items-center gap-2 flex-1";
const ROW_DETAIL: &str = "min-w-0 flex-1 truncate text-right font-mono text-[11px] \
    font-normal text-muted-foreground";
const ROW_SOURCE: &str = "shrink-0 border border-border px-1 font-mono text-[11px] font-bold \
    text-muted-foreground";
const SEARCH_BAR: &str = "flex h-11 flex-row items-center gap-2 border-b border-border px-3";
const SEARCH: &str = "h-9 flex-1 border-0 bg-transparent font-mono text-[13px] text-foreground \
    outline-none placeholder:text-muted-foreground";
const LIST: &str = "max-h-[320px] p-1";
const ITEM: &str = "group flex w-full cursor-default flex-row items-center gap-2 px-2 py-2 \
    font-mono text-[13px] font-bold hover:bg-accent hover:text-accent-foreground \
    focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none \
    disabled:text-muted-foreground";
const GROUP: &str = "px-2 py-1.5 font-mono text-[11px] font-bold \
    text-muted-foreground";
const SEPARATOR: &str = "my-1 h-px bg-border";
const SHORTCUT: &str = "ml-auto font-mono text-[11px] font-bold";
const EMPTY: &str = "block px-3 py-8 text-center font-mono text-[13px] text-muted-foreground";
const EMPTY_SUGGESTION: &str = "mt-1 block px-3 pb-5 text-center font-mono text-[11px] \
    text-muted-foreground";

/// Additional presentation metadata for a command id.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct CommandItemMeta {
    /// The command's id.
    pub id: SharedString,
    /// Supporting line shown when the row is highlighted.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// Source badge such as `project`, `skill` or `builtin`.
    #[prop(skip_none)]
    pub source: Option<SharedString>,
    /// Places the item in the leading `Recent` group.
    #[prop(default)]
    pub recent: bool,
}

impl CommandItemMeta {
    /// Metadata for `id`.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            description: None,
            source: None,
            recent: false,
        }
    }

    /// Sets the selected detail.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the source badge.
    pub fn source(mut self, source: impl Into<SharedString>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Marks the item as recently used.
    pub fn recent(mut self) -> Self {
        self.recent = true;
        self
    }
}

/// Props for [`Command`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandProps {
    /// Commands.
    #[prop(default)]
    pub items: Prop<Vec<CommandItem>>,
    /// Controlled query.
    pub query: Prop<Option<SharedString>>,
    /// Initial query.
    pub default_query: Prop<Option<SharedString>>,
    /// Search placeholder.
    pub placeholder: Prop<Option<SharedString>>,
    /// Text while no item matches.
    pub empty: Prop<Option<SharedString>>,
    /// Focuses the search field.
    #[prop(default)]
    pub auto_focus: Prop<bool>,
    /// Spoken label.
    pub accessibility_label: Prop<Option<SharedString>>,
    /// Draws a row instead of the default [`CommandRow`].
    pub render_item: Prop<Option<Renderer<CommandEntry>>>,
    /// Draws a section heading instead of the default [`CommandHeading`].
    pub render_group: Prop<Option<Renderer<CommandGroup>>>,
    /// The typed trigger character that opened the palette, such as `/`, `@`
    /// or `#`.
    pub trigger: Prop<Option<SharedString>>,
    /// Optional descriptions, source badges and recent flags keyed by item id.
    #[prop(default)]
    pub meta: Prop<Vec<CommandItemMeta>>,
    /// Places recent metadata items in a leading `Recent` group.
    #[prop(default = true)]
    pub show_recent: Prop<bool>,
    /// Shows the selected row's description on the right.
    #[prop(default = true)]
    pub show_detail: Prop<bool>,
    /// Shows the footer key hints.
    #[prop(default = true)]
    pub show_footer_hints: Prop<bool>,
    /// A suggested command or hint shown under the empty message.
    pub empty_suggestion: Prop<Option<SharedString>>,
}

/// Events emitted by [`Command`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandEvents {
    /// A command was chosen.
    #[args(id)]
    Select(SharedString),
    /// The query changed.
    #[args(query)]
    QueryChange(SharedString),
    /// Escape was pressed with an empty query.
    Cancel,
    /// The highlighted row changed.
    #[args(id)]
    HighlightChange(Option<SharedString>),
}

fn checked_mark() -> AnyElement {
    view()
        .app_class(Some(SharedString::from(ROW_CHECK)))
        .child(pixel_icon_inline(
            "check",
            PixelIconSize::Xs,
            PixelIconTone::Inherit,
        ))
        .into_element()
}

fn meta_for<'a>(meta: &'a [CommandItemMeta], id: &str) -> Option<&'a CommandItemMeta> {
    meta.iter().find(|item| item.id.as_str() == id)
}

fn arranged_items(
    items: Vec<CommandItem>,
    meta: &[CommandItemMeta],
    show_recent: bool,
) -> Vec<CommandItem> {
    if !show_recent || !meta.iter().any(|item| item.recent) {
        return items;
    }
    let is_recent = |id: &str| meta_for(meta, id).is_some_and(|item| item.recent);
    let mut recent: Vec<CommandItem> = items
        .iter()
        .filter(|item| is_recent(item.id.as_str()))
        .cloned()
        .map(|mut item| {
            item.group = Some(SharedString::from("Recent"));
            item
        })
        .collect();
    let rest = items
        .into_iter()
        .filter(|item| !is_recent(item.id.as_str()));
    recent.extend(rest);
    recent
}

/// A command palette with native filtering and keyboard navigation.
#[component]
pub fn Command(props: CommandProps, cx: Scope<CommandEvents>) -> impl IntoElement {
    let render_item = props.render_item;
    let render_group = props.render_group;
    let meta = props.meta;
    let show_recent = props.show_recent;
    let show_detail = props.show_detail;
    let highlighted = signal(None::<SharedString>);
    let arranged =
        computed(move || arranged_items(props.items.get(), &meta.get(), show_recent.get()));
    let inner = nsh_base::command()
        .app_class(Some(SharedString::from(INNER)))
        .items(move || arranged.get())
        .query(props.query)
        .default_query(props.default_query)
        .placeholder(props.placeholder)
        .auto_focus(props.auto_focus)
        .accessibility_label(props.accessibility_label)
        .search_bar_class(SEARCH_BAR)
        .search_prefix(pixel_icon_inline(
            "search",
            PixelIconSize::Sm,
            PixelIconTone::Muted,
        ))
        .search_class(SEARCH)
        .list_class(LIST)
        .item_class(ITEM)
        .group_class(GROUP)
        .separator_class(SEPARATOR)
        .render_item(move |entry: &CommandEntry| {
            if let Some(render) = render_item.get() {
                return render
                    .render(entry.id.clone(), entry.clone())
                    .into_element();
            }
            let entry = entry.clone();
            let id_mark = entry.id.clone();
            let id_detail = entry.id.clone();
            let label = entry.label.clone();
            let shortcut = entry.shortcut_label.clone();
            let checked = entry.checked;
            let detail = meta
                .get_untracked()
                .into_iter()
                .find(|item| item.id == entry.id);
            let description = detail.as_ref().and_then(|item| item.description.clone());
            let source = detail.as_ref().and_then(|item| item.source.clone());
            let row = view()
                .app_class(Some(SharedString::from(ROW_COPY)))
                .child(dynamic(move || {
                    let is_active = highlighted.get().as_deref() == Some(id_mark.as_str());
                    text(if is_active { "▸" } else { " " }).app_class(Some(SharedString::from(
                        if is_active {
                            ROW_MARKER
                        } else {
                            ROW_MARKER_OFF
                        },
                    )))
                }))
                .child(text(label))
                .child(dynamic(move || {
                    let is_active = highlighted
                        .get()
                        .as_deref()
                        .is_some_and(|id| id == id_detail.as_str());
                    (is_active && show_detail.get())
                        .then(|| description.clone())
                        .flatten()
                        .map(|description| {
                            text(description).app_class(Some(SharedString::from(ROW_DETAIL)))
                        })
                }))
                .child(dynamic(move || {
                    source.clone().map(|source| {
                        text(format!("[{source}]")).app_class(Some(SharedString::from(ROW_SOURCE)))
                    })
                }))
                .child(dynamic(move || {
                    shortcut.clone().map(|keys| {
                        kbd()
                            .label(Some(keys))
                            .app_class(Some(SharedString::from(SHORTCUT)))
                    })
                }))
                .child(dynamic(move || checked.then(checked_mark)));
            row.into_element()
        })
        .render_group(move |group: &CommandGroup| {
            if let Some(render) = render_group.get() {
                return render
                    .render(group.heading.clone(), group.clone())
                    .into_element();
            }
            text(format!(":: {}", group.heading))
                .app_class(Some(SharedString::from(GROUP)))
                .into_element()
        })
        .empty(dynamic(move || {
            props.empty.get().map(|value| {
                let mut empty = view()
                    .app_class(Some(SharedString::from(EMPTY)))
                    .child(text(value));
                if let Some(suggestion) = props.empty_suggestion.get() {
                    empty = empty.child(
                        text(format!("try {suggestion}"))
                            .app_class(Some(SharedString::from(EMPTY_SUGGESTION))),
                    );
                }
                empty.into_element()
            })
        }))
        .on_highlight_change(move |id: &Option<SharedString>| {
            untracked(|| highlighted.set(id.clone()));
            cx.emit(CommandEvents::HighlightChange(id.clone()));
        })
        .on_select(move |id: &SharedString| cx.emit(CommandEvents::Select(id.clone())))
        .on_query_change(move |query: &SharedString| {
            cx.emit(CommandEvents::QueryChange(query.clone()))
        })
        .on_cancel(move || cx.emit(CommandEvents::Cancel));

    view()
        .app_class(Some(SharedString::from(ROOT)))
        .child(dynamic(move || {
            props.trigger.get().map(|trigger| {
                let noun = match trigger.as_str() {
                    "@" => "Mentions",
                    "#" => "Memory",
                    "/" => "Commands",
                    _ => "Palette",
                };
                view()
                    .app_class(Some(SharedString::from(TRIGGER_HEADER)))
                    .child(text(trigger).app_class(Some(SharedString::from(TRIGGER))))
                    .child(text(noun).app_class(Some(SharedString::from(TRIGGER_TITLE))))
                    .into_element()
            })
        }))
        .child(inner)
        .child(dynamic(move || {
            if !props.show_footer_hints.get() {
                return None;
            }
            Some(
                view()
                    .app_class(Some(SharedString::from(FOOTER)))
                    .child(kbd().label(SharedString::from("↑↓")))
                    .child(text("Select").app_class(Some(SharedString::from(FOOTER_HINT))))
                    .child(kbd().label(SharedString::from("Enter")))
                    .child(text("Run").app_class(Some(SharedString::from(FOOTER_HINT))))
                    .child(kbd().label(SharedString::from("Esc")))
                    .child(text("Close").app_class(Some(SharedString::from(FOOTER_HINT))))
                    .into_element(),
            )
        }))
}

/// Props for [`CommandRow`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandRowProps {
    /// The entry the palette hands `renderItem`.
    pub entry: Prop<CommandEntry>,
    /// Drawn before the label.
    pub lead: Prop<Option<Slot>>,
    /// A second line under the label.
    pub detail: Prop<Option<SharedString>>,
    /// A trailing note, left of the shortcut.
    pub note: Prop<Option<SharedString>>,
}

/// A row of the palette, as `renderItem` draws it by default: an optional
/// `lead`, the label, a `detail` under it, a `note`, the shortcut's keys and
/// a check for the item in effect.
#[component]
pub fn CommandRow(props: CommandRowProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let lead = props.lead;
    let entry = props.entry;
    let detail = props.detail;
    let note = props.note;
    let label = entry.with(|entry| entry.label.clone());
    let shortcut = entry.with(|entry| entry.shortcut_label.clone());
    let checked = entry.with(|entry| entry.checked);
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .slot(lead.get_untracked(), |lead| lead)
        .child(
            view()
                .flex_col()
                .flex_1()
                .child(text(label))
                .child(dynamic(move || {
                    detail.get().map(|value| {
                        text(value)
                            .app_class(Some(SharedString::from("text-muted-foreground")))
                            .into_element()
                    })
                })),
        )
        .child(dynamic(move || {
            note.get().map(|value| {
                text(value)
                    .app_class(Some(SharedString::from("text-muted-foreground")))
                    .into_element()
            })
        }))
        .child(dynamic(move || {
            shortcut
                .clone()
                .map(|keys| kbd().label(keys).into_element())
        }))
        .child(dynamic(move || checked.then(checked_mark)))
}

/// Props for [`CommandHeading`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandHeadingProps {
    /// The group the palette hands `renderGroup`.
    pub group: Prop<CommandGroup>,
}

/// A section's heading.
#[component]
pub fn CommandHeading(props: CommandHeadingProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let heading = props.group.with(|group| group.heading.clone());
    text(move || heading.to_string()).app_class(Some(SharedString::from(GROUP)))
}

/// Props for [`CommandEmpty`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandEmptyProps {
    /// The message while nothing matches.
    pub label: Prop<Option<SharedString>>,
}

/// What the palette shows while no item matches.
#[component]
pub fn CommandEmpty(props: CommandEmptyProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    let label = props.label;
    text(move || label.get().unwrap_or_default()).app_class(Some(SharedString::from(EMPTY)))
}

/// Props for [`CommandShortcut`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandShortcutProps {
    /// Keystroke text.
    pub keys: Prop<SharedString>,
}

/// A presentational command shortcut: a key cap naming the keystroke.
#[component]
pub fn CommandShortcut(props: CommandShortcutProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    kbd().label(props.keys.get_untracked())
}

/// Props for [`CommandSeparator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommandSeparatorProps {}

/// A presentational rule between two sections.
#[component]
pub fn CommandSeparator(_props: CommandSeparatorProps, _cx: Scope<NoEvent>) -> impl IntoElement {
    view().app_class(Some(SharedString::from(SEPARATOR)))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<Command>();
    registry.register::<CommandRow>();
    registry.register::<CommandHeading>();
    registry.register::<CommandEmpty>();
    registry.register::<CommandShortcut>();
    registry.register::<CommandSeparator>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            INNER,
            TRIGGER_HEADER,
            TRIGGER,
            TRIGGER_TITLE,
            FOOTER,
            FOOTER_HINT,
            ROW_MARKER,
            ROW_MARKER_OFF,
            ROW_CHECK,
            ROW_COPY,
            ROW_DETAIL,
            ROW_SOURCE,
            SEARCH_BAR,
            SEARCH,
            LIST,
            ITEM,
            GROUP,
            SEPARATOR,
            SHORTCUT,
            EMPTY,
            EMPTY_SUGGESTION,
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
