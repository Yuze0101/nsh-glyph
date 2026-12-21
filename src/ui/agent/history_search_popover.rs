//! Reverse-search over the host's composer input history.

use nsh_base::{OpenChangeReason, PopoverEvent as BasePopoverEvent};
use nsh_core::element::ElementTarget;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::button::{ButtonSize, ButtonVariant, button};
use crate::ui::foundation::dialect::Dialect;
use crate::ui::foundation::pixel_icon::{PixelIconSize, PixelIconTone, pixel_icon_inline};
use crate::ui::kbd::kbd;

const POPUP: &str = "z-50 w-[420px] max-w-full border border-border bg-popover \
    font-mono text-popover-foreground";
const CONTENT: &str = "flex w-full min-w-0 flex-col gap-2 p-2.5";
const SEARCH_ROW: &str = "flex h-9 min-w-0 flex-row items-center gap-2 border border-input \
    bg-card px-2.5 focus-within:border-primary focus-within:ring-2 focus-within:ring-ring";
const SEARCH_PREFIX: &str = "shrink-0 font-mono text-[13px] font-bold text-muted-foreground";
const SEARCH_INPUT: &str = "h-8 min-w-0 flex-1 border-0 bg-transparent p-0 font-mono text-[13px] \
    text-foreground outline-none placeholder:text-muted-foreground focus-visible:ring-0";
const COUNTER: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums \
    text-muted-foreground";
const COUNTER_EMPTY: &str = "shrink-0 font-mono text-[11px] font-bold tabular-nums \
    text-destructive";
const LIST: &str = "max-h-[232px] w-full min-w-0";
const LIST_6: &str = "max-h-[174px] w-full min-w-0";
const LIST_4: &str = "max-h-[116px] w-full min-w-0";
const LIST_INNER: &str = "flex w-full min-w-0 flex-col";
const ROW: &str = "flex min-h-8 w-full min-w-0 shrink-0 cursor-pointer flex-row items-center \
    gap-2 border-b border-border border-l-2 border-l-transparent px-2 py-1 text-left \
    font-mono text-[13px] text-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring";
const ROW_SELECTED: &str = "border-l-2 border-l-primary bg-secondary text-foreground";
const ROW_MARKER: &str = "w-2 shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const ROW_TEXT: &str = "min-w-0 flex-1 truncate font-mono text-[13px] text-foreground";
const ROW_TIME: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const HIT_PLAIN: &str = "font-normal";
const HIT_UNSELECTED: &str = "bg-secondary font-bold text-accent-foreground underline";
const HIT_SELECTED: &str = "bg-primary font-bold text-primary-foreground";
const EMPTY_ROW: &str = "flex min-h-12 w-full flex-row flex-wrap items-center justify-between \
    gap-2 px-2 py-2 font-mono text-[11px] text-muted-foreground";
const EMPTY_TEXT: &str = "font-mono text-[11px] text-muted-foreground";
const FOOTER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 border-t border-border \
    px-1 pt-2 font-mono text-[11px] text-muted-foreground";
const FOOTER_GROUP: &str = "inline-flex shrink-0 flex-row items-center gap-1";
const SCOPE: &str = "mr-auto shrink-0 font-mono text-[11px] font-bold text-muted-foreground";

/// One composer input history entry supplied by the host.
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct HistoryEntry {
    /// Stable identifier.
    pub id: SharedString,
    /// The text that was submitted earlier.
    pub text: SharedString,
    /// Optional short timestamp or age (`14:02`, `2m`).
    #[prop(skip_none)]
    pub time: Option<SharedString>,
}

impl HistoryEntry {
    /// An entry with a stable id and text.
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            time: None,
        }
    }

    /// Sets the right-aligned time label.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }
}

