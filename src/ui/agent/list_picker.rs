//! A searchable, keyboard-driven, grouping list picker that makes no model assumptions.

use nsh_core::Checked;
use nsh_core::keymap::When;
use nsh_core::prelude::*;

use crate::cn::cn;
use crate::ui::foundation::dialect::Dialect;

const ROOT: &str = "flex w-full min-w-0 flex-col border border-border bg-popover font-mono \
    text-popover-foreground";
const SEARCH_ROW: &str = "flex h-9 min-w-0 flex-row items-center gap-2 border-b border-border \
    bg-background px-2.5";
const SEARCH_PREFIX: &str = "shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const SEARCH: &str = "h-8 min-w-0 flex-1 border-0 bg-transparent p-0 font-mono text-[13px] \
    text-foreground outline-none placeholder:text-muted-foreground focus-visible:ring-0";
const CLEAR: &str = "flex h-6 shrink-0 cursor-pointer items-center justify-center border \
    border-border bg-card px-1.5 font-mono text-[11px] font-bold text-muted-foreground \
    hover:border-foreground hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground \
    disabled:border-border";
const LIST: &str = "flex min-w-0 flex-col p-1";
const GROUP_HEADER: &str = "flex min-h-6 items-center border-b border-border bg-background \
    px-2 font-mono text-[11px] font-bold text-muted-foreground";
const GROUP_HEADER_OFF: &str = "flex min-h-6 items-center border-b border-border bg-muted \
    px-2 font-mono text-[11px] font-bold text-muted-foreground";
const ROW_WRAP: &str = "flex min-h-7 min-w-0 flex-row items-stretch border-b border-transparent \
    last:border-b-0";
const ROW_WRAP_SELECTED: &str = "border-l-2 border-l-primary bg-secondary";
const ROW_MAIN: &str = "flex min-h-7 min-w-0 flex-1 cursor-pointer flex-row items-center gap-2 \
    border-0 bg-transparent px-1.5 py-1 text-left font-mono text-[13px] text-foreground \
    hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const MARKER: &str = "w-3 shrink-0 font-mono text-[11px] font-bold text-accent-foreground";
const MARKER_OFF: &str = "w-3 shrink-0 font-mono text-[11px] font-bold text-muted-foreground";
const LABEL: &str = "min-w-0 shrink truncate font-mono text-[13px] font-bold text-foreground";
const DESC: &str = "min-w-0 flex-1 truncate font-mono text-[11px] text-muted-foreground";
const META: &str = "shrink-0 font-mono text-[11px] tabular-nums text-muted-foreground";
const BADGE: &str = "shrink-0 border border-border px-1 py-0.5 font-mono text-[11px] font-bold \
    text-muted-foreground";
const REASON: &str = "shrink-0 max-w-[38%] truncate font-mono text-[11px] font-bold \
    text-destructive";
const STAR: &str = "flex w-7 shrink-0 cursor-pointer items-center justify-center border-0 \
    border-l border-border bg-transparent font-mono text-[13px] text-muted-foreground \
    hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const STAR_ON: &str = "flex w-7 shrink-0 cursor-pointer items-center justify-center border-0 \
    border-l border-border bg-secondary font-mono text-[13px] text-accent-foreground \
    hover:bg-accent hover:text-accent-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground";
const EMPTY: &str = "flex min-h-16 flex-col items-center justify-center gap-2 px-3 py-4 \
    font-mono text-[11px] text-muted-foreground";
const EMPTY_ACTION: &str = "cursor-pointer border border-border bg-card px-2 py-1 font-mono \
    text-[11px] font-bold text-foreground hover:bg-secondary hover:text-foreground \
    focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring \
    disabled:pointer-events-none disabled:bg-muted disabled:text-muted-foreground \
    disabled:border-border";
const SKELETON: &str = "flex min-h-7 items-center gap-2 border-b border-border px-2.5 \
    last:border-b-0";
const SKELETON_BLOCK: &str = "h-2 min-w-0 flex-1 bg-muted";
const SKELETON_SHORT: &str = "h-2 w-10 shrink-0 bg-muted";
const SKELETON_TERMINAL: &str = "flex h-5 items-center px-2 font-mono text-[11px] \
    text-muted-foreground";
const FOOTER: &str = "flex min-w-0 flex-row flex-wrap items-center gap-2 border-t border-border \
    bg-background px-2.5 py-1.5 font-mono text-[11px] text-muted-foreground";
const KEY: &str = "border border-border px-1 font-mono text-[11px] font-bold \
    text-muted-foreground";