/// Props for [`HistorySearchPopover`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct HistorySearchPopoverProps {
    /// Whether the host wants the popover open; with no entries it stays
    /// closed and takes no space.
    #[prop(default)]
    pub open: Prop<bool>,
    /// History entries for the current project, newest first.
    #[prop(default)]
    pub entries: Prop<Vec<HistoryEntry>>,
    /// Controlled search text.
    pub query: Prop<Option<SharedString>>,
    /// Initial search text when uncontrolled.
    pub default_query: Prop<Option<SharedString>>,
    /// The composer text before opening; `Restore` returns it on Escape.
    pub original: Prop<Option<SharedString>>,
    /// The composer view the popup is placed against.
    pub anchor: Prop<Option<ElementTarget>>,
    /// Preferred placement around the composer.
    #[prop(default)]
    pub placement: Prop<Placement>,
    /// Alignment along that side.
    #[prop(default)]
    pub align: Prop<Align>,
    /// Project scope shown in the footer (`nsh-glyph`).
    pub project: Prop<Option<SharedString>>,
    /// Search placeholder.
    pub placeholder: Prop<Option<SharedString>>,
    /// Empty-result copy.
    pub empty_label: Prop<Option<SharedString>>,
    /// Rows shown before the list scrolls; defaults to eight.
    #[prop(default = 8)]
    pub max_visible: Prop<u32>,
    /// Spoken label for the search field.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`HistorySearchPopover`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HistorySearchPopoverEvent {
    /// The search query changed.
    #[args(query)]
    QueryChange(SharedString),
    /// The chosen entry should fill the composer input (never send it).
    #[args(text)]
    Select(SharedString),
    /// Escape closed the popover; restore this original composer text.
    #[args(original)]
    Restore(SharedString),
    /// The popover opened or closed.
    #[args(open)]
    OpenChange(bool),
}

/// A matching range in the lowercased haystack.
fn find_ranges(text: &str, needle: &str) -> Vec<(usize, usize)> {
    if needle.is_empty() {
        return Vec::new();
    }
    let haystack: Vec<char> = text.chars().collect();
    let lower: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
    let query: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if query.len() > lower.len() || lower.len() != haystack.len() {
        return Vec::new();
    }
    let mut ranges = Vec::new();
    let mut index = 0;
    while index + query.len() <= lower.len() {
        if lower[index..index + query.len()] == query[..] {
            ranges.push((index, index + query.len()));
            index += query.len();
        } else {
            index += 1;
        }
    }
    ranges
}

/// Splits `text` into `(segment, matched)` pieces for highlighting.
fn highlight_segments(text: &str, needle: &str) -> Vec<(String, bool)> {
    let ranges = find_ranges(text, needle);
    if ranges.is_empty() {
        return vec![(text.to_owned(), false)];
    }
    let chars: Vec<char> = text.chars().collect();
    let mut segments = Vec::new();
    let mut cursor = 0;
    for (start, end) in ranges {
        if start > cursor {
            segments.push((chars[cursor..start].iter().collect(), false));
        }
        segments.push((chars[start..end].iter().collect(), true));
        cursor = end;
    }
    if cursor < chars.len() {
        segments.push((chars[cursor..].iter().collect(), false));
    }
    segments
}

/// Filters entries by a case-insensitive substring.
fn filter_entries(entries: &[HistoryEntry], query: &str) -> Vec<HistoryEntry> {
    let needle = query.trim().to_lowercase();
    entries
        .iter()
        .filter(|entry| needle.is_empty() || entry.text.to_lowercase().contains(&needle))
        .cloned()
        .collect()
}

fn list_height(max_visible: u32) -> &'static str {
    match max_visible {
        0..=4 => LIST_4,
        5..=6 => LIST_6,
        _ => LIST,
    }
}

/// A reverse-search popover over composer input history.
#[component]
pub fn HistorySearchPopover(
    props: HistorySearchPopoverProps,
    cx: Scope<HistorySearchPopoverEvent>,
) -> impl IntoElement {
    let own_query = signal(props.default_query.get_untracked().unwrap_or_default());
    let query = computed(move || props.query.get().unwrap_or_else(|| own_query.get()));
    let input_ref = element_ref();
    let selected = signal(0usize);
    let restored = signal(false);
    let matches = computed(move || filter_entries(&props.entries.get(), &query.get()));
    let last_query = stored(query.get_untracked());
    effect(move || {
        let current = query.get();
        let changed = last_query.replace(current.clone()) != current;
        let count = matches.get().len();
        if changed || selected.get() >= count {
            untracked(|| selected.set(0));
        }
    });
    let set_query = move |next: SharedString| {
        if props.query.get_untracked().is_none() {
            untracked(|| own_query.set(next.clone()));
        }
        cx.emit(HistorySearchPopoverEvent::QueryChange(next));
    };
    let clear_query = move || {
        set_query(SharedString::default());
        untracked(|| selected.set(0));
    };
    let choose = move |index: usize| {
        if let Some(entry) = matches.get().get(index) {
            cx.emit(HistorySearchPopoverEvent::Select(entry.text.clone()));
        }
    };
    let restore = move || {
        if untracked(|| restored.get_untracked()) {
            return;
        }
        untracked(|| restored.set(true));
        let original = props.original.get_untracked().unwrap_or_default();
        cx.emit(HistorySearchPopoverEvent::Restore(original));
        cx.emit(HistorySearchPopoverEvent::OpenChange(false));
    };
    let move_selection = move |delta: isize| {
        let count = matches.get().len();
        if count == 0 {
            return;
        }
        untracked(|| {
            selected.update(|index| {
                let count = count as isize;
                *index = ((*index as isize + delta) % count + count) as usize % count as usize;
            });
        });
    };
    let effective_open = computed(move || props.open.get() && !props.entries.get().is_empty());
    let open_for_popover = effective_open;
    let terminal = !Dialect::current().has_pixel();
    let placeholder = props.placeholder;
    let empty_label = props.empty_label;
    let project = props.project;
    let max_visible = props.max_visible;
    view().child(
        nsh_base::popover()
            .open(move || Some(open_for_popover.get()))
            .default_open(false)
            .placement(props.placement)
            .align(props.align)
            .offset(|| Points(4.0))
            .margin(|| Points(8.0))
            .anchor(move || props.anchor.get())
            .close_on_escape(true)
            .close_on_press_outside(true)
            .popup_class(Some(SharedString::from(POPUP)))
            .on_open(move || {
                untracked(|| restored.set(false));
                input_ref.focus();
            })
            .on_open_change(move |event: &BasePopoverEvent| {
                if let BasePopoverEvent::OpenChange(open, reason) = event
                    && !*open
                {
                    if *reason == OpenChangeReason::Cancel {
                        restore();
                    } else {
                        cx.emit(HistorySearchPopoverEvent::OpenChange(false));
                    }
                }
            })
            .child(dynamic(move || {
                let query_value = query.get();
                let found = matches.get();
                let count = found.len();
                let current = selected.get().min(count.saturating_sub(1));
                let counter_text = if count == 0 {
                    SharedString::from("0/0")
                } else {
                    SharedString::from(format!("{}/{}", current + 1, count))
                };
                let input_label = props
                    .accessibility_label
                    .get()
                    .unwrap_or_else(|| SharedString::from("Search history"));
                let placeholder_text = placeholder
                    .get()
                    .unwrap_or_else(|| SharedString::from("Search history..."));
                let search =
                    view()
                        .app_class(Some(SharedString::from(SEARCH_ROW)))
                        .child(if terminal {
                            text("/")
                                .accessibility_elements_hidden(true)
                                .app_class(Some(SharedString::from(SEARCH_PREFIX)))
                                .into_element()
                        } else {
                            pixel_icon_inline("search", PixelIconSize::Xs, PixelIconTone::Muted)
                        })
                        .child(
                            nsh_base::input()
                                .element_ref(&input_ref)
                                .value(move || {
                                    props
                                        .query
                                        .get()
                                        .unwrap_or_else(|| own_query.get())
                                        .to_string()
                                })
                                .placeholder({
                                    let placeholder_text = placeholder_text.clone();
                                    move || placeholder_text.to_string()
                                })
                                .label(input_label)
                                .app_class(Some(SharedString::from(SEARCH_INPUT)))
                                .on_change({
                                    let set_query = set_query;
                                    move |value: &str| {
                                        set_query(SharedString::from(value.to_owned()));
                                    }
                                })
                                .on_key_press(move |key: &str| match key {
                                    "ArrowUp" => move_selection(-1),
                                    "ArrowDown" => move_selection(1),
                                    "Enter" => choose(untracked(|| selected.get())),
                                    "Escape" => restore(),
                                    _ => {}
                                }),
                        )
                        .child(text(counter_text).app_class(Some(SharedString::from(
                            if count == 0 { COUNTER_EMPTY } else { COUNTER },
                        ))));
                let height_class = list_height(max_visible.get());
                let mut list = view().app_class(Some(SharedString::from(height_class)));
                if count == 0 {
                    let mut empty = view().app_class(Some(SharedString::from(EMPTY_ROW))).child(
                        text(
                            empty_label
                                .get()
                                .unwrap_or_else(|| SharedString::from("No matching history")),
                        )
                        .app_class(Some(SharedString::from(EMPTY_TEXT))),
                    );
                    if !query_value.trim().is_empty() {
                        empty = empty.child(
                            button()
                                .label(Some(SharedString::from("Clear")))
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::Xs)
                                .on_press(clear_query),
                        );
                    }
                    list = list.child(empty);
                } else {
                    let mut rows = view().app_class(Some(SharedString::from(LIST_INNER)));
                    for (index, entry) in found.iter().enumerate() {
                        let is_selected = index == current;
                        let row_selected = is_selected;
                        let segments = highlight_segments(&entry.text, query_value.trim());
                        let mut row_text = view().app_class(Some(SharedString::from(ROW_TEXT)));
                        for (segment, hit) in segments {
                            if hit {
                                let rendered = if terminal {
                                    format!("[{segment}]")
                                } else {
                                    segment
                                };
                                row_text = row_text.child(text(rendered).app_class(Some(
                                    SharedString::from(if terminal {
                                        HIT_UNSELECTED
                                    } else if is_selected {
                                        HIT_SELECTED
                                    } else {
                                        HIT_UNSELECTED
                                    }),
                                )));
                            } else {
                                row_text = row_text.child(
                                    text(segment).app_class(Some(SharedString::from(HIT_PLAIN))),
                                );
                            }
                        }
                        let mut row = view()
                            .role(AccessibilityRole::Option)
                            .label(entry.text.clone())
                            .accessibility_state(move || AccessibilityState {
                                selected: row_selected,
                                ..AccessibilityState::default()
                            })
                            .app_class(Some(cn([ROW, if is_selected { ROW_SELECTED } else { "" }])))
                            .on_press(move |_: &()| {
                                untracked(|| selected.set(index));
                                choose(index);
                            })
                            .child(
                                text(if is_selected { "›" } else { " " })
                                    .accessibility_elements_hidden(true)
                                    .app_class(Some(SharedString::from(ROW_MARKER))),
                            )
                            .child(row_text);
                        if let Some(time) = entry.time.clone() {
                            row =
                                row.child(text(time).app_class(Some(SharedString::from(ROW_TIME))));
                        }
                        rows = rows.child(row);
                    }
                    list = list.child(
                        scroll()
                            .app_class(Some(SharedString::from(height_class)))
                            .child(rows),
                    );
                }
                let mut footer = view().app_class(Some(SharedString::from(FOOTER)));
                if let Some(project) = project.get() {
                    footer = footer.child(
                        text(format!(":: {project}")).app_class(Some(SharedString::from(SCOPE))),
                    );
                }
                footer = footer
                    .child(
                        view()
                            .app_class(Some(SharedString::from(FOOTER_GROUP)))
                            .child(kbd().label(Some(SharedString::from("↑↓"))))
                            .child(text("select")),
                    )
                    .child(
                        view()
                            .app_class(Some(SharedString::from(FOOTER_GROUP)))
                            .child(kbd().label(Some(SharedString::from("Enter"))))
                            .child(text("fill")),
                    )
                    .child(
                        view()
                            .app_class(Some(SharedString::from(FOOTER_GROUP)))
                            .child(kbd().label(Some(SharedString::from("Esc"))))
                            .child(text("restore")),
                    );
                Some(
                    view()
                        .app_class(Some(SharedString::from(CONTENT)))
                        .child(search)
                        .child(list)
                        .child(footer)
                        .into_element(),
                )
            })),
    )
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<HistorySearchPopover>();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cn::cn;

    #[test]
    fn every_class_is_known_to_nsh() {
        let unknown = crate::cn::unknown_classes(&cn([
            POPUP,
            CONTENT,
            SEARCH_ROW,
            SEARCH_PREFIX,
            SEARCH_INPUT,
            COUNTER,
            COUNTER_EMPTY,
            LIST,
            LIST_6,
            LIST_4,
            LIST_INNER,
            ROW,
            ROW_SELECTED,
            ROW_MARKER,
            ROW_TEXT,
            ROW_TIME,
            HIT_PLAIN,
            HIT_UNSELECTED,
            HIT_SELECTED,
            EMPTY_ROW,
            EMPTY_TEXT,
            FOOTER,
            FOOTER_GROUP,
            SCOPE,
        ]));
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }

    #[test]
    fn filters_and_highlights_case_insensitive_matches() {
        let entries = vec![
            HistoryEntry::new("a", "cargo test --all-targets"),
            HistoryEntry::new("b", "git status"),
            HistoryEntry::new("c", "Cargo fmt"),
        ];
        let found = filter_entries(&entries, "CARGO");
        assert_eq!(found.len(), 2);
        assert_eq!(
            highlight_segments("cargo test", "cargo"),
            vec![("cargo".to_owned(), true), (" test".to_owned(), false)]
        );
        assert_eq!(
            highlight_segments("git status", "cargo"),
            vec![("git status".to_owned(), false)]
        );
    }
}