/// One row of a [`ListPicker`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct ListPickerItem {
    /// Stable identifier returned by selection.
    pub id: SharedString,
    /// Primary label.
    pub label: SharedString,
    /// Optional supporting description.
    #[prop(skip_none)]
    pub description: Option<SharedString>,
    /// Right-aligned metadata (`256k`, `local`).
    #[prop(skip_none)]
    pub meta: Option<SharedString>,
    /// Optional badge text (`new`, `beta`).
    #[prop(skip_none)]
    pub badge: Option<SharedString>,
    /// Optional section heading.
    #[prop(skip_none)]
    pub group: Option<SharedString>,
    /// Row cannot be selected.
    #[prop(default)]
    pub disabled: bool,
    /// Visible reason when disabled.
    #[prop(skip_none)]
    pub disabled_reason: Option<SharedString>,
    /// Starts in the local favorites set.
    #[prop(default)]
    pub favorite: bool,
}

impl ListPickerItem {
    /// An item with a stable id and label.
    pub fn new(id: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            ..Self::default()
        }
    }

    /// Sets the optional group heading.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    /// Sets trailing metadata.
    pub fn meta(mut self, meta: impl Into<SharedString>) -> Self {
        self.meta = Some(meta.into());
        self
    }

    /// Marks this item unavailable with a reason.
    pub fn disabled(mut self, reason: impl Into<SharedString>) -> Self {
        self.disabled = true;
        self.disabled_reason = Some(reason.into());
        self
    }

    /// Starts this item in the favorites set.
    pub fn favorite(mut self) -> Self {
        self.favorite = true;
        self
    }
}

/// Props for [`ListPicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ListPickerProps {
    /// Rows supplied by the caller.
    #[prop(default)]
    pub items: Prop<Vec<ListPickerItem>>,
    /// Controlled selected id.
    pub value: Prop<Option<SharedString>>,
    /// Initial selected id when uncontrolled.
    pub default_value: Prop<Option<SharedString>>,
    /// Controlled search query.
    pub query: Prop<Option<SharedString>>,
    /// Initial search query.
    pub default_query: Prop<Option<SharedString>>,
    /// Search box placeholder.
    pub placeholder: Prop<Option<SharedString>>,
    /// Empty-state copy.
    pub empty_label: Prop<Option<SharedString>>,
    /// Filtered empty-state copy; `{query}` is substituted.
    pub no_results_label: Prop<Option<SharedString>>,
    /// A data load is in progress.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Blocks selection, search and favorites.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// Filters rows by the query.
    #[prop(default = true)]
    pub filterable: Prop<bool>,
    /// Shows favorite stars and accepts favorite changes.
    #[prop(default = true)]
    pub favorites_enabled: Prop<bool>,
    /// Controlled favorites ids.
    pub favorites: Prop<Option<Vec<SharedString>>>,
    /// Initial favorites ids; item-level `favorite` also contributes.
    #[prop(default)]
    pub default_favorites: Prop<Vec<SharedString>>,
    /// Spoken name for the listbox.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// Events emitted by [`ListPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ListPickerEvent {
    /// An enabled row was chosen.
    #[args(id)]
    Select(SharedString),
    /// The search query changed.
    #[args(query)]
    QueryChange(SharedString),
    /// The highlighted row changed.
    #[args(id)]
    HighlightChange(Option<SharedString>),
    /// A row's favorite state was toggled.
    #[args(id, favorite)]
    FavoriteChange(SharedString, bool),
    /// Escape was pressed or the picker was dismissed.
    Cancel,
}

fn shown_items(items: &[ListPickerItem], query: &str, filterable: bool) -> Vec<ListPickerItem> {
    let needle = query.trim().to_lowercase();
    items
        .iter()
        .filter(|item| {
            if !filterable || needle.is_empty() {
                return true;
            }
            let haystack = format!(
                "{} {} {} {} {}",
                item.label,
                item.description.as_deref().unwrap_or(""),
                item.meta.as_deref().unwrap_or(""),
                item.badge.as_deref().unwrap_or(""),
                item.group.as_deref().unwrap_or("")
            )
            .to_lowercase();
            haystack.contains(&needle)
        })
        .cloned()
        .collect()
}

fn group_unavailable(items: &[ListPickerItem], start: usize, group: &str) -> bool {
    items
        .iter()
        .skip(start)
        .take_while(|item| item.group.as_deref() == Some(group))
        .all(|item| item.disabled)
}

fn step_enabled(
    items: &[ListPickerItem],
    current: Option<&str>,
    delta: isize,
) -> Option<SharedString> {
    let enabled: Vec<&ListPickerItem> = items.iter().filter(|item| !item.disabled).collect();
    if enabled.is_empty() {
        return None;
    }
    let at = current.and_then(|id| enabled.iter().position(|item| item.id == id));
    let next = match (at, delta.signum()) {
        (None, 1) => 0,
        (None, _) => enabled.len() - 1,
        (Some(at), 1) => (at + 1) % enabled.len(),
        (Some(at), _) => (at + enabled.len() - 1) % enabled.len(),
    };
    Some(enabled[next].id.clone())
}

/// A filtered listbox with group headings, favorites and keyboard navigation.
#[component]
pub fn ListPicker(props: ListPickerProps, cx: Scope<ListPickerEvent>) -> impl IntoElement {
    let initial_query = props.default_query.get_untracked().unwrap_or_default();
    let own_query = signal(initial_query);
    let query = computed(move || props.query.get().unwrap_or_else(|| own_query.get()));
    let initial_value = props.default_value.get_untracked();
    let own_value = signal(initial_value.clone());
    let selected = computed(move || props.value.get().or_else(|| own_value.get()));
    let initial_favorites = {
        let mut favorites = props.default_favorites.get_untracked();
        for item in props.items.get_untracked() {
            if item.favorite && !favorites.contains(&item.id) {
                favorites.push(item.id);
            }
        }
        favorites
    };
    let own_favorites = signal(initial_favorites);
    let favorites = computed(move || props.favorites.get().unwrap_or_else(|| own_favorites.get()));
    let shown = computed(move || {
        shown_items(
            &props.items.get(),
            query.get().as_str(),
            props.filterable.get(),
        )
    });
    let own_active = signal(selected.get_untracked());
    let search_focused = signal(false);
    let active = computed(move || {
        let items = shown.get();
        let current = own_active.get();
        current
            .filter(|id| items.iter().any(|item| item.id == *id && !item.disabled))
            .or_else(|| {
                selected
                    .get()
                    .filter(|id| items.iter().any(|item| item.id == *id && !item.disabled))
            })
            .or_else(|| {
                items
                    .iter()
                    .find(|item| !item.disabled)
                    .map(|item| item.id.clone())
            })
    });
    let move_active = std::rc::Rc::new(move |delta: isize| {
        let items = shown.get_untracked();
        let current = active.get_untracked();
        let next = step_enabled(&items, current.as_deref(), delta);
        untracked(|| own_active.set(next.clone()));
        cx.emit(ListPickerEvent::HighlightChange(next));
    });
    let choose = std::rc::Rc::new(move |id: SharedString| {
        if props.disabled.get_untracked()
            || props
                .items
                .get_untracked()
                .iter()
                .find(|item| item.id == id)
                .is_none_or(|item| item.disabled)
        {
            return;
        }
        if props.value.get_untracked().is_none() {
            untracked(|| own_value.set(Some(id.clone())));
        }
        untracked(|| own_active.set(Some(id.clone())));
        cx.emit(ListPickerEvent::Select(id));
    });
    let clear = std::rc::Rc::new(move || {
        if untracked(|| props.disabled.get()) {
            return;
        }
        untracked(|| own_query.set(SharedString::default()));
        cx.emit(ListPickerEvent::QueryChange(SharedString::default()));
    });
    let move_active_effect = move_active.clone();
    effect(move || {
        if !search_focused.get() || props.disabled.get() {
            return;
        }
        let up = move_active_effect.clone();
        let down = move_active_effect.clone();
        on_key_with(
            "up",
            KeyOptions {
                when: When::Always,
                repeat: true,
                ..KeyOptions::default()
            },
            move |_| up(-1),
        );
        on_key_with(
            "down",
            KeyOptions {
                when: When::Always,
                repeat: true,
                ..KeyOptions::default()
            },
            move |_| down(1),
        );
        on_key_with(
            "escape",
            KeyOptions {
                when: When::Always,
                ..KeyOptions::default()
            },
            move |_| cx.emit(ListPickerEvent::Cancel),
        );
    });
    let choose_for_keys = choose.clone();

    view()
        .role(AccessibilityRole::Listbox)
        .optional_label(props.accessibility_label)
        .focusable(move || !props.disabled.get())
        .app_class(Some(SharedString::from(ROOT)))
        .on_key_down(move |event: &KeyEvent| {
            if event.is_composing || props.disabled.get_untracked() {
                return;
            }
            match event.key.as_str() {
                "ArrowDown" if !event.modifiers.ctrl && !event.modifiers.cmd => {
                    move_active(1);
                }
                "ArrowUp" if !event.modifiers.ctrl && !event.modifiers.cmd => {
                    move_active(-1);
                }
                "Enter" => {
                    if let Some(id) = active.get_untracked() {
                        choose_for_keys(id);
                    }
                }
                "Escape" => cx.emit(ListPickerEvent::Cancel),
                _ => {}
            }
        })
        .child({
            let clear_for_search = clear.clone();
            let choose_for_search = choose.clone();
            dynamic(move || {
                let disabled = props.disabled.get();
                let value = query.get();
                let clear_now = clear_for_search.clone();
                let choose_now = choose_for_search.clone();
                Some(
                    view()
                        .app_class(Some(SharedString::from(SEARCH_ROW)))
                        .child(text(":: SEARCH").app_class(Some(SharedString::from(SEARCH_PREFIX))))
                        .child(
                            nsh_base::input()
                                .value(move || value.to_string())
                                .placeholder(move || {
                                    props.placeholder.get().map_or_else(
                                        || "Search choices...".to_owned(),
                                        |value| value.to_string(),
                                    )
                                })
                                .disabled(disabled)
                                .auto_focus(false)
                                .label(SharedString::from("Filter choices"))
                                .app_class(Some(SharedString::from(SEARCH)))
                                .on_change(move |value: &str| {
                                    if untracked(|| props.disabled.get()) {
                                        return;
                                    }
                                    let value = SharedString::from(value.to_owned());
                                    if props.query.get_untracked().is_none() {
                                        untracked(|| own_query.set(value.clone()));
                                    }
                                    cx.emit(ListPickerEvent::QueryChange(value));
                                })
                                .on_submit(move |_: &str| {
                                    if let Some(id) = active.get_untracked() {
                                        choose_now(id);
                                    }
                                })
                                .on_focus(move || untracked(|| search_focused.set(true)))
                                .on_blur(move || untracked(|| search_focused.set(false))),
                        )
                        .child(dynamic(move || {
                            let clear_press = clear_now.clone();
                            (!props
                                .query
                                .get()
                                .unwrap_or_else(|| own_query.get())
                                .is_empty())
                            .then(|| {
                                view()
                                    .role(AccessibilityRole::Button)
                                    .label("Clear search")
                                    .disabled(disabled)
                                    .focusable(!disabled)
                                    .app_class(Some(SharedString::from(CLEAR)))
                                    .on_press(move |_: &()| clear_press())
                                    .child(text("× Clear"))
                            })
                        })),
                )
            })
        })
        .child(dynamic(move || {
            let loading = props.loading.get();
            if loading {
                let terminal = !Dialect::current().has_pixel();
                if terminal {
                    return Some(
                        view()
                            .app_class(Some(SharedString::from(SKELETON_TERMINAL)))
                            .child(text("[░░░░░░░░░░░░░░░░] loading choices"))
                            .into_element(),
                    );
                }
                let mut body = view().flex_col();
                for _ in 0..3 {
                    body =
                        body.child(
                            view()
                                .accessibility_elements_hidden(true)
                                .app_class(Some(SharedString::from(SKELETON)))
                                .child(view().app_class(Some(SharedString::from(
                                    "h-2 w-2 shrink-0 bg-muted",
                                ))))
                                .child(view().app_class(Some(SharedString::from(SKELETON_BLOCK))))
                                .child(view().app_class(Some(SharedString::from(SKELETON_SHORT)))),
                        );
                }
                return Some(body.into_element());
            }
            let choose_now = choose.clone();
            let items = shown.get();
            let original_count = props.items.get().len();
            let query_text = query.get();
            let disabled = props.disabled.get();
            if items.is_empty() {
                let message = if original_count == 0 {
                    props
                        .empty_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("No choices available"))
                } else {
                    let template = props
                        .no_results_label
                        .get()
                        .unwrap_or_else(|| SharedString::from("No matches for \"{query}\""));
                    SharedString::from(template.as_str().replace("{query}", query_text.as_str()))
                };
                let mut empty = view()
                    .app_class(Some(SharedString::from(EMPTY)))
                    .child(text(message));
                if original_count > 0 && !query_text.is_empty() {
                    let clear_now = clear.clone();
                    empty = empty.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label("Clear search")
                            .disabled(disabled)
                            .focusable(!disabled)
                            .app_class(Some(SharedString::from(EMPTY_ACTION)))
                            .on_press(move |_: &()| clear_now())
                            .child(text("Clear search")),
                    );
                }
                return Some(empty.into_element());
            }
            let selected_now = selected.get();
            let active_now = active.get();
            let favorites_now = favorites.get();
            let favorites_enabled = props.favorites_enabled.get();
            let mut list = view().app_class(Some(SharedString::from(LIST)));
            let mut last_group: Option<SharedString> = None;
            for (index, item) in items.iter().enumerate() {
                if let Some(group) = item.group.clone() {
                    if last_group.as_ref() != Some(&group) {
                        let unavailable = group_unavailable(&items, index, group.as_str());
                        list = list.child(
                            view()
                                .role(AccessibilityRole::Header)
                                .app_class(Some(SharedString::from(if unavailable {
                                    GROUP_HEADER_OFF
                                } else {
                                    GROUP_HEADER
                                })))
                                .child(text(if unavailable {
                                    format!(":: {group} · unavailable")
                                } else {
                                    format!(":: {group}")
                                })),
                        );
                        last_group = Some(group);
                    }
                } else {
                    last_group = None;
                }
                let id = item.id.clone();
                let id_for_press = id.clone();
                let id_for_hover = id.clone();
                let id_for_star = id.clone();
                let choose_row = choose_now.clone();
                let is_selected = selected_now.as_deref() == Some(item.id.as_str());
                let is_active = active_now.as_deref() == Some(item.id.as_str());
                let is_favorite = favorites_now.contains(&item.id);
                let item_disabled = disabled || item.disabled;
                let mut row = view().app_class(Some(if is_selected {
                    cn([ROW_WRAP, ROW_WRAP_SELECTED])
                } else {
                    SharedString::from(ROW_WRAP)
                }));
                row = row.child(
                    view()
                        .role(AccessibilityRole::Option)
                        .label(item.label.clone())
                        .disabled(item_disabled)
                        .focusable(!item_disabled)
                        .accessibility_state(move || AccessibilityState {
                            selected: is_selected,
                            disabled: item_disabled,
                            ..AccessibilityState::default()
                        })
                        .app_class(Some(SharedString::from(ROW_MAIN)))
                        .on_press(move |_: &()| choose_row(id_for_press.clone()))
                        .on_mouse_enter(move |_: &MouseEvent| {
                            if item_disabled {
                                return;
                            }
                            if active.get_untracked().as_deref() != Some(id_for_hover.as_str()) {
                                untracked(|| own_active.set(Some(id_for_hover.clone())));
                                cx.emit(ListPickerEvent::HighlightChange(Some(
                                    id_for_hover.clone(),
                                )));
                            }
                        })
                        .child(
                            view()
                                .accessibility_elements_hidden(true)
                                .app_class(Some(SharedString::from(if is_active {
                                    MARKER
                                } else {
                                    MARKER_OFF
                                })))
                                .child(text(if is_active || is_selected { "▸" } else { " " })),
                        )
                        .child(text(item.label.clone()).app_class(Some(SharedString::from(LABEL))))
                        .child(view().min_w_0().flex_1().child(dynamic({
                            let description = item.description.clone();
                            move || {
                                description.clone().map(|description| {
                                    text(description).app_class(Some(SharedString::from(DESC)))
                                })
                            }
                        })))
                        .child(dynamic({
                            let meta = item.meta.clone();
                            move || {
                                meta.clone().map(|meta| {
                                    text(meta).app_class(Some(SharedString::from(META)))
                                })
                            }
                        }))
                        .child(dynamic({
                            let badge = item.badge.clone();
                            move || {
                                badge.clone().map(|badge| {
                                    text(format!("[{badge}]"))
                                        .app_class(Some(SharedString::from(BADGE)))
                                })
                            }
                        }))
                        .child(dynamic({
                            let reason = item.disabled_reason.clone();
                            move || {
                                reason.clone().map(|reason| {
                                    text(reason).app_class(Some(SharedString::from(REASON)))
                                })
                            }
                        })),
                );
                if favorites_enabled {
                    row = row.child(
                        view()
                            .role(AccessibilityRole::Button)
                            .label(if is_favorite {
                                format!("Remove {} from favorites", item.label)
                            } else {
                                format!("Add {} to favorites", item.label)
                            })
                            .disabled(item_disabled)
                            .focusable(!item_disabled)
                            .accessibility_state(move || AccessibilityState {
                                pressed: Some(if is_favorite {
                                    Checked::True
                                } else {
                                    Checked::False
                                }),
                                disabled: item_disabled,
                                ..AccessibilityState::default()
                            })
                            .app_class(Some(SharedString::from(if is_favorite {
                                STAR_ON
                            } else {
                                STAR
                            })))
                            .on_press(move |_: &()| {
                                if item_disabled || untracked(|| props.disabled.get()) {
                                    return;
                                }
                                let mut next = favorites.get_untracked();
                                if next.contains(&id_for_star) {
                                    next.retain(|value| value != &id_for_star);
                                } else {
                                    next.push(id_for_star.clone());
                                }
                                if props.favorites.get_untracked().is_none() {
                                    untracked(|| own_favorites.set(next));
                                }
                                cx.emit(ListPickerEvent::FavoriteChange(
                                    id_for_star.clone(),
                                    !is_favorite,
                                ));
                            })
                            .child(text(if is_favorite { "★" } else { "☆" })),
                    );
                }
                list = list.child(row);
            }
            Some(list.into_element())
        }))
        .child(dynamic(move || {
            if props.loading.get() || shown.get().is_empty() {
                return None;
            }
            Some(
                view()
                    .app_class(Some(SharedString::from(FOOTER)))
                    .child(text("↑↓").app_class(Some(SharedString::from(KEY))))
                    .child(text("Move"))
                    .child(text("Enter").app_class(Some(SharedString::from(KEY))))
                    .child(text("Select"))
                    .child(text("Esc").app_class(Some(SharedString::from(KEY))))
                    .child(text("Close"))
                    .into_element(),
            )
        }))
}

#[cfg(test)]
#[allow(
    dead_code,
    reason = "the whole set for a lone module's tests; the crate root registers each component itself"
)]
pub(crate) fn register(registry: &mut Registry) {
    registry.register::<ListPicker>();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filtering_matches_label_description_meta_group_and_badge() {
        let items = vec![
            ListPickerItem::new("a", "Alpha")
                .meta("256k")
                .group("Local"),
            ListPickerItem::new("b", "Beta").group("Remote"),
        ];
        let by_meta = shown_items(&items, "256", true);
        assert_eq!(by_meta.len(), 1);
        assert_eq!(by_meta[0].id.as_str(), "a");
        let by_group = shown_items(&items, "remote", true);
        assert_eq!(by_group[0].id.as_str(), "b");
        assert_eq!(shown_items(&items, "remote", false).len(), 2);
    }

    #[test]
    fn keyboard_navigation_skips_disabled_rows_and_wraps() {
        let items = vec![
            ListPickerItem::new("a", "A"),
            ListPickerItem::new("b", "B").disabled("offline"),
            ListPickerItem::new("c", "C"),
        ];
        assert_eq!(step_enabled(&items, None, 1).as_deref(), Some("a"));
        assert_eq!(step_enabled(&items, Some("a"), 1).as_deref(), Some("c"));
        assert_eq!(step_enabled(&items, Some("c"), 1).as_deref(), Some("a"));
        assert_eq!(step_enabled(&items, Some("a"), -1).as_deref(), Some("c"));
    }

    #[test]
    fn groups_report_all_disabled_sections() {
        let items = vec![
            ListPickerItem::new("a", "A")
                .group("Offline")
                .disabled("not connected"),
            ListPickerItem::new("b", "B")
                .group("Offline")
                .disabled("not connected"),
            ListPickerItem::new("c", "C").group("Online"),
        ];
        assert!(group_unavailable(&items, 0, "Offline"));
        assert!(!group_unavailable(&items, 2, "Online"));
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let all = [
            ROOT,
            SEARCH_ROW,
            SEARCH_PREFIX,
            SEARCH,
            CLEAR,
            LIST,
            GROUP_HEADER,
            GROUP_HEADER_OFF,
            ROW_WRAP,
            ROW_WRAP_SELECTED,
            ROW_MAIN,
            MARKER,
            MARKER_OFF,
            LABEL,
            DESC,
            META,
            BADGE,
            REASON,
            STAR,
            STAR_ON,
            EMPTY,
            EMPTY_ACTION,
            SKELETON,
            SKELETON_BLOCK,
            SKELETON_SHORT,
            SKELETON_TERMINAL,
            FOOTER,
            KEY,
            "h-2 w-2 shrink-0 bg-muted",
        ]
        .join(" ");
        let unknown = crate::cn::unknown_classes(&all);
        assert!(unknown.is_empty(), "classes NSH does not know: {unknown:?}");
    }
}
